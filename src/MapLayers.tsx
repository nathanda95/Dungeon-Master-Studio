import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import type { Grid, Point } from './map-geometry'

export type Token = {
  id: string
  name: string
  imageAssetId?: string | null
  hasImage?: boolean
  imageRevision?: string | null
  x: number
  y: number
  width: number
  height: number
  rotationDeg: number
  isPublic?: boolean
  locked?: boolean
  marker?: string | null
}
type Annotation = { id: string; x: number; y: number; text: string }
export type Layers = { tokens: Token[]; annotations: Annotation[] }
type Asset = { id: string; name: string; mimeType: string }

export function GridEditor({
  grid,
  save,
}: {
  grid: Grid | null
  save: (grid: Grid | null) => void
}) {
  return (
    <details className="map-options">
      <summary>Calibrer la grille</summary>
      <form
        className="combat-actions"
        key={JSON.stringify(grid)}
        onSubmit={(event) => {
          event.preventDefault()
          const data = new FormData(event.currentTarget)
          save({
            sizePx: Number(data.get('size')),
            meters: Number(data.get('meters')),
            offsetX: Number(data.get('x')),
            offsetY: Number(data.get('y')),
            showGm: data.has('gm'),
            showPlayer: data.has('player'),
          })
        }}
      >
        <label>
          Taille d’une case (px){' '}
          <input
            name="size"
            type="number"
            min={8}
            max={8192}
            step="any"
            required
            defaultValue={grid?.sizePx ?? 64}
          />
        </label>
        <label>
          Mètres par case{' '}
          <input
            name="meters"
            type="number"
            min="0.01"
            max={1000}
            step="any"
            required
            defaultValue={grid?.meters ?? 1.5}
          />
        </label>
        <label>
          Origine X{' '}
          <input
            name="x"
            type="number"
            min={-8192}
            max={8192}
            step="any"
            required
            defaultValue={grid?.offsetX ?? 0}
          />
        </label>
        <label>
          Origine Y{' '}
          <input
            name="y"
            type="number"
            min={-8192}
            max={8192}
            step="any"
            required
            defaultValue={grid?.offsetY ?? 0}
          />
        </label>
        <label>
          <input
            name="gm"
            type="checkbox"
            defaultChecked={grid?.showGm ?? true}
          />{' '}
          Visible MJ
        </label>
        <label>
          <input
            name="player"
            type="checkbox"
            defaultChecked={grid?.showPlayer ?? false}
          />{' '}
          Visible joueurs
        </label>
        <button>Enregistrer la grille</button>
        {grid && (
          <button type="button" onClick={() => save(null)}>
            Retirer la calibration
          </button>
        )}
      </form>
    </details>
  )
}

export function TokenEditor({
  layer,
  selected,
  select,
  point,
  size,
  edit,
  snap,
  toggleSnap,
}: {
  layer: Layers
  selected?: string
  select: (id?: string) => void
  point: Point
  size: { width: number; height: number }
  edit: (edit: Record<string, unknown>) => void
  snap: boolean
  toggleSnap: (snap: boolean) => void
}) {
  const [images, setImages] = useState<Asset[]>([])
  const [error, setError] = useState('')
  const [annotation, setAnnotation] = useState<string>()
  const token = layer.tokens.find((item) => item.id === selected)
  const note = layer.annotations.find((item) => item.id === annotation)

  useEffect(() => {
    void command<Asset[]>('assets')
      .then((items) =>
        setImages(items.filter((item) => item.mimeType.startsWith('image/'))),
      )
      .catch((cause: unknown) => setError(errorMessage(cause)))
  }, [])

  const axis = (
    value: number,
    name: string,
    label: string,
    maximum: number,
  ) => (
    <label>
      {label}{' '}
      <input
        name={name}
        type="number"
        step="any"
        min={0}
        max={maximum}
        required
        defaultValue={value}
      />
    </label>
  )
  return (
    <>
      <details className="map-options">
        <summary>Jetons</summary>
        {error && <p role="alert">{error}</p>}
        <label>
          Jeton{' '}
          <select
            value={selected ?? ''}
            onChange={(event) => select(event.target.value || undefined)}
          >
            <option value="">Nouveau jeton</option>
            {layer.tokens.map((item) => (
              <option key={item.id} value={item.id}>
                {item.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={snap}
            onChange={(event) => toggleSnap(event.target.checked)}
          />{' '}
          Aligner sur la grille
        </label>
        <form
          className="combat-actions"
          key={JSON.stringify(token ?? point)}
          onSubmit={(event) => {
            event.preventDefault()
            const data = new FormData(event.currentTarget)
            edit({
              kind: 'save',
              id: selected ?? null,
              name: data.get('name'),
              imageAssetId: data.get('image') || null,
              x: Number(data.get('x')),
              y: Number(data.get('y')),
              width: Number(data.get('width')),
              height: Number(data.get('height')),
              rotation: Number(data.get('rotation')),
              snap,
              public: data.has('public'),
              locked: data.has('locked'),
              marker: data.get('marker'),
            })
          }}
        >
          <label>
            Nom{' '}
            <input
              name="name"
              required
              maxLength={120}
              defaultValue={token?.name}
            />
          </label>
          <label>
            Image{' '}
            <select name="image" defaultValue={token?.imageAssetId ?? ''}>
              <option value="">Forme simple</option>
              {images.map((image) => (
                <option key={image.id} value={image.id}>
                  {image.name}
                </option>
              ))}
            </select>
          </label>
          {axis(token?.x ?? point[0], 'x', 'X', size.width)}
          {axis(token?.y ?? point[1], 'y', 'Y', size.height)}
          <label>
            Largeur{' '}
            <input
              name="width"
              type="number"
              step="any"
              min={1}
              max={8192}
              required
              defaultValue={token?.width ?? 32}
            />
          </label>
          <label>
            Hauteur{' '}
            <input
              name="height"
              type="number"
              step="any"
              min={1}
              max={8192}
              required
              defaultValue={token?.height ?? 32}
            />
          </label>
          <label>
            Rotation{' '}
            <input
              name="rotation"
              type="number"
              step="any"
              min={-180}
              max={180}
              required
              defaultValue={token?.rotationDeg ?? 0}
            />
          </label>
          <label>
            Marqueur{' '}
            <input
              name="marker"
              maxLength={32}
              defaultValue={token?.marker ?? ''}
            />
          </label>
          <label>
            <input
              type="checkbox"
              name="public"
              defaultChecked={token?.isPublic}
            />{' '}
            Public
          </label>
          <label>
            <input
              type="checkbox"
              name="locked"
              defaultChecked={token?.locked}
            />{' '}
            Verrouillé
          </label>
          <button>Enregistrer le jeton</button>
          {token && (
            <button
              type="button"
              onClick={() => {
                edit({ kind: 'remove', id: token.id })
                select(undefined)
              }}
            >
              Retirer le jeton
            </button>
          )}
        </form>
      </details>
      <details className="map-options">
        <summary>Annotations privées</summary>
        <label>
          Annotation{' '}
          <select
            value={annotation ?? ''}
            onChange={(event) => setAnnotation(event.target.value || undefined)}
          >
            <option value="">Nouvelle annotation</option>
            {layer.annotations.map((item) => (
              <option key={item.id} value={item.id}>
                {item.text.slice(0, 40)}
              </option>
            ))}
          </select>
        </label>
        <form
          className="combat-actions"
          key={JSON.stringify(note ?? point)}
          onSubmit={(event) => {
            event.preventDefault()
            const data = new FormData(event.currentTarget)
            edit({
              kind: 'annotate',
              id: annotation ?? null,
              x: Number(data.get('x')),
              y: Number(data.get('y')),
              text: data.get('text'),
            })
          }}
        >
          <label>
            Texte privé{' '}
            <textarea
              name="text"
              required
              maxLength={2000}
              defaultValue={note?.text}
            />
          </label>
          {axis(note?.x ?? point[0], 'x', 'X', size.width)}
          {axis(note?.y ?? point[1], 'y', 'Y', size.height)}
          <button>Enregistrer l’annotation</button>
          {note && (
            <button
              type="button"
              onClick={() => {
                edit({ kind: 'removeAnnotation', id: note.id })
                setAnnotation(undefined)
              }}
            >
              Retirer l’annotation
            </button>
          )}
        </form>
      </details>
    </>
  )
}

import { useEffect, useRef, useState } from 'react'
import { command, errorMessage, preparePrivateScene } from './desktop'
import { preferences } from './preferences'
import { Journal } from './Journal'
import { MapWorkspace } from './MapWorkspace'
import type { NoteAutosave } from './note-autosave'
import { Control } from './obsidian'

type Asset = { id: string; name: string; mimeType: string }
type Scene = { id: string; name: string; imageAssetId: string; kind: string }
type Mode = 'waiting' | 'live' | 'frozen' | 'masked'
type State = {
  session: string | null
  scenes: Scene[]
  prepared: Scene | null
  liveId: string | null
  mode: Mode
  playerOpen: boolean
}
const labels: Record<Mode, string> = {
  waiting: 'En attente',
  live: 'En direct',
  frozen: 'Gelé',
  masked: 'Masqué',
}

export function ProjectionStage({
  autosave,
  mapEditor = false,
}: {
  autosave: NoteAutosave
  mapEditor?: boolean
}) {
  const [state, setState] = useState<State>()
  const [assets, setAssets] = useState<Asset[]>([])
  const [assetId, setAssetId] = useState('')
  const [name, setName] = useState('')
  const [kind, setKind] = useState('illustration')
  const [preview, setPreview] = useState('')
  const [error, setError] = useState('')
  const [pending, setPending] = useState(false)
  const action = useRef(0)
  const preparedId = state?.prepared?.imageAssetId
  const previewMime = assets.find((asset) => asset.id === preparedId)?.mimeType

  useEffect(() => {
    let active = true
    async function refresh() {
      try {
        const [view, items] = await Promise.all([
          command<State>('gm_projection'),
          command<Asset[]>('assets'),
        ])
        if (active) {
          setState(view)
          setAssets(
            items.filter((asset) => asset.mimeType.startsWith('image/')),
          )
        }
      } catch (error) {
        if (active) setError(errorMessage(error))
      }
    }
    void refresh()
    const timer = window.setInterval(() => void refresh(), 1200)
    return () => {
      active = false
      window.clearInterval(timer)
    }
  }, [])

  useEffect(() => {
    setPreview('')
    if (!preparedId) return
    let active = true
    let url = ''
    if (!previewMime) return
    void command<ArrayBuffer>('preview_asset', { id: preparedId })
      .then((bytes) => {
        if (!active) return
        url = URL.createObjectURL(new Blob([bytes], { type: previewMime }))
        setPreview(url)
      })
      .catch((error: unknown) => {
        if (active) setError(errorMessage(error))
      })
    return () => {
      active = false
      if (url) URL.revokeObjectURL(url)
    }
  }, [preparedId, previewMime])

  async function run(operation: () => Promise<unknown>) {
    const current = ++action.current
    setPending(true)
    setError('')
    try {
      await operation()
      const updated = await command<State>('gm_projection')
      if (current === action.current) setState(updated)
    } catch (error) {
      if (current === action.current) setError(errorMessage(error))
    } finally {
      if (current === action.current) setPending(false)
    }
  }

  return (
    <>
      <section className="scenes">
        <h2>Scènes</h2>
        {!state?.session && (
          <p>Lancez une session depuis le tableau de bord.</p>
        )}
        {state?.session && (
          <>
            <form
              className="studio-form"
              onSubmit={(event) => {
                event.preventDefault()
                void run(async () => {
                  const sceneId = await command<string>('create_image_scene', {
                    assetId,
                    name,
                    kind,
                  })
                  await preparePrivateScene(sceneId)
                  setName('')
                })
              }}
            >
              <label>
                Image
                <select
                  required
                  value={assetId}
                  onChange={(event) => setAssetId(event.target.value)}
                >
                  <option value="">Choisir une image</option>
                  {assets.map((asset) => (
                    <option key={asset.id} value={asset.id}>
                      {asset.name}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                Nom
                <input
                  required
                  maxLength={120}
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                />
              </label>
              <label>
                Type
                <select
                  value={kind}
                  onChange={(event) => setKind(event.target.value)}
                >
                  <option value="illustration">Illustration</option>
                  <option value="portrait">Portrait</option>
                  <option value="document">Document</option>
                  <option value="map">Carte avec brouillard</option>
                </select>
              </label>
              <button type="submit" className="control" disabled={pending}>
                Créer la scène
              </button>
            </form>
            <ul className="studio-list">
              {state.scenes.map((scene) => (
                <li key={scene.id}>
                  <Control
                    disabled={pending}
                    aria-pressed={state.prepared?.id === scene.id}
                    onClick={() =>
                      void run(() => preparePrivateScene(scene.id))
                    }
                  >
                    {scene.name}
                  </Control>
                  {state.liveId === scene.id && (
                    <small>
                      {state.mode === 'waiting'
                        ? 'Dernière scène diffusée'
                        : 'Scène Live'}
                    </small>
                  )}
                </li>
              ))}
            </ul>
          </>
        )}
        {state?.session && (
          <Journal
            autosave={autosave}
            sessionId={state.session}
            sceneId={state.prepared?.id ?? null}
          />
        )}
      </section>
      <section className="stage" aria-labelledby="titre-espace-mj">
        <header className="stage-bar">
          <h1 id="titre-espace-mj">
            {mapEditor ? 'Éditeur de cartes' : 'Régie MJ'}
          </h1>
          <span role="status">{state ? labels[state.mode] : 'Chargement'}</span>
          <Control
            disabled={
              pending ||
              !state?.prepared ||
              !state.playerOpen ||
              state.mode === 'frozen' ||
              state.mode === 'masked'
            }
            onClick={() =>
              void run(() =>
                command('broadcast_scene', {
                  fade: preferences().sceneFade && !preferences().reducedMotion,
                }),
              )
            }
          >
            Diffuser
          </Control>
          <Control
            disabled={
              pending || !(state?.mode === 'live' || state?.mode === 'frozen')
            }
            onClick={() =>
              void run(() =>
                command('projection_control', {
                  control: state?.mode === 'frozen' ? 'unfreeze' : 'freeze',
                }),
              )
            }
          >
            {state?.mode === 'frozen' ? 'Dégeler' : 'Geler'}
          </Control>
          {state?.mode === 'masked' && (
            <Control
              disabled={pending}
              onClick={() =>
                void run(() =>
                  command('projection_control', { control: 'restore' }),
                )
              }
            >
              Retirer le noir
            </Control>
          )}
        </header>
        <div className="stage-viewport">
          {preview && state?.prepared?.kind === 'map' ? (
            <MapWorkspace
              key={state.prepared.id}
              sceneId={state.prepared.id}
              assetId={state.prepared.imageAssetId}
              url={preview}
            />
          ) : preview ? (
            <img
              className="studio-preview"
              src={preview}
              alt={state?.prepared?.name ?? ''}
              onError={() => {
                setPreview('')
                setError('L’image est illisible.')
              }}
            />
          ) : (
            <p>Aucune image en aperçu</p>
          )}
        </div>
        <footer className="stage-footer">
          Aperçu privé
          {error && <p role="alert">{error}</p>}
        </footer>
      </section>
    </>
  )
}

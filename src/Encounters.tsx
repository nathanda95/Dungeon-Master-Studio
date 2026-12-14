import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import type { Sheet } from './Sheets'
import { nullableNumber } from './Sheets'
import type { Collection } from './AudioStudio'

type Member = {
  id: string | null
  name: string
  characterId: string | null
  creatureId: string | null
  tokenAssetId: string | null
  quantity: number
  x: number | null
  y: number | null
}
type Encounter = {
  id: string
  name: string
  privateNotes: string
  audioPresetId: string | null
  members: Member[]
}
type Asset = { id: string; name: string; mimeType: string }
type Scene = { id: string; name: string; kind: string }

export function Encounters({
  campaign,
  onActivated,
}: {
  campaign: string
  onActivated: (id: string) => Promise<void>
}) {
  const [list, setList] = useState<Encounter[]>([])
  const [characters, setCharacters] = useState<Sheet[]>([])
  const [creatures, setCreatures] = useState<Sheet[]>([])
  const [presets, setPresets] = useState<Collection[]>([])
  const [images, setImages] = useState<Asset[]>([])
  const [scenes, setScenes] = useState<Scene[]>([])
  const [selected, setSelected] = useState('')
  const [members, setMembers] = useState<Member[]>([])
  const [scene, setScene] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const encounter = list.find((item) => item.id === selected)

  useEffect(() => {
    let current = true
    void Promise.all([
      command<Encounter[]>('encounter_list', { campaign }),
      command<Sheet[]>('sheets_list', { campaign, kind: 'character' }),
      command<Sheet[]>('sheets_list', { campaign, kind: 'creature' }),
      command<Collection[]>('audio_collections', { campaign, preset: true }),
      command<Asset[]>('assets'),
      command<Scene[]>('studio_scenes'),
    ])
      .then(([items, pcs, foes, presets, assets, scenes]) => {
        if (!current) return
        setList(items)
        setCharacters(pcs)
        setCreatures(foes)
        setPresets(presets)
        setImages(assets.filter((item) => item.mimeType.startsWith('image/')))
        setScenes(
          scenes.filter((item) => !('template' in item && item.template)),
        )
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [campaign])

  async function run(operation: () => Promise<void>) {
    setBusy(true)
    setError('')
    try {
      await operation()
    } catch (cause) {
      setError(errorMessage(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <details className="card studio-card">
      <summary>Rencontres préparées</summary>
      {error && <p role="alert">{error}</p>}
      <label>
        Rencontre{' '}
        <select
          value={selected}
          onChange={(event) => {
            setSelected(event.target.value)
            setMembers(
              list.find((item) => item.id === event.target.value)?.members ??
                [],
            )
          }}
        >
          <option value="">Nouveau modèle</option>
          {list.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name}
            </option>
          ))}
        </select>
      </label>
      <form
        key={JSON.stringify(encounter)}
        onSubmit={(event) => {
          event.preventDefault()
          const data = new FormData(event.currentTarget)
          const prepared = members.map((item, index) => {
            const linked = String(data.get('sheet' + index) ?? '')
            return {
              id: item.id,
              name: data.get('member' + index),
              quantity: nullableNumber(data, 'qty' + index),
              characterId: linked.startsWith('p:') ? linked.slice(2) : null,
              creatureId: linked.startsWith('c:') ? linked.slice(2) : null,
              tokenAssetId: data.get('image' + index) || null,
              x: nullableNumber(data, 'x' + index),
              y: nullableNumber(data, 'y' + index),
            }
          })
          void run(async () => {
            const id = await command<string>('encounter_save', {
              campaign,
              draft: {
                id: selected || null,
                name: data.get('name'),
                privateNotes: data.get('notes'),
                audioPresetId: data.get('preset') || null,
                members: prepared,
              },
            })
            const refreshed = await command<Encounter[]>('encounter_list', {
              campaign,
            })
            setList(refreshed)
            setSelected(id)
            setMembers(refreshed.find((item) => item.id === id)?.members ?? [])
          })
        }}
      >
        <div className="combat-actions">
          <label>
            Nom{' '}
            <input
              name="name"
              required
              maxLength={120}
              defaultValue={encounter?.name}
            />
          </label>
          <label>
            Notes privées{' '}
            <textarea
              name="notes"
              maxLength={24000}
              defaultValue={encounter?.privateNotes}
            />
          </label>
          <label>
            Preset d’ambiance{' '}
            <select name="preset" defaultValue={encounter?.audioPresetId ?? ''}>
              <option value="">Aucun</option>
              {presets.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
        </div>
        <ol className="studio-list">
          {members.map((item, index) => (
            <li key={item.id ?? index} className="combat-actions">
              <label>
                Nom du membre{' '}
                <input
                  required
                  maxLength={100}
                  name={'member' + index}
                  defaultValue={item.name}
                />
              </label>
              <label>
                Quantité{' '}
                <input
                  required
                  type="number"
                  min={1}
                  max={120}
                  name={'qty' + index}
                  defaultValue={item.quantity}
                />
              </label>
              <label>
                Fiche{' '}
                <select
                  name={'sheet' + index}
                  defaultValue={
                    item.characterId
                      ? 'p:' + item.characterId
                      : item.creatureId
                        ? 'c:' + item.creatureId
                        : ''
                  }
                >
                  <option value="">Sans fiche</option>
                  {characters.map((sheet) => (
                    <option key={sheet.id} value={'p:' + sheet.id}>
                      PJ · {sheet.name}
                    </option>
                  ))}
                  {creatures.map((sheet) => (
                    <option key={sheet.id} value={'c:' + sheet.id}>
                      Bestiaire · {sheet.name}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                Image du jeton{' '}
                <select
                  name={'image' + index}
                  defaultValue={item.tokenAssetId ?? ''}
                >
                  <option value="">Forme simple</option>
                  {images.map((image) => (
                    <option key={image.id} value={image.id}>
                      {image.name}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                X{' '}
                <input
                  name={'x' + index}
                  type="number"
                  min={0}
                  max={8192}
                  step="any"
                  defaultValue={item.x ?? ''}
                />
              </label>
              <label>
                Y{' '}
                <input
                  name={'y' + index}
                  type="number"
                  min={0}
                  max={8192}
                  step="any"
                  defaultValue={item.y ?? ''}
                />
              </label>
              <button
                type="button"
                onClick={() =>
                  setMembers((old) =>
                    old.filter((_, position) => position !== index),
                  )
                }
              >
                Retirer
              </button>
            </li>
          ))}
        </ol>
        <button
          type="button"
          onClick={() =>
            setMembers((old) => [
              ...old,
              {
                id: null,
                name: '',
                quantity: 1,
                characterId: null,
                creatureId: null,
                tokenAssetId: null,
                x: null,
                y: null,
              },
            ])
          }
        >
          Ajouter un membre
        </button>
        <button disabled={busy || !members.length}>
          Enregistrer le modèle
        </button>
      </form>
      {encounter && (
        <form
          className="combat-actions"
          onSubmit={(event) => {
            event.preventDefault()
            const fields = new FormData(event.currentTarget)
            void run(async () => {
              const id = await command<string>('encounter_activate', {
                id: encounter.id,
                scene: scene || null,
                place: fields.has('place'),
              })
              await onActivated(id)
            })
          }}
        >
          <label>
            Scène{' '}
            <select
              value={scene}
              onChange={(event) => setScene(event.target.value)}
            >
              <option value="">Sans scène liée</option>
              {scenes.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            <input
              name="place"
              type="checkbox"
              disabled={
                scenes.find((item) => item.id === scene)?.kind !== 'map'
              }
            />{' '}
            Placer les jetons sur la carte
          </label>
          <button disabled={busy}>Activer le modèle enregistré</button>
        </form>
      )}
    </details>
  )
}

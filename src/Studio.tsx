import { useEffect, useRef, useState } from 'react'
import { RevealLinks } from './RevealStudio'
import type { Collection } from './AudioStudio'
import { command, errorMessage, preparePrivateScene } from './desktop'

type Scene = {
  id: string
  name: string
  kind: string
  privateNotes: string
  template: boolean
  audioPresetId: string | null
}
type Session = {
  id: string
  campaignId: string
  campaignName: string
  title: string
  status: string
}
type ImageAsset = { id: string; name: string; mimeType: string }

export function Studio({ openRegie }: { openRegie: () => void }) {
  const [sessions, setSessions] = useState<Session[]>([])
  const [sessionId, setSessionId] = useState('')
  const session = sessions.find((item) => item.id === sessionId)
  const [scenes, setScenes] = useState<Scene[]>([])
  const [revealCatalog, setRevealCatalog] =
    useState<Parameters<typeof RevealLinks>[0]['catalog']>()
  const [presets, setPresets] = useState<Collection[]>([])
  const [images, setImages] = useState<ImageAsset[]>([])
  const [edit, setEdit] = useState<string>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const drag = useRef<string | null>(null)
  const instances = scenes.filter((item) => !item.template)
  const templates = scenes.filter((item) => item.template)

  useEffect(() => {
    void Promise.all([
      command<Session[]>('studio_sessions'),
      command<ImageAsset[]>('assets'),
    ])
      .then(([items, assets]) => {
        setSessions(items)
        setSessionId(items[0]?.id ?? '')
        setImages(assets.filter((asset) => asset.mimeType.startsWith('image/')))
      })
      .catch((cause: unknown) => setError(errorMessage(cause)))
  }, [])

  const campaign = session?.campaignId
  useEffect(() => {
    if (!sessionId || !campaign) return
    let current = true
    void Promise.all([
      command<Scene[]>('studio_scenes', { sessionId }),
      command<Collection[]>('audio_collections', { campaign, preset: true }),
      command<Parameters<typeof RevealLinks>[0]['catalog']>('reveal_catalog', {
        campaign,
      }),
    ])
      .then(([allScenes, allPresets, allReveals]) => {
        if (!current) return
        setScenes(allScenes)
        setPresets(allPresets)
        setRevealCatalog(allReveals)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [sessionId, campaign])

  async function run(operation: () => Promise<unknown>) {
    setError('')
    setBusy(true)
    try {
      await operation()
      setScenes(await command<Scene[]>('studio_scenes', { sessionId }))
    } catch (cause) {
      setError(errorMessage(cause))
    } finally {
      setBusy(false)
    }
  }

  function move(id: string, index: number) {
    const ids = instances.map((item) => item.id)
    const source = ids.indexOf(id)
    if (
      busy ||
      source === -1 ||
      index < 0 ||
      index >= ids.length ||
      source === index
    )
      return
    ids.splice(source, 1)
    ids.splice(index, 0, id)
    void run(() => command('studio_reorder', { ids, sessionId }))
  }

  function copy(scene: Scene, operation: string) {
    void run(() =>
      command('studio_copy_scene', { source: scene.id, operation, sessionId }),
    )
  }

  function row(scene: Scene, index: number) {
    return (
      <li
        key={scene.id}
        onDragOver={(event) => {
          if (!scene.template && drag.current && !busy) event.preventDefault()
        }}
        onDrop={(event) => {
          if (scene.template || !drag.current || busy) return
          event.preventDefault()
          move(drag.current, index)
          drag.current = null
        }}
      >
        <div className="combat-actions">
          <strong>{scene.name}</strong>
          <span>
            {scene.kind === 'map'
              ? 'Carte'
              : scene.kind === 'illustration'
                ? 'Illustration'
                : scene.kind}
          </span>
          {scene.template ? (
            <>
              <button
                disabled={busy}
                onClick={() => copy(scene, 'instantiate')}
              >
                Ajouter à la session
              </button>
              <button disabled={busy} onClick={() => copy(scene, 'duplicate')}>
                Dupliquer le modèle
              </button>
            </>
          ) : (
            <>
              <button
                draggable={!busy}
                aria-label={`Glisser ${scene.name}`}
                onDragStart={(event) => {
                  drag.current = scene.id
                  event.dataTransfer.setData('text/plain', scene.id)
                  event.dataTransfer.effectAllowed = 'move'
                }}
                onDragEnd={() => {
                  drag.current = null
                }}
              >
                ↕
              </button>
              <button
                aria-label={`Monter ${scene.name}`}
                disabled={busy || index === 0}
                onClick={() => move(scene.id, index - 1)}
              >
                ↑
              </button>
              <button
                aria-label={`Descendre ${scene.name}`}
                disabled={busy || index === instances.length - 1}
                onClick={() => move(scene.id, index + 1)}
              >
                ↓
              </button>
              <button disabled={busy} onClick={() => copy(scene, 'capture')}>
                Créer un modèle
              </button>
              <button
                disabled={busy || session?.status !== 'running'}
                onClick={() =>
                  void run(async () => {
                    if (!(await preparePrivateScene(scene.id))) return
                    openRegie()
                  })
                }
              >
                Préparer en régie
              </button>
            </>
          )}
          <button
            disabled={busy}
            onClick={() => setEdit(edit === scene.id ? undefined : scene.id)}
          >
            Modifier
          </button>
        </div>
        {presets.length > 0 && (
          <label>
            Preset d’ambiance{' '}
            <select
              value={scene.audioPresetId ?? ''}
              disabled={busy}
              onChange={(event) => {
                const preset = event.target.value || null
                void run(() =>
                  command('audio_link_preset', {
                    scene: scene.id,
                    template: scene.template,
                    preset,
                    sessionId,
                  }),
                )
              }}
            >
              <option value="">Aucun</option>
              {presets.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {!scene.template && revealCatalog && (
          <RevealLinks scene={scene.id} catalog={revealCatalog} />
        )}
        {edit === scene.id && (
          <form
            className="combat-actions"
            onSubmit={(event) => {
              event.preventDefault()
              const fields = new FormData(event.currentTarget)
              void run(async () => {
                await command('studio_edit', {
                  id: scene.id,
                  template: scene.template,
                  name: fields.get('name'),
                  notes: fields.get('notes'),
                  sessionId,
                })
                setEdit(undefined)
              })
            }}
          >
            <label>
              Nom{' '}
              <input
                name="name"
                required
                maxLength={120}
                defaultValue={scene.name}
              />
            </label>
            <label>
              Notes privées{' '}
              <textarea name="notes" defaultValue={scene.privateNotes} />
            </label>
            <button disabled={busy}>Enregistrer</button>
          </form>
        )}
      </li>
    )
  }

  return (
    <section className="dashboard">
      <h1 id="titre-espace-mj">Préparation</h1>
      <label>
        Session à préparer{' '}
        <select
          value={sessionId}
          disabled={busy}
          onChange={(event) => {
            setScenes([])
            setPresets([])
            setRevealCatalog(undefined)
            setEdit(undefined)
            setSessionId(event.target.value)
          }}
        >
          {!sessions.length && (
            <option value="">Aucune session modifiable</option>
          )}
          {sessions.map((item) => (
            <option key={item.id} value={item.id}>
              {item.campaignName} · {item.title}
            </option>
          ))}
        </select>
      </label>
      {error && <p role="alert">{error}</p>}
      <form
        className="combat-actions"
        onSubmit={(event) => {
          event.preventDefault()
          const form = event.currentTarget
          const data = new FormData(form)
          void run(async () => {
            await command('studio_create_scene', {
              sessionId,
              name: data.get('name'),
              assetId: data.get('image'),
              kind: data.get('kind'),
            })
            form.reset()
          })
        }}
      >
        <label>
          Nouvelle scène <input name="name" required maxLength={120} />
        </label>
        <label>
          Image{' '}
          <select name="image" required>
            <option value="">Choisir</option>
            {images.map((image) => (
              <option key={image.id} value={image.id}>
                {image.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Type{' '}
          <select name="kind">
            <option value="map">Carte</option>
            <option value="illustration">Illustration</option>
            <option value="portrait">Portrait</option>
            <option value="document">Document</option>
          </select>
        </label>
        <button disabled={busy || !images.length || !sessionId}>
          Ajouter à la session
        </button>
      </form>
      <section className="card studio-card">
        <h2>Scènes de la session</h2>
        <ol className="studio-list">{instances.map(row)}</ol>
      </section>
      <section className="card studio-card">
        <h2>Modèles de la campagne</h2>
        <ul className="studio-list">{templates.map(row)}</ul>
      </section>
    </section>
  )
}

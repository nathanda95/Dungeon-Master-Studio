import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import type { GmAudio, PresetTrack, RepeatEffect } from './gm-audio'
import type { PlaylistMode } from './playlist'
import type { Campaign } from './Sheets'

type AudioAsset = {
  id: string
  name: string
  mimeType: string
  byteSize: number
}
export type Collection = {
  id: string
  name: string
  mode: PlaylistMode
  tracks: PresetTrack[]
}
type Button = {
  id: string
  name: string
  assetId: string
  category: string | null
  gain: number
  behavior: RepeatEffect
  shortcut: string | null
  favorite: boolean
}

export const continuousChannels = {
  music: 'Musique',
  ambience: 'Ambiance',
  environment: 'Environnement',
}

export function useAudioAssets() {
  const [assets, setAssets] = useState<AudioAsset[]>([])
  const [error, setError] = useState('')
  useEffect(() => {
    let current = true
    void command<AudioAsset[]>('assets')
      .then((items) => {
        if (current)
          setAssets(items.filter((item) => item.mimeType.startsWith('audio/')))
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [])
  return { assets, error }
}

export function Soundboard({
  campaign,
  audio,
  edit = false,
}: {
  campaign: string
  audio: GmAudio
  edit?: boolean
}) {
  const { assets, error: assetError } = useAudioAssets()
  const [buttons, setButtons] = useState<Button[]>([])
  const [selected, setSelected] = useState('')
  const [category, setCategory] = useState('')
  const [favorites, setFavorites] = useState(false)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [, tick] = useState(0)
  const button = buttons.find((item) => item.id === selected)
  const list = buttons.filter(
    (item) =>
      (!favorites || item.favorite) &&
      (!category || item.category === category),
  )

  useEffect(() => {
    let current = true
    void command<Button[]>('soundboard_list', { campaign })
      .then((items) => {
        if (current) setButtons(items)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    const timer = window.setInterval(() => tick((value) => value + 1), 300)
    return () => {
      current = false
      window.clearInterval(timer)
    }
  }, [campaign])

  useEffect(() => {
    function keydown(event: KeyboardEvent) {
      if (
        !event.altKey ||
        event.shiftKey ||
        event.ctrlKey ||
        event.metaKey ||
        event.repeat ||
        event.isComposing ||
        (event.target instanceof Element &&
          event.target.closest(
            'input,textarea,select,[contenteditable],[role="textbox"]',
          ))
      )
        return
      const item = buttons.find(
        ({ shortcut }) => shortcut && event.code === 'Digit' + shortcut,
      )
      if (!item) return
      event.preventDefault()
      setError('')
      void audio
        .triggerEffect(item.id, item.assetId, item.gain, item.behavior)
        .catch((cause: unknown) => setError(errorMessage(cause)))
    }
    window.addEventListener('keydown', keydown)
    return () => window.removeEventListener('keydown', keydown)
  }, [audio, buttons])

  async function mutate(operation: () => Promise<void>) {
    setBusy(true)
    setError('')
    try {
      await operation()
      setButtons(await command<Button[]>('soundboard_list', { campaign }))
    } catch (cause) {
      setError(errorMessage(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="card studio-card">
      <h2>Soundboard</h2>
      {(error || assetError) && <p role="alert">{error || assetError}</p>}
      <div className="combat-actions">
        <label>
          Catégorie{' '}
          <select
            value={category}
            onChange={(event) => setCategory(event.target.value)}
          >
            <option value="">Toutes</option>
            {[
              ...new Set(
                buttons.flatMap((item) =>
                  item.category ? [item.category] : [],
                ),
              ),
            ].map((item) => (
              <option key={item}>{item}</option>
            ))}
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={favorites}
            onChange={(event) => setFavorites(event.target.checked)}
          />{' '}
          Favoris
        </label>
        <button
          onClick={() => buttons.forEach((item) => audio.stopEffect(item.id))}
        >
          Arrêter les effets du soundboard
        </button>
      </div>
      <ul className="studio-list">
        {list.map((item) => (
          <li key={item.id}>
            <button
              onClick={() => {
                setError('')
                void audio
                  .triggerEffect(
                    item.id,
                    item.assetId,
                    item.gain,
                    item.behavior,
                  )
                  .catch((cause: unknown) => setError(errorMessage(cause)))
              }}
            >
              {item.favorite ? '★ ' : ''}
              {item.name}
              {item.shortcut && ' · Alt+' + item.shortcut}
            </button>
            <button
              disabled={!audio.hasEffect(item.id)}
              onClick={() => audio.stopEffect(item.id)}
              aria-label={'Arrêter ' + item.name}
            >
              Arrêter
            </button>
          </li>
        ))}
      </ul>
      {edit && (
        <>
          <label>
            Configurer un bouton{' '}
            <select
              value={selected}
              disabled={busy}
              onChange={(event) => setSelected(event.target.value)}
            >
              <option value="">Nouveau bouton</option>
              {buttons.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
          <form
            className="combat-actions"
            key={JSON.stringify(button)}
            onSubmit={(event) => {
              event.preventDefault()
              const fields = new FormData(event.currentTarget)
              void mutate(async () => {
                const id = await command<string>('soundboard_save', {
                  campaign,
                  draft: {
                    id: selected || null,
                    name: fields.get('name'),
                    assetId: fields.get('asset'),
                    category: fields.get('category'),
                    gain: Number(fields.get('gain')),
                    behavior: fields.get('behavior'),
                    shortcut: fields.get('key') || null,
                    favorite: fields.has('favorite'),
                  },
                })
                setSelected(id)
              })
            }}
          >
            <label>
              Nom{' '}
              <input
                name="name"
                required
                maxLength={120}
                defaultValue={button?.name}
              />
            </label>
            <label>
              Son court{' '}
              <select
                name="asset"
                required
                defaultValue={button?.assetId ?? ''}
              >
                <option value="">Choisir</option>
                {assets
                  .filter((item) => item.byteSize <= 4 * 1024 * 1024)
                  .map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.name}
                    </option>
                  ))}
              </select>
            </label>
            <label>
              Catégorie{' '}
              <input
                name="category"
                maxLength={60}
                defaultValue={button?.category ?? ''}
              />
            </label>
            <label>
              Volume{' '}
              <input
                name="gain"
                type="number"
                min={0}
                max={1}
                step="0.05"
                required
                defaultValue={button?.gain ?? 1}
              />
            </label>
            <label>
              Répétition{' '}
              <select
                name="behavior"
                defaultValue={button?.behavior ?? 'overlap'}
              >
                <option value="overlap">Superposer</option>
                <option value="restart">Recommencer</option>
                <option value="ignore">Ignorer pendant la lecture</option>
              </select>
            </label>
            <label>
              Raccourci Alt +{' '}
              <select name="key" defaultValue={button?.shortcut ?? ''}>
                <option value="">Aucun</option>
                {Array.from({ length: 9 }, (_, index) => (
                  <option key={index}>{index + 1}</option>
                ))}
              </select>
            </label>
            <label>
              <input
                name="favorite"
                type="checkbox"
                defaultChecked={button?.favorite}
              />{' '}
              Favori
            </label>
            <button disabled={busy}>Enregistrer le bouton</button>
            {button && (
              <button
                type="button"
                disabled={busy}
                onClick={() => {
                  if (!window.confirm('Supprimer ce bouton ?')) return
                  void mutate(async () => {
                    await command('soundboard_remove', {
                      campaign,
                      id: button.id,
                    })
                    audio.stopEffect(button.id)
                    setSelected('')
                  })
                }}
              >
                Supprimer
              </button>
            )}
          </form>
        </>
      )}
    </section>
  )
}

export function CollectionsEditor({
  campaign,
  audio,
  preset,
}: {
  campaign: string
  audio: GmAudio
  preset: boolean
}) {
  const { assets, error: assetError } = useAudioAssets()
  const [list, setList] = useState<Collection[]>([])
  const [id, setId] = useState('')
  const [tracks, setTracks] = useState<PresetTrack[]>([])
  const [name, setName] = useState('')
  const [mode, setMode] = useState<PlaylistMode>('sequential')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const select = (item?: Collection) => {
    setId(item?.id ?? '')
    setTracks(item?.tracks ?? [])
    setName(item?.name ?? '')
    setMode(item?.mode || 'sequential')
  }

  useEffect(() => {
    let current = true
    void command<Collection[]>('audio_collections', { campaign, preset })
      .then((items) => {
        if (current) setList(items)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [campaign, preset])

  function trackEdit(index: number, patch: Partial<PresetTrack>) {
    setTracks((old) =>
      old.map((item, position) =>
        position === index ? { ...item, ...patch } : item,
      ),
    )
  }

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
    <section className="card studio-card">
      <h2>{preset ? 'Presets d’ambiance' : 'Playlists'}</h2>
      {(error || assetError || (!preset && audio.lastError)) && (
        <p role="alert">{error || assetError || audio.lastError}</p>
      )}
      <label>
        {preset ? 'Preset' : 'Playlist'}{' '}
        <select
          value={id}
          disabled={busy}
          onChange={(event) =>
            select(list.find((item) => item.id === event.target.value))
          }
        >
          <option value="">Nouvelle collection</option>
          {list.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name}
            </option>
          ))}
        </select>
      </label>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          void run(async () => {
            const saved = await command<string>('audio_save_collection', {
              campaign,
              preset,
              draft: { id: id || null, name, mode, tracks },
            })
            const refreshed = await command<Collection[]>('audio_collections', {
              campaign,
              preset,
            })
            setList(refreshed)
            select(refreshed.find((item) => item.id === saved))
          })
        }}
      >
        <label>
          Nom{' '}
          <input
            required
            maxLength={120}
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
        </label>
        {!preset && (
          <label>
            Mode{' '}
            <select
              value={mode}
              onChange={(event) => setMode(event.target.value as PlaylistMode)}
            >
              <option value="sequential">Séquentiel</option>
              <option value="repeat_all">Boucler la liste</option>
              <option value="repeat_one">Boucler la piste</option>
              <option value="shuffle">Mélanger l’ordre</option>
            </select>
          </label>
        )}
        <ol className="studio-list">
          {tracks.map((track, index) => (
            <li key={index} className="combat-actions">
              <label>
                Piste{' '}
                <select
                  required
                  value={track.assetId}
                  onChange={(event) =>
                    trackEdit(index, { assetId: event.target.value })
                  }
                >
                  <option value="">Choisir</option>
                  {assets.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.name}
                    </option>
                  ))}
                </select>
              </label>
              {preset && (
                <>
                  <label>
                    Canal{' '}
                    <select
                      value={track.channel}
                      onChange={(event) =>
                        trackEdit(index, {
                          channel: event.target.value as PresetTrack['channel'],
                        })
                      }
                    >
                      {Object.entries(continuousChannels).map(
                        ([key, label]) => (
                          <option key={key} value={key}>
                            {label}
                          </option>
                        ),
                      )}
                    </select>
                  </label>
                  <label>
                    Volume{' '}
                    <input
                      type="number"
                      min={0}
                      max={1}
                      step="0.01"
                      value={track.gain}
                      onChange={(event) =>
                        trackEdit(index, { gain: Number(event.target.value) })
                      }
                    />
                  </label>
                  <label>
                    <input
                      type="checkbox"
                      checked={track.looping}
                      onChange={(event) =>
                        trackEdit(index, { looping: event.target.checked })
                      }
                    />{' '}
                    Boucle
                  </label>
                </>
              )}
              <button
                type="button"
                disabled={index === 0}
                onClick={() =>
                  setTracks((old) =>
                    old.map((item, position) =>
                      position === index
                        ? old[index - 1]
                        : position === index - 1
                          ? track
                          : item,
                    ),
                  )
                }
              >
                Monter
              </button>
              <button
                type="button"
                onClick={() =>
                  setTracks((old) =>
                    old.filter((_, position) => position !== index),
                  )
                }
              >
                Retirer
              </button>
            </li>
          ))}
        </ol>
        <div className="combat-actions">
          <button
            type="button"
            disabled={tracks.length >= (preset ? 3 : 200)}
            onClick={() =>
              setTracks((old) => [
                ...old,
                { assetId: '', channel: 'music', gain: 1, looping: false },
              ])
            }
          >
            Ajouter une piste
          </button>
          <button disabled={busy || !tracks.length}>Enregistrer</button>
          <button
            type="button"
            disabled={
              busy || !tracks.length || tracks.some((track) => !track.assetId)
            }
            onClick={() => {
              const items = tracks.map((track) => ({
                ...track,
                mimeType: assets.find((item) => item.id === track.assetId)
                  ?.mimeType,
              }))
              void run(() =>
                preset
                  ? audio.applyPreset(items)
                  : audio.playPlaylist(items, mode, setError),
              )
            }}
          >
            {preset ? 'Appliquer le preset' : 'Lire la playlist'}
          </button>
          {id && (
            <button
              type="button"
              disabled={busy}
              onClick={() => {
                if (!window.confirm('Supprimer cette collection ?')) return
                void run(async () => {
                  await command('audio_remove_collection', {
                    campaign,
                    preset,
                    id,
                  })
                  setList(
                    await command<Collection[]>('audio_collections', {
                      campaign,
                      preset,
                    }),
                  )
                  select()
                })
              }}
            >
              Supprimer
            </button>
          )}
        </div>
      </form>
    </section>
  )
}

export function AudioStudio({ audio }: { audio: GmAudio }) {
  const [campaigns, setCampaigns] = useState<Campaign[]>([])
  const [campaign, setCampaign] = useState('')
  const [error, setError] = useState('')
  useEffect(() => {
    void command<Campaign[]>('campaigns')
      .then((items) => {
        const active = items.filter((item) => !item.archived)
        setCampaigns(active)
        setCampaign(active[0]?.id ?? '')
      })
      .catch((cause: unknown) => setError(errorMessage(cause)))
  }, [])
  return (
    <>
      {error && <p role="alert">{error}</p>}
      <label>
        Campagne audio{' '}
        <select
          value={campaign}
          onChange={(event) => setCampaign(event.target.value)}
        >
          {campaigns.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name}
            </option>
          ))}
        </select>
      </label>
      {campaign && (
        <div key={campaign} className="audio-studio-grid">
          <CollectionsEditor campaign={campaign} audio={audio} preset={false} />
          <CollectionsEditor campaign={campaign} audio={audio} preset />
          <Soundboard campaign={campaign} audio={audio} edit />
        </div>
      )}
    </>
  )
}

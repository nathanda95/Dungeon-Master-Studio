import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import { channels, type Channel, type GmAudio } from './gm-audio'
import { Control } from './obsidian'

const labels = {
  music: 'Musique',
  ambience: 'Ambiance',
  environment: 'Environnement',
  effects: 'Effets rapides',
}
type Asset = { id: string; name: string; mimeType: string }

export function Jukebox({ engine }: { engine: GmAudio }) {
  const [assets, setAssets] = useState<Asset[]>([])
  const [selected, setSelected] = useState<Partial<Record<Channel, string>>>({})
  const [loops, setLoops] = useState<Partial<Record<Channel, boolean>>>({})
  const [tracks, setTracks] = useState<Partial<Record<Channel, number>>>({})
  const [error, setError] = useState('')
  const [, tick] = useState(0)
  const [pending, setPending] = useState<Partial<Record<Channel, boolean>>>({})

  useEffect(() => {
    let active = true
    void command<Asset[]>('assets')
      .then((items) => {
        if (active)
          setAssets(
            items.filter((asset) => asset.mimeType.startsWith('audio/')),
          )
      })
      .catch((error: unknown) => {
        if (active) setError(errorMessage(error))
      })
    const timer = window.setInterval(() => tick((value) => value + 1), 400)
    return () => {
      active = false
      window.clearInterval(timer)
    }
  }, [])

  async function play(channel: Channel) {
    const id = selected[channel] ?? engine.trackId(channel)
    if (!id) return
    setError('')
    setPending((previous) => ({ ...previous, [channel]: true }))
    try {
      await engine.play(
        channel,
        id,
        loops[channel] ?? true,
        tracks[channel] ?? 1,
        assets.find((asset) => asset.id === id)?.mimeType,
      )
    } catch (error) {
      setError(`${labels[channel]} · ${errorMessage(error)}`)
    } finally {
      setPending((previous) => ({ ...previous, [channel]: false }))
    }
  }

  return (
    <section className="jukebox" aria-label="Jukebox">
      <div className="studio-actions">
        <label>
          Volume général{' '}
          <input
            type="range"
            min="0"
            max="1"
            step="0.01"
            value={engine.levels.master}
            onChange={(event) => {
              engine.setGain('master', Number(event.target.value))
              tick((value) => value + 1)
            }}
          />
        </label>
        <Control
          aria-pressed={engine.muted}
          onClick={() => {
            engine.setMute(!engine.muted)
            tick((value) => value + 1)
          }}
        >
          {engine.muted ? 'Rétablir le son' : 'Couper le son'}
        </Control>
        <Control
          onClick={() => {
            engine.stopAll()
            tick((value) => value + 1)
          }}
        >
          Tout arrêter
        </Control>
        <Control
          onClick={() => {
            if (!engine.crossfade('ambience', 'environment'))
              setError(
                'Lancez l’ambiance et l’environnement pour utiliser le fondu.',
              )
          }}
        >
          Fondu ambiance → environnement
        </Control>
      </div>
      <div className="audio-channels">
        {channels.map((channel) => (
          <fieldset key={channel} className="audio-track">
            <legend>{labels[channel]}</legend>
            <label>
              Fichier
              <select
                value={selected[channel] ?? engine.trackId(channel) ?? ''}
                onChange={(event) =>
                  setSelected((previous) => ({
                    ...previous,
                    [channel]: event.target.value,
                  }))
                }
              >
                <option value="">Choisir un fichier</option>
                {assets.map((asset) => (
                  <option key={asset.id} value={asset.id}>
                    {asset.name}
                  </option>
                ))}
              </select>
            </label>
            <div className="studio-actions">
              <Control
                disabled={
                  pending[channel] ||
                  !(selected[channel] ?? engine.trackId(channel))
                }
                onClick={() => void play(channel)}
              >
                Lire
              </Control>
              {channel !== 'effects' && (
                <>
                  <Control onClick={() => engine.pause(channel)}>Pause</Control>
                  <Control onClick={() => engine.seek(channel, 10)}>
                    +10 s
                  </Control>
                </>
              )}
              <Control onClick={() => engine.stop(channel)}>Arrêter</Control>
              {channel !== 'effects' && (
                <label>
                  <input
                    type="checkbox"
                    checked={loops[channel] ?? true}
                    onChange={(event) => {
                      setLoops((previous) => ({
                        ...previous,
                        [channel]: event.target.checked,
                      }))
                      engine.loop(channel, event.target.checked)
                    }}
                  />{' '}
                  Boucle
                </label>
              )}
            </div>
            <label>
              Gain canal{' '}
              <input
                type="range"
                min="0"
                max="1"
                step="0.01"
                value={engine.levels.channels[channel]}
                onChange={(event) => {
                  engine.setGain(channel, Number(event.target.value))
                  tick((value) => value + 1)
                }}
              />
            </label>
            <label>
              Gain piste{' '}
              <input
                type="range"
                min="0"
                max="1"
                step="0.01"
                value={tracks[channel] ?? 1}
                onChange={(event) => {
                  const value = Number(event.target.value)
                  setTracks((previous) => ({ ...previous, [channel]: value }))
                  engine.trackGain(channel, value)
                }}
              />
            </label>
            <span role="status">
              {pending[channel] ? 'Chargement' : engine.status(channel)}
            </span>
          </fieldset>
        ))}
      </div>
      {error && <p role="alert">{error}</p>}
    </section>
  )
}

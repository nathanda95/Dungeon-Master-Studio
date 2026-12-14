import { useEffect, useState } from 'react'
import { Monitor } from 'lucide-react'
import { command, errorMessage } from './desktop'
import { savePreferences } from './preferences'
import { Control } from './obsidian'

type Screen = { key: string; title: string }

export function PlayerControls({
  preferredTarget,
  onTarget,
}: {
  preferredTarget: string
  onTarget: () => void
}) {
  const [configuration, setConfiguration] = useState(false)
  const [screens, setScreens] = useState<Screen[]>([])
  const [opened, setOpened] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  useEffect(() => {
    if (!configuration) return
    let active = true
    async function refresh() {
      try {
        const [items, isOpen] =
          await command<[Screen[], boolean]>('player_screens')
        if (!active) return
        setScreens(items)
        setOpened(isOpen)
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
  }, [configuration])

  const target = screens.some((screen) => screen.key === preferredTarget)
    ? preferredTarget
    : ''

  async function act(name: string, args?: Record<string, unknown>) {
    setBusy(true)
    setError('')
    try {
      await command(name, args)
      const [items, isOpen] =
        await command<[Screen[], boolean]>('player_screens')
      setScreens(items)
      setOpened(isOpen)
    } catch (error) {
      setError(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="player-controls">
      <Control
        icon={Monitor}
        aria-expanded={configuration}
        aria-controls="configuration-joueurs"
        onClick={() => setConfiguration(!configuration)}
      >
        Écran joueurs
      </Control>
      <section
        id="configuration-joueurs"
        className="player-panel"
        hidden={!configuration}
        aria-label="Configuration de l’écran joueurs"
      >
        <label>
          Écran cible
          <select
            value={target}
            disabled={opened || busy}
            onChange={(event) => {
              if (savePreferences({ screen: event.target.value })) onTarget()
              else setError('Impossible d’enregistrer l’écran cible.')
            }}
          >
            <option value="">Choisir un écran</option>
            {screens.map((screen, index) => (
              <option key={index} value={screen.key}>
                {screen.title}
              </option>
            ))}
          </select>
        </label>
        <div className="studio-actions">
          <Control
            disabled={busy || opened || !target}
            onClick={() => void act('open_player', { target })}
          >
            Ouvrir en noir
          </Control>
          <Control
            disabled={busy || !opened}
            onClick={() => void act('fullscreen_player', { enabled: true })}
          >
            Plein écran
          </Control>
          <Control
            disabled={busy || !opened}
            onClick={() => void act('fullscreen_player', { enabled: false })}
          >
            Mode fenêtré
          </Control>
          <Control
            disabled={busy || !opened}
            onClick={() => void act('close_player')}
          >
            Fermer joueurs
          </Control>
        </div>
        {error && <p role="alert">{error}</p>}
      </section>
    </div>
  )
}

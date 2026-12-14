import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import type { GmAudio } from './gm-audio'
import {
  defaults,
  keyProblem,
  preferences,
  savePreferences,
} from './preferences'

type Backup = { id: string; path: string }

export function Settings({
  audio,
  onLayout,
  flush,
}: {
  audio: GmAudio
  onLayout: () => void
  flush: () => Promise<void>
}) {
  const [values, setValues] = useState(preferences)
  const [master, setMaster] = useState(audio.levels.master)
  const [entries, setEntries] = useState<Backup[]>([])
  const [message, setMessage] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    void command<Backup[]>('backup_list')
      .then(setEntries)
      .catch((cause: unknown) => setError(errorMessage(cause)))
  }, [])

  function save(changes: Partial<typeof defaults>) {
    if (!savePreferences(changes)) {
      setError('Impossible d’enregistrer les préférences locales.')
      return
    }
    setError('')
    setValues(preferences())
    onLayout()
  }

  async function backup(id?: string) {
    setBusy(true)
    setError('')
    setMessage('')
    try {
      if (id) {
        const path = await command<string>('backup_restore', { id })
        setMessage(`Copie restaurée et vérifiée dans ${path}`)
      } else {
        await flush()
        const result = await command<Backup>('backup_create')
        setEntries(await command<Backup[]>('backup_list'))
        setMessage(`Sauvegarde vérifiée dans ${result.path}`)
      }
    } catch (cause) {
      setError(errorMessage(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="dashboard">
      <h1 id="titre-espace-mj">Paramètres</h1>
      {error && <p role="alert">{error}</p>}
      <section className="card studio-card">
        <h2>Affichage et audio</h2>
        <p>
          Choisis l’écran cible depuis « Écran joueurs » dans la barre
          supérieure.
        </p>
        <label>
          Opacité du brouillard MJ{' '}
          <input
            type="range"
            min="0.1"
            max="1"
            step="0.05"
            value={values.fogOpacity}
            onChange={(event) =>
              save({ fogOpacity: Number(event.target.value) })
            }
          />
        </label>
        <label>
          Volume général{' '}
          <input
            type="range"
            min="0"
            max="1"
            step="0.01"
            value={master}
            onChange={(event) => {
              const value = Number(event.target.value)
              audio.setGain('master', value)
              setMaster(value)
            }}
          />
        </label>
        <label>
          <input
            type="checkbox"
            checked={values.compact}
            onChange={(event) => save({ compact: event.target.checked })}
          />{' '}
          Disposition compacte
        </label>
        <label>
          <input
            type="checkbox"
            checked={values.reducedMotion}
            onChange={(event) => save({ reducedMotion: event.target.checked })}
          />{' '}
          Réduire les animations
        </label>
        <form
          className="combat-actions"
          key={values.blackoutKey + values.muteKey}
          onSubmit={(event) => {
            event.preventDefault()
            const fields = new FormData(event.currentTarget)
            const blackoutKey = String(fields.get('blackout')).toUpperCase()
            const muteKey = String(fields.get('mute')).toUpperCase()
            const conflict = keyProblem(blackoutKey, muteKey)
            if (conflict) {
              setError(conflict)
              return
            }
            save({ blackoutKey, muteKey })
          }}
        >
          <label>
            Écran noir · Alt +{' '}
            <input
              name="blackout"
              size={2}
              maxLength={1}
              required
              defaultValue={values.blackoutKey}
            />
          </label>
          <label>
            Son hors saisie · Alt +{' '}
            <input
              name="mute"
              size={2}
              maxLength={1}
              required
              defaultValue={values.muteKey}
            />
          </label>
          <button>Enregistrer les raccourcis</button>
        </form>
        <label>
          Style des nouvelles découvertes{' '}
          <select
            value={values.revealStyle}
            onChange={(event) =>
              save({
                revealStyle: event.target.value as typeof values.revealStyle,
              })
            }
          >
            <option value="raw">Brut</option>
            <option value="shadow">Ombre</option>
            <option value="frame">Cadre</option>
          </select>
        </label>
        <label>
          Entrée des nouvelles découvertes{' '}
          <select
            value={values.revealAnimation}
            onChange={(event) =>
              save({
                revealAnimation: event.target
                  .value as typeof values.revealAnimation,
              })
            }
          >
            <option value="drop">Glissement</option>
            <option value="fade">Fondu</option>
            <option value="instant">Instantanée</option>
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={values.sceneFade}
            onChange={(event) => save({ sceneFade: event.target.checked })}
          />{' '}
          Fondu à la diffusion d’une scène
        </label>
        <button
          type="button"
          onClick={() => {
            save(defaults)
            audio.resetGains()
            setMaster(audio.levels.master)
          }}
        >
          Réinitialiser les préférences
        </button>
      </section>
      <section className="card studio-card">
        <h2>Sauvegardes</h2>
        <button disabled={busy} onClick={() => void backup()}>
          Créer une sauvegarde
        </button>
        {message && <p role="status">{message}</p>}
        <ul className="studio-list">
          {entries.map((entry) => (
            <li key={entry.id}>
              <time>
                {new Date(Number(entry.id.slice(0, 16))).toLocaleString(
                  'fr-FR',
                )}
              </time>
              <button disabled={busy} onClick={() => void backup(entry.id)}>
                Restaurer dans un dossier séparé
              </button>
            </li>
          ))}
        </ul>
      </section>
    </section>
  )
}

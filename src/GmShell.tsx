import {
  AudioLines,
  Castle,
  CircleDot,
  ClipboardList,
  House,
  LibraryBig,
  Map,
  Monitor,
  MonitorOff,
  Pause,
  Sparkles,
  Settings as SettingsIcon,
  Swords,
  UserRound,
} from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { command, errorMessage, isTauri } from './desktop'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { AudioStudio } from './AudioStudio'
import { Combat } from './Combat'
import { GmAudio } from './gm-audio'
import { Jukebox } from './Jukebox'
import { Library } from './Library'
import { NoteAutosave } from './note-autosave'
import { Control } from './obsidian'
import { PlayerControls } from './PlayerControls'
import { preferences, shortcut } from './preferences'
import { Settings } from './Settings'
import { ProjectionStage } from './ProjectionStage'
import { RevealStudio } from './RevealStudio'
import { Regie } from './Regie'
import { Sheets } from './Sheets'
import { Studio } from './Studio'
import { Welcome } from './Welcome'

type View =
  | 'accueil'
  | 'regie'
  | 'bibliotheque'
  | 'audio'
  | 'combat'
  | 'parametres'
  | 'preparation'
  | 'fiches'
  | 'revelations'
  | 'cartes'

const navigation = [
  {
    title: 'Espace de travail',
    links: [
      { label: 'Accueil', icon: House, view: 'accueil', desktop: false },
      {
        label: 'Préparation',
        icon: ClipboardList,
        view: 'preparation',
        desktop: true,
      },
      { label: 'Régie MJ', icon: CircleDot, view: 'regie', desktop: false },
      { label: 'Écran joueurs', icon: Monitor, view: null, desktop: false },
    ],
  },
  {
    title: 'Outils',
    links: [
      { label: 'Cartes', icon: Map, view: 'cartes', desktop: true },
      { label: 'Combats', icon: Swords, view: 'combat', desktop: true },
      { label: 'Audio', icon: AudioLines, view: 'audio', desktop: true },
      {
        label: 'Révélations',
        icon: Sparkles,
        view: 'revelations',
        desktop: true,
      },
      {
        label: 'Bibliothèque',
        icon: LibraryBig,
        view: 'bibliotheque',
        desktop: true,
      },
      { label: 'Fiches', icon: UserRound, view: 'fiches', desktop: true },
      {
        label: 'Paramètres',
        icon: SettingsIcon,
        view: 'parametres',
        desktop: true,
      },
    ],
  },
] as const

const projectionLabels = {
  waiting: 'En attente',
  live: 'En direct',
  frozen: 'Gelé',
  masked: 'Écran noir',
}

export function GmShell() {
  const [view, setView] = useState<View>('accueil')
  const [audio] = useState(() => new GmAudio())
  const [autosave] = useState(
    () =>
      new NoteAutosave((context, draft) =>
        command('journal_save', { context, draft }),
      ),
  )
  const [layout, setLayout] = useState(preferences)
  const [muted, setMuted] = useState(audio.muted)
  useEffect(() => audio.subscribe(() => setMuted(audio.muted)), [audio])
  const [mode, setMode] = useState<keyof typeof projectionLabels>('waiting')
  const [sessionTitle, setSessionTitle] = useState<string | null>(null)
  const [safetyError, setSafetyError] = useState('')
  const workspace = useRef<HTMLElement>(null)
  const focusOnNavigation = useRef(false)

  function navigate(next: View) {
    if (next === view) return
    focusOnNavigation.current = true
    setView(next)
  }

  useEffect(() => {
    if (focusOnNavigation.current) {
      workspace.current?.focus()
      focusOnNavigation.current = false
    }
  }, [view])

  useEffect(() => {
    if (!isTauri()) return
    let current = true
    function refresh() {
      void command<{
        sessionTitle: string | null
        mode: keyof typeof projectionLabels
      }>('gm_projection')
        .then((state) => {
          if (current) {
            setSessionTitle(state.sessionTitle)
            setMode(state.mode)
          }
        })
        .catch(() => undefined)
    }
    refresh()
    const timer = window.setInterval(refresh, 1500)
    return () => {
      current = false
      window.clearInterval(timer)
    }
  }, [])

  useEffect(() => {
    if (!isTauri()) return
    let active = true
    let stop: (() => void) | undefined
    let closing = false
    void getCurrentWindow()
      .onCloseRequested((event) => {
        event.preventDefault()
        if (closing) return
        closing = true
        void autosave
          .flush()
          .then(() => command('close_gm_after_journal'))
          .catch((error: unknown) => {
            closing = false
            setSafetyError(`Fermeture différée · ${errorMessage(error)}`)
          })
      })
      .then((unlisten) => {
        if (active) stop = unlisten
        else unlisten()
      })
      .catch((error: unknown) => {
        if (active) setSafetyError(errorMessage(error))
      })
    return () => {
      active = false
      stop?.()
    }
  }, [autosave])

  useEffect(() => {
    if (!isTauri()) return
    function keydown(event: KeyboardEvent) {
      const action = shortcut(event)
      if (!action) return
      event.preventDefault()
      if (action === 'blackout') {
        void command('projection_control', { control: 'blackout' }).catch(
          (cause: unknown) => setSafetyError(errorMessage(cause)),
        )
      } else {
        audio.setMute(!audio.muted)
      }
    }
    window.addEventListener('keydown', keydown)
    const timer = window.setInterval(
      () => {
        void autosave
          .flush()
          .then(() => command('backup_create'))
          .catch((cause: unknown) => {
            if (
              typeof cause !== 'object' ||
              !cause ||
              !('code' in cause) ||
              cause.code !== 'backupBusy'
            ) {
              setSafetyError(errorMessage(cause))
            }
          })
      },
      15 * 60 * 1000,
    )
    return () => {
      window.removeEventListener('keydown', keydown)
      window.clearInterval(timer)
    }
  }, [audio, autosave])

  return (
    <div
      className="shell"
      data-compact={layout.compact}
      data-reduced-motion={layout.reducedMotion}
    >
      <a className="skip-link" href="#espace-mj">
        Aller à l’espace MJ
      </a>
      <div className="brand">
        <Castle size={24} aria-hidden="true" />
        <span>Dungeon Master Studio</span>
      </div>
      <header className="top-bar">
        <div className="session">
          <strong>Espace MJ</strong>
          <span>{sessionTitle ?? 'Aucune session ouverte'}</span>
        </div>
        <div className="projection">
          {isTauri() ? (
            <>
              <span
                className="projection-indicator"
                data-mode={mode}
                role="status"
              >
                {projectionLabels[mode]}
              </span>
              <PlayerControls
                preferredTarget={layout.screen}
                onTarget={() => setLayout(preferences())}
              />
              <Control
                aria-pressed={muted}
                onClick={() => {
                  audio.setMute(!audio.muted)
                }}
              >
                {muted ? 'Rétablir le son' : 'Couper le son'}
              </Control>
              <Control
                icon={MonitorOff}
                onClick={() => {
                  setSafetyError('')
                  void command('projection_control', {
                    control: 'blackout',
                  }).catch((error: unknown) =>
                    setSafetyError(errorMessage(error)),
                  )
                }}
              >
                Écran noir
              </Control>
              {safetyError && <p role="alert">{safetyError}</p>}
            </>
          ) : (
            <>
              <span className="status">
                <MonitorOff size={16} aria-hidden="true" />
                Diffusion indisponible
              </span>
              <Control disabled icon={Monitor}>
                Écran joueurs
              </Control>
              <Control disabled icon={Pause}>
                Geler
              </Control>
              <Control disabled icon={MonitorOff}>
                Écran noir
              </Control>
            </>
          )}
        </div>
      </header>
      <nav className="navigation" aria-label="Navigation MJ">
        {navigation.map(({ title, links }) => (
          <section key={title}>
            <h2>{title}</h2>
            <ul>
              {links.map((link) => {
                const next = link.desktop && !isTauri() ? null : link.view
                return (
                  <li key={link.label}>
                    <Control
                      icon={link.icon}
                      disabled={!next}
                      aria-current={next === view ? 'page' : undefined}
                      onClick={next ? () => navigate(next) : undefined}
                    >
                      {link.label}
                    </Control>
                  </li>
                )
              })}
            </ul>
          </section>
        ))}
        <p className="navigation-note">
          Les rubriques grisées sont indisponibles.
        </p>
      </nav>
      <main
        id="espace-mj"
        className="workspace"
        aria-labelledby="titre-espace-mj"
        tabIndex={-1}
        ref={workspace}
      >
        {view === 'accueil' ? (
          <Welcome openRegie={() => navigate('regie')} />
        ) : view === 'regie' ? (
          <Regie audio={audio} autosave={autosave} />
        ) : view === 'audio' ? (
          <section className="dashboard">
            <h1 id="titre-espace-mj">Studio audio</h1>
            <Jukebox engine={audio} />
            <AudioStudio audio={audio} />
          </section>
        ) : view === 'combat' ? (
          <Combat audio={audio} />
        ) : view === 'parametres' ? (
          <Settings
            audio={audio}
            onLayout={() => setLayout(preferences())}
            flush={() => autosave.flush()}
          />
        ) : view === 'preparation' ? (
          <Studio openRegie={() => navigate('regie')} />
        ) : view === 'cartes' ? (
          <div className="regie-body map-editor-page">
            <ProjectionStage autosave={autosave} mapEditor />
          </div>
        ) : view === 'revelations' ? (
          <RevealStudio audio={audio} />
        ) : view === 'fiches' ? (
          <Sheets />
        ) : (
          <Library />
        )}
      </main>
    </div>
  )
}

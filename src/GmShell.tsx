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
  Swords,
} from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { isTauri } from './desktop'
import { Library } from './Library'
import { Control } from './obsidian'
import { PlayerControls } from './PlayerControls'
import { Regie } from './Regie'
import { Welcome } from './Welcome'

type View = 'accueil' | 'regie' | 'bibliotheque'

const navigation = [
  {
    title: 'Espace de travail',
    links: [
      { label: 'Accueil', icon: House, view: 'accueil' },
      { label: 'Préparation', icon: ClipboardList },
      { label: 'Régie MJ', icon: CircleDot, view: 'regie' },
      { label: 'Écran joueurs', icon: Monitor },
    ],
  },
  {
    title: 'Outils',
    links: [
      { label: 'Cartes', icon: Map },
      { label: 'Combats', icon: Swords },
      { label: 'Audio', icon: AudioLines },
      { label: 'Révélations', icon: Sparkles },
      { label: 'Bibliothèque', icon: LibraryBig },
    ],
  },
] as const

export function GmShell() {
  const [view, setView] = useState<View>('accueil')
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

  return (
    <div className="shell">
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
          <span>Aucune session ouverte</span>
        </div>
        <div className="projection">
          <span className="status">
            <MonitorOff size={16} aria-hidden="true" />
            Diffusion indisponible
          </span>
          {isTauri() ? (
            <PlayerControls />
          ) : (
            <Control disabled icon={Monitor}>
              Écran joueurs
            </Control>
          )}
          <Control disabled icon={Pause}>
            Geler
          </Control>
          <Control disabled icon={MonitorOff}>
            Écran noir
          </Control>
        </div>
      </header>
      <nav className="navigation" aria-label="Navigation MJ">
        {navigation.map(({ title, links }) => (
          <section key={title}>
            <h2>{title}</h2>
            <ul>
              {links.map((link) => {
                const next =
                  'view' in link
                    ? link.view
                    : link.label === 'Bibliothèque' && isTauri()
                      ? 'bibliotheque'
                      : undefined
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
          <Regie />
        ) : (
          <Library />
        )}
      </main>
    </div>
  )
}

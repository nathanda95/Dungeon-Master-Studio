import { AudioLines, Map, PanelRight, Radio } from 'lucide-react'
import { Control, Disclosure } from './obsidian'

const contextSections = ['Carte', 'Combat', 'Révélations', 'Notes', 'Public']
const audioChannels = ['Musique', 'Ambiance', 'Environnement', 'Effets rapides']

export function Regie() {
  return (
    <div className="regie">
      <div className="regie-body">
        <section className="scenes" aria-labelledby="titre-scenes">
          <h2 id="titre-scenes">Scènes</h2>
          <p>La préparation est indisponible.</p>
        </section>

        <section className="stage" aria-labelledby="titre-espace-mj">
          <header className="stage-bar">
            <h1 id="titre-espace-mj">Régie MJ</h1>
            <Control disabled icon={Radio}>
              Diffuser
            </Control>
          </header>
          <div className="stage-viewport">
            <div className="map-empty">
              <Map size={32} aria-hidden="true" />
              <p>Aucune carte affichée</p>
            </div>
          </div>
          <footer className="stage-footer">Vue privée MJ</footer>
        </section>

        <Disclosure
          title="Panneau contextuel"
          icon={PanelRight}
          className="context"
        >
          <ul className="context-list">
            {contextSections.map((label) => (
              <li key={label}>
                <span>{label}</span>
                <span>Indisponible</span>
              </li>
            ))}
          </ul>
        </Disclosure>
      </div>

      <Disclosure title="Audio et effets" icon={AudioLines} className="audio">
        <ul className="audio-channels" aria-label="Canaux audio">
          {audioChannels.map((label) => (
            <li key={label}>{label}</li>
          ))}
        </ul>
        <p>Lecture et mixage indisponibles.</p>
      </Disclosure>
    </div>
  )
}

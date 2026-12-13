import { ArrowRight } from 'lucide-react'
import { Campaigns } from './Campaigns'
import { isTauri } from './desktop'
import { Control } from './obsidian'

export function Welcome({ openRegie }: { openRegie: () => void }) {
  return (
    <div className="dashboard">
      <header className="page-heading">
        <h1 id="titre-espace-mj">Tableau de bord</h1>
        <p>Bienvenue, maître du jeu.</p>
      </header>
      <section className="card" aria-labelledby="titre-regie">
        <h2 id="titre-regie">Régie MJ</h2>
        <p>Ouvrir l’espace de travail privé du maître du jeu.</p>
        <Control variant="primary" icon={ArrowRight} onClick={openRegie}>
          Ouvrir la régie
        </Control>
      </section>
      {isTauri() && <Campaigns />}
    </div>
  )
}

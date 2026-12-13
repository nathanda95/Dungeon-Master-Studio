export function Welcome() {
  return (
    <>
      <header className="top-bar">
        <span className="wordmark">Dungeon Master Studio</span>
        <span className="window-role">Espace MJ</span>
      </header>
      <main className="workspace">
        <section className="welcome" aria-labelledby="welcome-title">
          <h1 id="welcome-title">Bienvenue, maître du jeu</h1>
          <p>
            Dungeon Master Studio fonctionne en local, sans connexion Internet.
          </p>
        </section>
      </main>
    </>
  )
}

# Dungeon Master Studio

Régie desktop de jeu de rôle en présentiel. Deux fenêtres, dés physiques, carte et brouillard, jukebox, initiative manuelle et révélations narratives. Direction artistique Obsidian.

L’application ouvre le tableau de bord dans une fenêtre MJ. La régie organise l’espace privé en zones de navigation, de scènes, de carte, de contexte et d’audio. Le dossier `docs/data/` contient le schéma SQLite de référence testé indépendamment. Son intégration à SQLx est prévue dans DMS-010 après le spike DMS-009.

## Démarrer sous Windows x64

Utiliser PowerShell et une copie de travail sur le système de fichiers Windows, par exemple `C:\dev\Dungeon-Master-Studio`. Si les changements sont encore dans WSL, copier les sources et les deux lockfiles vers Windows, en excluant les répertoires générés `node_modules`, `dist`, `src-tauri/target` et `src-tauri/gen`.

Installer Node.js 22 (22.13 minimum) ou 24, Rust via rustup, les Build Tools Visual Studio avec la charge **Développement Desktop en C++** (MSVC x64 et SDK Windows), et Microsoft Edge WebView2 Runtime. Les composants Rust et leurs versions sont définis dans `rust-toolchain.toml`. [Prérequis Windows de Tauri](https://v2.tauri.app/start/prerequisites/#windows)

Depuis la racine du projet, dans une nouvelle session PowerShell.

```powershell
npm install --global pnpm@10.34.10
rustup toolchain install 1.100.1-x86_64-pc-windows-msvc --profile minimal --component rustfmt,clippy
rustup override set 1.100.1-x86_64-pc-windows-msvc
pnpm install --frozen-lockfile
pnpm tauri dev
```

Vérifier qu'une seule fenêtre native intitulée **Dungeon Master Studio — Accueil MJ** s'ouvre sur le tableau de bord. Fermer puis relancer l'application pour vérifier que l'accueil s'affiche de nouveau.

## Recette du shell MJ

1. Depuis le tableau de bord, ouvrir **Régie MJ**. Vérifier la navigation et les scènes à gauche, l’espace carte au centre, le panneau contextuel à droite et la barre audio en bas.
2. À 1280 × 720 et 1920 × 1080, utiliser Tab, Entrée et Espace pour vérifier le focus visible et replier puis rouvrir **Panneau contextuel** et **Audio et effets** indépendamment.
3. Vérifier que les commandes de diffusion et les rubriques grisées restent désactivées. Revenir à **Accueil** depuis la navigation.

Les familles Inter, Cinzel et JetBrains Mono sont embarquées avec les icônes Lucide. Le CSS prévoit les replis locaux Segoe UI, Georgia et Consolas. Les licences distribuées avec l’application sont dans `public/licenses/`.

## Vérifications et recette hors ligne

```powershell
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
pnpm.cmd tauri build --no-bundle -- --locked
```

Utiliser `pnpm format` pour appliquer le formatage frontend. Le workflow [CI Windows](.github/workflows/ci.yml) lance les contrôles sur les pull requests vers `main` et les pushes sur `main`, puis compile l’exécutable Windows x64. Vitest vérifie le rendu statique et la configuration. La vérification de l’ouverture sous WebView2 reste une étape de recette manuelle.

L'installation initiale des dépendances peut utiliser Internet. Après la compilation, fermer le serveur de développement et couper Internet. Lancer `.\src-tauri\target\release\dungeon-master-studio.exe` et vérifier que le même accueil s'affiche. Cette recette suppose WebView2 déjà installé. En développement, Vite écoute uniquement sur `127.0.0.1:1420`. L'exécutable de production embarque les fichiers compilés.

Pour les règles de contribution, lire [AGENTS.md](AGENTS.md), la [baseline](docs/reference/BASELINE.md), le [backlog](docs/backlog/BACKLOG.md) et les [références graphiques](docs/design/OBSIDIAN.md).

## Références
- [DDD V1.0](docs/data/DMS_DDD_V1.0.md) et [migration de référence](docs/data/0001_initial.sql).
- [Maquettes Hi-Fi](docs/mockups/DMS_Obsidian_HiFi_v1.html) — ouvrir dans un navigateur.
- [Planche visuelle](docs/mockups/DMS_HiFi_planche.png).
- [Backlog structuré](docs/backlog/backlog.json) et [CSV](docs/backlog/backlog.csv).

La baseline synthétise PDD/FDD/TDD ; les textes originaux complets, rédigés dans la conversation, ne sont pas des fichiers joints à ce pack. Les éléments exacts du DDD et des maquettes sont inclus. Exporter éventuellement ces trois documents originaux dans `docs/reference/`.

### Character & Bestiary Update

La [conception D&D 2024](docs/reference/CHARACTER_BESTIARY_2024.md) décrit le jalon M7, la compatibilité des campagnes et la recette DMS-051. Les nouvelles campagnes affichent leur référentiel dans le tableau de bord.

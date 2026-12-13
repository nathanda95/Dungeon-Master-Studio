# Dungeon Master Studio

Régie desktop de jeu de rôle en présentiel. Deux fenêtres, dés physiques, carte et brouillard, jukebox, initiative manuelle et révélations narratives. Direction artistique Obsidian.

Ce dépôt contient initialement **la documentation de développement**, pas une application compilable. DMS-001 crée le socle. Le dossier `docs/data/` contient le schéma SQLite de référence testé indépendamment ; DMS-010 l’intègre à SQLx après le spike DMS-009.

## Démarrer
1. Lire [AGENTS.md](AGENTS.md), la [baseline](docs/reference/BASELINE.md), le [backlog](docs/backlog/BACKLOG.md) et les [références graphiques](docs/design/OBSIDIAN.md).
2. Ouvrir le dossier du dépôt dans Codex, puis utiliser le [prompt DMS-001](docs/backlog/prompts/DMS-001.md).
3. Exécuter les vérifications proposées et valider le ticket avant de passer au suivant. Les tests Windows physiques sont à réaliser sur le poste cible.

## Références
- [DDD V1.0](docs/data/DMS_DDD_V1.0.md) et [migration de référence](docs/data/0001_initial.sql).
- [Maquettes Hi-Fi](docs/mockups/DMS_Obsidian_HiFi_v1.html) — ouvrir dans un navigateur.
- [Planche visuelle](docs/mockups/DMS_HiFi_planche.png).
- [Backlog structuré](docs/backlog/backlog.json) et [CSV](docs/backlog/backlog.csv).

La baseline synthétise PDD/FDD/TDD ; les textes originaux complets, rédigés dans la conversation, ne sont pas des fichiers joints à ce pack. Les éléments exacts du DDD et des maquettes sont inclus. Exporter éventuellement ces trois documents originaux dans `docs/reference/`.

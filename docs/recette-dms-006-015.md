# Rapport et recette du lot DMS-006 à DMS-015

Le lot est local et soumis à validation. Le code de production et le banc d’essai démarrent avec des configurations distinctes.

| Ticket | Livrable et résultat disponible | État |
|---|---|---|
| DMS-006 | Canvas 2D et tuilage clairsemé. Pixels 1K/4K/8K et coutures vérifiés dans Chromium. [ADR](adr/0003-canvas-grandes-cartes.md) | READY FOR REVIEW |
| DMS-007 | Banc audio local, WAV/MP3/Ogg, gain, fondu programmé, boucle et saut. Vérifié dans Chromium. [ADR](adr/0004-audio-webview.md) | BLOCKED pour WebView2 et écoute |
| DMS-008 | Dix révélations, déduplication, instantané stable, caméra indépendante, noir. Vérifié dans Chromium et dans deux fenêtres Tauri/WSLg. [ADR](adr/0005-revelations-animees.md) | BLOCKED pour le test Windows |
| DMS-009 | Migration, interruption d’un processus et restauration WAL. [ADR](adr/0006-sqlite-restauration.md) | READY FOR REVIEW |
| DMS-010 | Dossier applicatif, pool SQLx et migration 0001, 44 tables et FK vérifiées. | READY FOR REVIEW |
| DMS-011 | Contrat public minimal, erreurs structurées, vérifications des labels et IDs, permissions Tauri. Refus natifs constatés sous WSLg depuis la fenêtre joueurs. | READY FOR REVIEW |
| DMS-012 | Tableau de bord des campagnes, création, modification, sélection, archivage et suppression d’une campagne archivée sans dépendance. Les campagnes référencées sont protégées par les FK. Un changement avec fenêtre joueurs ouverte demande confirmation. | READY FOR REVIEW |
| DMS-013 | Sessions liées à une campagne, transitions contrôlées, initialisation transactionnelle, une seule session en cours. Reprise privée et confirmation de réouverture. | READY FOR REVIEW |
| DMS-014 | Import natif, glisser-déposer, bibliothèque, aperçu privé, validation des formats, SHA-256 et copie gérée. La suppression retire la référence logique et préserve le fichier géré. | READY FOR REVIEW, recette graphique à faire |
| DMS-015 | Fenêtre joueurs noire, sélection, plein écran et fermeture indépendante. Détection logicielle de disparition d’écran testée, commandes natives exercées sous WSLg. | BLOCKED pour Windows physique, DPI et déconnexion réelle |

## Vérifications et environnement

WSL2 x64 Ubuntu 24.04, Ryzen 7 5700X, environ 15 Gio visibles, Tauri 2.13.1, Rust 1.100.1, Node 22.24.0, pnpm 10.34.10. Tests Chromium avec Playwright, essais natifs sous WSLg/WebKitGTK. Les preuves locales sont dans `~/dms-batch-preuves/`. Les captures de permissions et de parcours utilisent une instrumentation temporaire qui ajoute le résultat de test à la fenêtre et une base jetable.

```bash
pnpm install --frozen-lockfile
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets --features window-spike -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml --features window-spike
(cd docs/data && python3 validate_schema.py)
pnpm tauri build --debug --no-bundle -- --locked
pnpm tauri build --config src-tauri/tauri.lab.conf.json --debug --no-bundle -- --locked
```

Le lot utilise une limite de 32 Mio par fichier importé. Le stockage des médias conserve les originaux gérés, y compris si une référence non utilisée est retirée. Cette décision évite d’effacer les fichiers partagés ou nécessaires à une sauvegarde future. L’aperçu dépend des codecs de la WebView. La détection d’écran relit la géométrie et le DPI à intervalles d’environ une seconde. Une perte ou ambiguïté ferme l’écran joueurs et exige une ouverture explicite. Le plein écran et le placement dépendent du gestionnaire de fenêtres.

## Recette utilisateur sous WSLg

Depuis la racine du dépôt, lancer `pnpm tauri dev` pour le produit.

1. **Campagnes.** Créer Alpha et Beta, modifier Alpha puis sélectionner Beta. Archiver une campagne vide, la restaurer, puis la supprimer après confirmation. Vérifier la liste après relance.
2. **Sessions.** Dans Alpha, créer une session, la marquer prête et la lancer. Dans Beta, préparer une autre session et essayer de la lancer pendant qu’Alpha tourne. Vérifier le refus. Suspendre Alpha, relancer l’application et reprendre en privé. Clôturer puis tester la demande de confirmation pour rouvrir.
3. **Médias.** Dans Bibliothèque, importer une image et un son depuis le dialogue, puis glisser un lot contenant un doublon et un fichier invalide. Vérifier chaque résultat. Déplacer les fichiers d’origine hors de leur dossier et vérifier que les copies gérées restent lisibles. Vérifier qu’un fichier absent du dossier géré déclenche un message lors de l’aperçu en utilisant une copie de données de test.
4. **Fenêtres.** Dans la barre haute, choisir un écran et ouvrir les joueurs. Vérifier l’ouverture noire, le plein écran, la fermeture avec la croix, le maintien du MJ et la réouverture noire. Avec joueurs ouverte, changer de campagne et vérifier la demande de confirmation.

Fermer l’application. Pour le banc, lancer `pnpm tauri dev --config src-tauri/tauri.lab.conf.json`.

1. **Canvas.** Lancer **Profils 1K, 4K, 8K**. Vérifier les lignes « pixels OK » et « coutures OK ». À la souris, révéler une ligne continue, repeindre en Masquer, annuler puis rétablir. Vérifier que les régions hors du trait restent opaques.
2. **Audio.** Générer les quatre sons avec `python3 spikes/lab/fixtures.py ~/dms-audio-recette` (FFmpeg requis). Charger les quatre fichiers et écouter après **Lire les pistes**. Vérifier gain, effet simultané, déplacement, boucle, fondu et arrêt. Sur Windows, refaire cette étape avec WebView2 et noter chaque codec accepté ou refusé.
3. **Révélations.** Choisir **Ouvrir en noir**, puis retirer le noir et lancer les dix images. Pendant une animation, activer le noir et vérifier que toute la fenêtre joueurs est noire. Retirer le noir, changer la caméra et vérifier la stabilité des images. Réinjecter puis restaurer pour vérifier l’absence de rejeu.

Pour la recette Windows physique, refaire les scénarios fenêtres et révélations avec deux moniteurs en Bureau étendu. Mettre l’écran cible à gauche du principal avec une autre mise à l’échelle. Relever les coordonnées et le DPI affichés, vérifier visuellement le plein écran puis débrancher l’écran cible pendant le test. La fenêtre joueurs doit se fermer et rester fermée après rebranchement. Pour le démarrage PowerShell, utiliser `pnpm.cmd` à la place de `pnpm`.

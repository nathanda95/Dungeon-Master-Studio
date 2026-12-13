# ADR 0001 — Banc d’essai des fenêtres natives

**Ticket DMS-004 · Décision provisoire · Recette physique Windows requise**

## Décision proposée

Garder deux fenêtres Tauri de labels exacts `gm` et `player`. Le MJ sélectionne un écran parmi les écrans détectés par Rust. Pour le banc d’essai, Rust relit cette liste à chaque placement et identifie l’écran par sa géométrie physique et son facteur d’échelle. Une sélection absente ou indiscernable est refusée. Le mode fenêtré utilise la zone de travail. Le plein écran cible le centre physique de l’écran choisi.

Le banc d’essai requiert la feature Cargo `window-spike` et une configuration Tauri distincte. La fenêtre `player` charge une page noire dédiée, sans données de campagne. Sa seule permission d’application est de retourner le résultat borné d’une sonde. Cette sonde tente d’appeler une commande MJ inoffensive. Rust contrôle aussi le label de l’appelant dans chaque commande. L’activation ordinaire conserve le shell MJ et sa capability vide.

Les noms d’écran peuvent manquer et la géométrie peut changer après un déplacement dans les paramètres système, un changement de DPI ou un branchement. La clé de sélection ne sert que pendant l’essai. Les écrans indiscernables par géométrie et DPI ne sont pas sélectionnables individuellement. Les mesures d’une fenêtre immédiatement après l’ouverture ou une transition peuvent être transitoires. Actualiser avant de relever la position et vérifier visuellement l’écran de destination. La déconnexion pendant le plein écran et la récupération automatique restent à mesurer sur Windows. Le banc d’essai ne définit pas la politique de reprise de diffusion.

## Essais réalisés

Ubuntu 24.04.3 sous WSL2 x64, noyau 6.6.87.2, WSLg/XWayland, WebKitGTK 2.52.6, Rust 1.100.1, Tauri et CLI 2.13.1, Node 22.24.0, pnpm 10.34.10. XWayland a exposé trois écrans 1920 × 1080 à 100 %, aux origines (0, 0), (1920, 0) et (3840, 0).

```bash
pnpm install --frozen-lockfile
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --locked --manifest-path src-tauri/Cargo.toml --features window-spike
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --features window-spike --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml --features window-spike
pnpm tauri build --config src-tauri/tauri.spike.conf.json --features window-spike --debug --no-bundle -- --locked
```

Les six tests Vitest et les trois tests Rust ont réussi. Les tests Rust couvrent les refus de labels et le calcul de placement avec des origines négatives simulées et des zones de travail réduites.

Sur l’exécutable Tauri Linux, un script de contrôle temporaire dans la WebView MJ a appelé les mêmes commandes que l’interface et relu leur état natif. Ouverture noire sur XWAYLAND2, plein écran sur cet écran, retour au mode fenêtré, fermeture de `player` depuis le banc d’essai, maintien de `gm` et réouverture ont réussi. La commande de sonde était autorisée depuis `gm` et a renvoyé un refus ACL depuis `player` à l’ouverture et à la réouverture. Le placement fenêtré a été observé à (3878, 59) avec `xwininfo`. Une lecture Tauri immédiate avait indiqué (−32768, −32768). La preuve est conservée localement dans `~/dms004-preuves/smoke-natif.png` et `~/dms004-preuves/wslg-smoke.log`. Aucun essai navigateur ne sert de preuve native.

**Windows physique, deux moniteurs avec DPI différents et coordonnées négatives · NOT RUN.** La chaîne MSVC n’était pas disponible sur le poste d’exécution. La décision sur le placement et le plein écran Windows reste ouverte.

## Recette Windows x64

Utiliser PowerShell depuis une copie de travail sur un disque Windows avec Node, pnpm, Rust MSVC et WebView2 installés.

```powershell
pnpm.cmd install --frozen-lockfile
pnpm.cmd tauri dev --config src-tauri/tauri.spike.conf.json --features window-spike
```

1. Dans les paramètres d’affichage de Windows, choisir **Étendre** avec deux moniteurs. Placer l’écran cible à gauche du principal, puis donner aux écrans des échelles différentes, par exemple 100 % et 150 %.
2. Dans le banc d’essai, cliquer sur **Actualiser**. Relever les origines, résolutions, facteurs d’échelle et zones de travail. L’écran à gauche doit avoir une abscisse négative.
3. Sélectionner l’écran cible et cliquer sur **Ouvrir joueurs**. Vérifier que la fenêtre `player` est noire et que `gm` reste accessible. Après **Actualiser**, comparer l’écran observé à l’écran sélectionné.
4. Cliquer sur **Tester la commande MJ** et vérifier le succès côté MJ. Après **Actualiser**, le résultat côté joueurs doit indiquer **Refus ACL confirmé depuis player**.
5. Activer **Plein écran**, puis **Mode fenêtré**. Vérifier visuellement l’écran et les bordures, actualiser les mesures, puis fermer la fenêtre joueurs via sa barre de titre. Vérifier que `gm` reste ouverte et qu’une nouvelle ouverture arrive en noir.
6. Consigner les versions Windows et WebView2, la disposition et les DPI, les valeurs avant et après le plein écran, la preuve du refus ACL et le résultat de la fermeture indépendante.

Pour refaire la vérification avec un exécutable autonome, fermer le banc d’essai et utiliser `pnpm.cmd tauri build --config src-tauri/tauri.spike.conf.json --features window-spike --no-bundle -- --locked` avant de lancer `.\src-tauri\target\release\dungeon-master-studio.exe`.

# ADR 0002 — Instantané public et synchronisation IPC

**DMS-005 · Décision proposée après essai natif WSLg · Windows natif non mesuré**

## Décision proposée

Rust conserve le compteur synthétique. Le flux public ne contient que `streamId`, `revision` et `value`. Une connexion ouvre un nouveau flux à la révision zéro en gardant la valeur courante. La WebView joueurs s’abonne avant de demander l’instantané, tamponne les trames en vol et applique les révisions consécutives du flux courant. Un doublon ou une trame d’un ancien flux est ignoré. Une lacune ou un débordement du tampon déclenche une nouvelle lecture de l’instantané.

Les deltas publics passent par des événements ciblés. Le message synthétique privé passe par un canal Tauri créé dans la WebView MJ et associé à sa commande. Réserver les événements aux données publiques. Les capacités et les vérifications Rust limitent les commandes d’administration à `gm`; `player` peut lire l’instantané et renvoyer une observation structurée. Les observations mesurent la réplique et ne modifient pas l’état public. La vue joueurs reste noire pendant l’essai.

## Résultats

Ubuntu 24.04 sous WSL2 x64, WSLg/XWayland, WebKitGTK, Rust 1.100.1, Tauri 2.13.1, Node 22.24.0, pnpm 10.34.10. AMD Ryzen 7 5700X, 16 processeurs logiques visibles, 15 Gio de RAM visibles sous WSL.

Un script de contrôle temporaire dans la WebView MJ de l’exécutable Tauri Linux a lancé le banc, relu le rapport et fermé puis rouvert la WebView joueurs. Le test a envoyé un doublon de la première trame et sauté la troisième révision. La cadence nominale était de 30 Hz, avec quatre pas d’injection suivis de 180 pas de mesure. Chaque mesure utilise une horloge monotone Rust juste avant l’émission publique et se termine au retour de l’acquittement après application en JavaScript. Les percentiles utilisent le rang supérieur arrondi.

| Vérification | Résultat |
|---|---|
| Trafic | 184 événements publics émis, dont le doublon. 180 acquittements mesurés |
| Latence émission → application JS → acquittement Rust | p50 **1,17 ms**, p95 **1,73 ms** |
| Convergence | 1 doublon, 1 lacune. Autorité et réplique à la révision 184, valeur 184 |
| Confidentialité | 1 message sur le canal privé du MJ. 0 trame publique avec un champ inattendu observée par les joueurs |
| Reconnexion | Nouveau flux, révision 0, valeur 184 côté joueurs |
| Windows x64/WebView2 | **NOT RUN / NON MESURÉ** |

Preuve locale dans `~/dms005-preuves/natif.png`. Les valeurs décrivent une exécution avec de petits messages et ne couvrent ni le rendu de cartes ni le comportement Windows. La mesure inclut l’acquittement et ne mesure pas un rafraîchissement physique. Le volume en octets, les rafales après suspension et les flux de longue durée restent à mesurer avant un choix de production.

## Refaire l’essai sous WSLg

```bash
pnpm install --frozen-lockfile
pnpm test
pnpm tauri dev --config src-tauri/tauri.spike.conf.json --config src-tauri/tauri.ipc.conf.json --features window-spike
```

Le banc d’essai MJ affiche une section **Synchronisation IPC à 30 Hz** sous les mesures natives.

1. Choisir un écran, ouvrir la fenêtre joueurs et attendre qu’elle soit noire. Dans la fenêtre MJ, lancer l’essai IPC.
2. À la fin, actualiser le rapport. Comparer les trois champs `public` et `observed`. Vérifier `duplicates`, `gaps`, `samples`, `p50Ms` et `p95Ms`.
3. Vérifier `privateMessagesGm: 1` et `privateReceipts: 0`. La recette vérifie le canal MJ et la liste des champs publics du banc.
4. Fermer puis rouvrir joueurs. Actualiser le rapport. Vérifier que `streamId` a augmenté, que la révision est revenue à zéro et que la valeur est conservée.

Pour la recette Windows, exécuter les mêmes commandes avec `pnpm.cmd` depuis une copie sur un disque Windows avec MSVC et WebView2. Consigner séparément les mesures. Pour un exécutable autonome, utiliser `pnpm tauri build --config src-tauri/tauri.spike.conf.json --config src-tauri/tauri.ipc.conf.json --features window-spike --debug --no-bundle -- --locked`.

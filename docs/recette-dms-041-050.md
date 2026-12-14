# Recette DMS-041 à DMS-050

La recette utilisateur sous WSLg reste à reprendre après le redémarrage de Windows. Les campagnes des essais automatisés et Xvfb sont synthétiques et isolées de la base habituelle.

| Ticket | Livraison locale | État |
| --- | --- | --- |
| DMS-041 | Définitions et aperçu privé, import rapide, image seule, association aux scènes et préparation en régie | READY FOR REVIEW |
| DMS-042 | Couche HTML en espace écran, image publique autorisée, glissement de 800 ms, entrée instantanée, noir et gel prioritaires | READY FOR REVIEW |
| DMS-043 | Placement automatique, déplacement, taille, rotation et profondeur. Transformations à la fin du geste. | READY FOR REVIEW |
| DMS-044 | Groupes ordonnés, sélection partielle, intervalle par défaut de 250 ms, titre de 3 s et son de groupe unique | READY FOR REVIEW |
| DMS-045 | Masquage, rétablissement, épinglage, expiration, retrait, historique et rediffusion manuelle | READY FOR REVIEW |
| DMS-046 | Affichage Obsidian, Éditeur de cartes, contrôle au clavier, dispositions et état de diffusion | READY FOR REVIEW · revue de Nathan en attente |
| DMS-047 | Matrice de prérecette, médias 8K et dix PNG transparents, vérifications automatisées et Xvfb | BLOCKED · qualification Windows physique |
| DMS-048 | Profil NSIS 0.1.0, script d’assemblage, inventaire et calcul SHA-256, procédure de mise à jour | BLOCKED · dépend de DMS-047 et du test de l’installateur Windows |
| DMS-049 | Compendium SRD | BLOCKED · choix 2014 ou 2024 par Nathan, puis sélection et attribution du contenu |
| DMS-050 | Personnalisation des deux raccourcis de régie, style de révélation par défaut et fondus facultatifs | READY FOR REVIEW |

## Démarrer et préparer les médias

```bash
cd ~/Dungeon-Master-Studio
pnpm install --frozen-lockfile
python3 scripts/recette-v01.py ~/dms-recette-v01
pnpm tauri dev
```

Le script écrit dix PNG transparents originaux, une carte de 8192 × 8192 et un WAV synthétique. Choisis un dossier neuf s’il existe déjà. Reprends d’abord les recettes des [fenêtres, cartes et journal](recette-dms-016-025.md) et du [combat, de la préparation et du son](recette-dms-026-040.md).

## Révélations à essayer

1. Importe la carte et un glyphe. Dans Révélations, sélectionne uniquement l’image et enregistre. Ouvre l’aperçu privé, puis vérifie que l’écran joueurs est inchangé. Écris une note privée et un titre public, choisis le style et associe la définition à une scène.
2. Prépare et diffuse la carte. Depuis Révélations, publie deux fois la même image. La deuxième instance garde son propre centre et son propre ordre. Déplace, redimensionne et tourne la première dans l’aperçu MJ. Vérifie que le zoom de la carte ne change pas les images. Change la taille de l’écran joueurs et vérifie que la composition reste accessible.
3. Prépare un groupe avec les dix glyphes. Sélectionne trois glyphes et vérifie que seuls ceux-ci apparaissent. Lance ensuite le groupe entier. Teste le titre indépendant et un son de groupe pendant une musique. Gèle ou noircis en cours de séquence, puis reprends. Les entrées annulées ne repartent pas.
4. Épingle un glyphe et change de scène. Les autres sont retirés de la diffusion. Masque et rétablis le calque sans rejouer les entrées. Donne une durée à une nouvelle image, gèle plus longtemps que cette durée, puis dégèle. Vérifie que le compte à rebours reprend.
5. Retire trois glyphes. Ouvre l’historique, compare-les et rediffuse-en un volontairement. Après un redémarrage, la consultation reste privée et la projection reste noire. Diffuse la carte puis utilise « Reprendre la dernière disposition » pour revenir à l’état stabilisé, sans animation ni son. La rediffusion individuelle reste disponible depuis l’historique.
6. Dans Paramètres, tente d’affecter la même lettre aux deux raccourcis. Le conflit doit être visible. Configure ensuite deux lettres distinctes, active les animations réduites et vérifie les entrées instantanées. Désactive la réduction et teste le fondu de scène. Le noir doit interrompre le fondu et les révélations.

## Contrôle graphique DMS-046

Les neuf vues de la planche Obsidian ont servi de référence. Des captures MJ aux deux tailles ont été relevées sous Xvfb, avec une capture séparée côté joueurs. Les écrans conservent les contenus et commandes réellement disponibles. La disposition des formulaires et les données de recette diffèrent de la maquette. Revoir sur Windows avec les facteurs d’échelle habituels du PC.

| Vue | Vérification |
| --- | --- |
| Accueil | Texte et actions d’accès à la session lisibles, état de diffusion visible |
| Préparation | Liste et ordre des scènes, notes, modèles et associations utilisables |
| Régie | Scènes, aperçu, panneau contextuel et accès audio, à 1280 × 720 et 1920 × 1080 |
| Éditeur de cartes | Carte et outils disponibles, barres de défilement et gestes sans éléments tronqués |
| Combats | Tour actif et PV lisibles, boutons d’ordre utilisables au clavier |
| Audio | Canaux, playlists, presets et boutons d’effets |
| Révélations | Composition et historique, focus visible de bout en bout |
| Bibliothèque | Filtres, miniatures, aperçu et formulaires accessibles |
| Joueurs | Plein écran sans contrôles ni chrome de l’espace MJ, superposition et noir |

Parcours clavier avec Tab, Maj+Tab, Échap et raccourcis. Les contrôles textuels Obsidian sont testés sur les fonds de panneau. Les polices Inter, Cinzel et JetBrains Mono restent locales, avec leurs notices dans public/licenses.

## Qualification DMS-047

| Critère | État et preuve |
| --- | --- |
| Installation des dépendances verrouillées, formatage, lint, types, compilation | PASS local sous WSL Ubuntu 24.04 |
| Tests Rust, frontend, cloisonnement des fenêtres et migration | PASS local avec 32 tests frontend et 27 tests Rust. Le test Rust d’arrêt brutal vérifie le rollback et la restauration WAL. |
| Dix révélations simultanées et déduplication | PASS natif sous Xvfb sur une carte 8K avec dix glyphes, titre et dix découvertes en SQLite. Le test DOM vérifie l’absence de rejeu sur resynchronisation et l’effacement au noir. |
| Carte 8K | PASS rendu natif sous Xvfb via un PNG 8192 × 8192, deux fenêtres virtuelles. |
| Noir d’urgence | PASS sous Xvfb via Alt+B après le groupe. Capture joueurs de 630 × 475 uniforme RGB 0,0,0. |
| Confidentialité | PASS sur les contrats et tests ciblés. Données publiques validées par label et permissions. |
| Son et scénarios complets de partie | BLOCKED pour WebView2 et l’écoute physique. Les tests de logique audio et de groupe sont locaux. |
| Mesures p95 IPC, mémoire représentative et stabilité six heures | BLOCKED pour la campagne Windows de qualification. Une capture ou un instantané mémoire Xvfb ne suffit pas à valider ces objectifs. |
| DPI et deux écrans physiques | BLOCKED, test à réaliser sur le poste Windows. |
| CI distante Windows | NOT RUN sur ce lot local. |
| Restauration des médias | PASS local avec copie isolée et rejet d’un média altéré. |

### Campagne de stabilité Windows

Dans une version de recette Windows locale, relève CPU, RAM, carte graphique, version WebView2, résolutions et facteurs d’échelle. Exécute la partie P0/P1 avec la carte 8K, dix glyphes, musique et effets, brouillard, notes, combat et sauvegardes. Sur six heures, note tous les incidents, mesure les processus Tauri et WebView2 au démarrage puis à intervalle régulier, relève le p95 IPC et le rendu avec les mêmes jeux de données. Distingue la latence aller-retour d’une commande de la latence du geste au rendu. Consigne volumes, horodatages et protocoles. Termine par un crash contrôlé sur les données synthétiques, une reprise privée et une restauration isolée.

Le guide d’installation et les commandes de génération du paquet figurent dans les [notes de version V0.1.0](release-v0.1.0.md). L’installateur, le SHA-256 du binaire Windows et les étapes d’installation, mise à jour et désinstallation restent à produire ou exécuter sur Windows.

## Décisions et fichiers

- Nouveaux modules Rust reveal_studio.rs et projection_reveals.rs, migration 0003_reveal_studio.sql et permissions Tauri. La migration précédente reste intacte. Le serveur stocke l’historique et borne les positions et durées. Le flux public ne contient ni notes privées, ni références du catalogue, ni son.
- RevealStudio.tsx, reveal-layout.ts, reveal-player.ts et reveal.css construisent le studio, l’aperçu et le calque. player.tsx et projection-sync.ts appliquent les états stables et les entrées éphémères. Les composants de régie, préparation, paramètres, cartes et audio ont été adaptés.
- Un changement d’état de sécurité invalide les groupes en cours. Les épinglés restent en couche publique pendant un changement de scène explicite. Après un redémarrage, aucune découverte ne revient automatiquement à l’écran joueurs. Les durées des images actives sont enregistrées par intervalles d’environ une seconde.
- tests/reveal-production.test.ts et tests/obsidian-contrast.test.ts couvrent le calque, les raccourcis et les contrastes. scripts/recette-v01.py produit le jeu d’essai, et scripts/release-windows.ps1 avec tauri.release.conf.json préparent la livraison locale.


## Résultats et preuves locales

- Installation pnpm verrouillée, Prettier, ESLint, TypeScript, Vitest, Vite et contrôle du diff Git ont réussi sous WSL. Formatage Rust, compilation et Clippy strict avec window-spike ont réussi. Le test auxiliaire de crash a été exécuté par son test parent.
- Le profil Windows a été lu par la CLI Tauri lors du build WSL avec no-bundle. PowerShell a analysé le script de fabrication sans erreur de syntaxe. Le paquet NSIS et son fichier de sommes de contrôle restent à générer sous Windows.
- Les captures sont dans le dossier utilisateur dms-recette-041-050-preuves. La preuve 04 montre la carte 8K, les dix glyphes et le titre. La preuve 06 enregistre le noir. L’essai utilise deux fenêtres X11 à l’intérieur d’un seul écran virtuel Xvfb de 1920 × 1080.
- Pendant l’essai court de la carte 8K, un instantané Linux a relevé environ 196 Mio de RSS pour Tauri et 200 et 414 Mio pour les deux processus WebKit. Le RSS peut inclure des pages partagées. Il ne constitue pas un relevé de mémoire privée ou une mesure représentative de WebView2 sur six heures.
- Un premier essai du groupe a mis en évidence une erreur dans la requête SQLite. La requête a été corrigée et un test vérifie l’enregistrement de dix découvertes puis la conservation de leur historique après retrait.

- Après redémarrage du binaire natif, la fenêtre joueurs est d’abord noire. La diffusion de la carte seule ne montre aucun glyphe. « Reprendre la dernière disposition » rétablit les dix images, sans créer de découverte supplémentaire.

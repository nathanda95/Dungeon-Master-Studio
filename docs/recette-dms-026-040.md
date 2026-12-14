# Recette DMS-026 à DMS-040

Recette utilisateur reportée à après le redémarrage de Windows. Le lot précédent reste à vérifier sous WSLg. [Recette DMS-016 à DMS-025](recette-dms-016-025.md)

| Ticket | Livraison locale | État |
| --- | --- | --- |
| DMS-026 | Combat ad hoc, ordre indépendant de l’initiative, glisser-déposer et boutons, tour actif, rounds, suspension et reprise | READY FOR REVIEW |
| DMS-027 | PV, maximum et temporaires, variation arithmétique, historique privé et annulation par participant | READY FOR REVIEW |
| DMS-028 | Copie SQLite/WAL, manifeste SHA-256, médias référencés, rétention de 20 sauvegardes, restauration dans un dossier isolé | READY FOR REVIEW |
| DMS-029 | Préférences locales, écran et niveau d’opacité, volume, disposition, animations MJ, noir et mute au clavier | READY FOR REVIEW |
| DMS-030 | Médias synthétiques, procédure P0, profil de compilation NSIS x64 avec WebView2 hors ligne | BLOCKED pour la validation Windows physique |
| DMS-031 | Dossiers, catégories, étiquettes, favoris, miniature reconstruite à la demande, filtre et aperçu privé | READY FOR REVIEW |
| DMS-032 | Préparation d’une session modifiable, ordre des instances, sauvegarde en modèle, duplication, notes et copie du brouillard et des jetons | READY FOR REVIEW |
| DMS-033 | Grille calibrée, visibilité par fenêtre, mesure et alignement optionnel | READY FOR REVIEW |
| DMS-034 | Jetons image ou forme, déplacement, taille, rotation, marqueurs et annotations privées | READY FOR REVIEW |
| DMS-035 | Fiches PJ, bestiaire, variantes, aperçu, copie vers combat et report explicite des PV pour un PJ | READY FOR REVIEW |
| DMS-036 | Rencontre réutilisable, quantités, fiches et placement optionnel en jeu, combat actif protégé | READY FOR REVIEW |
| DMS-037 | Conditions et concentration, visibilité, expiration indicative et rappel après baisse de PV | READY FOR REVIEW |
| DMS-038 | Ordre public facultatif, round, actif et conditions autorisées, masquage et gel | READY FOR REVIEW |
| DMS-039 | Playlists, modes de lecture, presets multi-pistes et association aux scènes avec application volontaire | READY FOR REVIEW |
| DMS-040 | Soundboard avec catégories, favoris, raccourcis, répétition et arrêt par bouton ou par campagne | READY FOR REVIEW |

## Lancer sous WSL après redémarrage

Depuis un terminal dans la distribution qui contient le dépôt.

```bash
cd ~/Dungeon-Master-Studio
pnpm install --frozen-lockfile
pnpm tauri dev
```

Ouvre le panneau « Écran joueurs », choisis un écran et ouvre la fenêtre. Elle démarre noire. Si une fenêtre est encore absente, relève laquelle et conserve la sortie du terminal. Après l’ouverture des deux fenêtres, commence par la [recette précédente](recette-dms-016-025.md).

## Alpha P0 et installation Windows

Les ressources suivantes sont créées localement par le dépôt, sans téléchargement. Utilise un dossier neuf pour chaque génération.

```bash
python3 scripts/alpha-demo.py ~/dms-alpha-demo
```

Sous Windows, avec Node, pnpm et la chaîne Rust/MSVC x64 installés, exécute ces commandes dans une copie Windows du code à revoir. Les dépendances et la chaîne de compilation doivent être disponibles au moment de la compilation.

```powershell
pnpm install --frozen-lockfile
pnpm tauri build --config src-tauri/tauri.alpha.conf.json --target x86_64-pc-windows-msvc -- --locked
```

Le profil cible un installateur NSIS français avec l’installateur WebView2 hors ligne. Après compilation, relève le chemin de l’installateur dans la sortie. Installe l’alpha, coupe la connexion, démarre l'application et ouvre la fenêtre joueurs sur le second écran physique. Enchaîne le scénario suivant puis remplis les champs de validation.

1. Crée une campagne et une session de test. Passe la session « En cours ». Importe la carte PNG et le WAV générés. Prépare la carte en régie.
2. Ouvre l’écran joueurs. Vérifie le noir initial puis diffuse la carte. Révèle une zone et annule puis rétablis. Déplace la caméra MJ puis envoie-la volontairement. Contrôle le gel, le noir d’urgence et le rétablissement.
3. Dans Combats, crée « Patrouille », ajoute trois participants dont deux à initiative égale et un à −4. Trie volontairement, puis déplace un participant. Démarre, passe au round suivant, reviens d’un tour, suspends et reprends. Retire l’actif et contrôle le successeur.
4. Saisis des PV supérieurs au maximum et des PV négatifs. Amène un participant à zéro, puis annule son dernier changement. Contrôle que les autres PV et les actions sont préservés.
5. Écoute le WAV par le jukebox et teste pause et volume. Dans le journal, saisis une note privée, ferme puis rouvre l’application. Note, brouillard, caméra et combat doivent être récupérables côté MJ. L’écran joueurs reprend en noir et l’audio reste arrêté.
6. Dans Paramètres, crée une sauvegarde et restaure-la dans un dossier séparé. Vérifie que le dossier affiché contient `dms.sqlite` et le répertoire `media`. La copie active reste utilisable pendant l’opération.
7. Teste `Alt+B` pendant la saisie dans une note. Le noir doit être immédiat. `Alt+M` agit hors saisie. Change écran cible, volume, opacité et disposition, relance et contrôle leur persistance. Réinitialise puis vérifie que les données de campagne sont toujours là.

Validation physique à compléter par Nathan. Indique date, matériel, résultat installation hors ligne et résultat de la partie sur deux écrans. La signature humaine ouvre le jalon.

## Recette P1

1. **Bibliothèque.** Crée un dossier et son sous-dossier, puis tente de placer le premier sous le second. Associe une étiquette « Gué », cherche « gue » et filtre par image, catégorie et favori. Essaie de retirer le média utilisé par la scène.
2. **Préparation.** Sur une session brouillon, crée une scène et un modèle. Sur une session en cours, prépare une nouvelle scène pendant une diffusion et vérifie que les joueurs gardent la scène précédente. Capture une carte avec une zone révélée, duplique le modèle, instancie la copie et modifie son brouillard. Vérifie que l’original est indépendant. Réordonne les scènes par glisser-déposer, puis via les boutons.
3. **Carte.** Calibre une case, mesure entre deux points, tourne et zoome puis contrôle la distance. Active séparément les visibilités. Crée un jeton image et un jeton forme, déplace-les, essaie l’alignement et modifie taille et rotation. Vérifie que la version publique est occultée sous le brouillard et que le jeton privé et l’annotation se trouvent uniquement côté MJ.
4. **Fiches et rencontres.** Crée un PJ et une créature, puis une variante. Ajoute trois créatures depuis une rencontre préparée, avec placement sur une carte. Les PV doivent évoluer indépendamment et les jetons être privés à la création. Vérifie le refus d’une deuxième activation pendant le premier combat. Termine puis réactive le modèle. Reporte les PV d’un PJ uniquement avec confirmation.
5. **Combat public.** Ajoute une condition publique et une privée, puis une concentration. Baisse les PV du participant, vérifie le rappel et conserve la concentration. Fais avancer le round jusqu’à expiration indicative. Autorise l’affichage d’un seul participant et publie le panneau. Teste le tour de l’ennemi invisible, le gel et le noir. L’ordre joueurs ne signale aucun nom, portrait, PV, initiative ou condition privée.
6. **Audio.** Crée une playlist avec deux pistes et écoute la progression. Teste un preset musique + ambiance deux fois. Lie-le à une scène, prépare cette scène et vérifie que le son actuel continue. Applique l’ambiance volontairement depuis la régie. Teste un effet en parallèle de la musique, puis les trois modes de répétition et l’arrêt individuel et collectif. Vérifie `Alt+1` hors saisie.

## Choix techniques et limites

- Le backend Rust traite les mutations et génère les DTO joueurs avec une liste blanche. Le brouillard et les jetons utilisent les coordonnées natives de l’image, avec les jetons sous le masque. Les annotations restent dans les réponses MJ.
- La migration `0002_combat_effects.sql` ajoute les échéances indicatives. La reprise n’autorise pas automatiquement la diffusion ou le son. Une copie est faite avant une migration d’une base existante. Les sauvegardes périodiques se produisent toutes les quinze minutes quand l’application est ouverte et les sauvegardes manuelles attendent le flush des notes.
- Le retour arrière de tour modifie le tour et le round. L’annulation des PV est une action privée distincte, limitée au participant visé. Le report de PV sur la fiche ne s’exécute qu’après confirmation.
- Les effets et les playlists utilisent le moteur audio MJ du jukebox. Les effets sont limités à 4 Mio et 30 secondes. Le preset gère une piste par canal continu. Les révélations de production feront l’objet du lot suivant.
- La restauration produit et vérifie une copie séparée. Le remplacement de la base active par une sauvegarde nécessite une manipulation explicite hors application.
- L’installateur Windows, l’écoute sur WebView2, la recette WSLg physique, le test exhaustif de partie hors ligne et le double écran physique restent à effectuer.

## Vérifications d’exécution

| Environnement | Résultat |
| --- | --- |
| WSL Ubuntu 24.04 | Installation pnpm verrouillée, Prettier, ESLint, TypeScript, build Vite et contrôle du diff Git réussis |
| Vitest et jsdom | 27 tests réussis, dont glisser-déposer avec conservation de l’actif, préférences et raccourcis, audio partagé, répétition et arrêt |
| Rust et SQLite sous WSL | Formatage Rust, cargo check, Clippy strict et 24 tests avec le profil window-spike. Un test auxiliaire de crash est ignoré lors du parcours direct et exécuté par son test parent. |
| Tauri sous WSL et Xvfb | Une base isolée a servi à créer un combat, saisir une initiative de −4, démarrer le tour, redémarrer l’application, couper le son au clavier, créer une sauvegarde et restaurer le combat via les commandes de l’interface. |
| Windows physique et WebView2 | NOT RUN. La chaîne MSVC n’a pas été trouvée sur l’hôte et la recette est reportée après redémarrage. |
| Parcours UI complet | Sous jsdom, test ciblé du glisser-déposer du combat. Sous Xvfb, parcours combat et sauvegarde. Recette des parcours P1 complets et écoute sur le PC encore à faire. |

Les tests d’intégration couvrent la confidentialité du DTO des jetons, les copies de scènes et de fiches, trois participants indépendants dans une rencontre, les transactions du catalogue audio, le rollback SQLite et la détection d’un média altéré dans une sauvegarde. Le disque plein a été simulé à l’écriture du manifeste. Le périphérique physique n’a pas été saturé.

## Fichiers du lot

- Backend créé dans src-tauri/src. combat.rs, combat_effects.rs, backup.rs, library.rs, studio.rs, tokens.rs, sheets.rs, encounters.rs et audio_catalog.rs. La migration 0002_combat_effects.sql complète le schéma versionné.
- Backend adapté. database.rs et production.rs raccordent les sauvegardes et les commandes. assets.rs, maps.rs et projection.rs alimentent la bibliothèque et la diffusion autorisée. main.rs et permissions/production.toml enregistrent les modules et leurs permissions.
- Interface créée dans src. Combat.tsx, CombatEffects.tsx, Encounters.tsx, Settings.tsx, Sheets.tsx, Studio.tsx, MapLayers.tsx, AudioStudio.tsx, preferences.ts, library-search.ts et playlist.ts.
- Interface adaptée. GmShell.tsx, Library.tsx, PlayerControls.tsx, Regie.tsx, MapWorkspace.tsx, MapRenderer.tsx, ProjectionStage.tsx, fog-render.ts, map-geometry.ts, gm-audio.ts, desktop.ts, player.tsx, projection-sync.ts, player.html et les feuilles de style.
- Vérification et distribution. tests/advanced-controls.test.ts, tests/combat.test.tsx, tests/gm-audio.test.ts et les tests Rust associés. scripts/alpha-demo.py et src-tauri/tauri.alpha.conf.json fournissent les médias de recette et le profil d’installation.

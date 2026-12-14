# DMS-016 à DMS-025 — première tranche de recette

Le lot précédent DMS-006 à DMS-015 a été validé par Nathan et publié au commit `0d609ae`. Ce document suit la tranche de projection en cours dans le lot suivant.

**Recette utilisateur reportée à après le redémarrage de Windows.** L’application et Vite démarraient, mais WSLg laissait les fenêtres invisibles. Une fenêtre graphique X11 indépendante présentait le même symptôme. Les vérifications locales ci-dessous ne valent pas validation utilisateur.

| Ticket | État du travail local |
|---|---|
| DMS-016 | Workspace privé, image Live, image publiée, gel et noir prioritaire. Contrôles dans la régie et accès au noir depuis la barre haute. |
| DMS-017 | Instantané versionné, remplacement public ciblé, tampon d’initialisation et resynchronisation. Test natif Linux réalisé. La latence de cette intégration Windows reste non mesurée. Ce parcours n’émet aucun effet éphémère. |
| DMS-018 | Création et diffusion explicite d’une illustration, d’un portrait, d’un document ou d’une carte de base. La référence Live est gardée en base et le démarrage reste privé. |
| DMS-019 | Renderer React Konva commun et géométrie Map Space, référence et instance SQLite. |
| DMS-020 | Déplacement, zoom au pointeur, rotation, ajustement et caméras distinctes. Envoi explicite ou suivi volontaire. |
| DMS-021 / DMS-022 | Masque public opaque et outils MJ. Journal SQLite des opérations par instance, commit du pinceau au relâchement, formes, historique et branche redo. |
| DMS-023 / DMS-024 | Jukebox et studio audio. Contexte Web Audio unique côté MJ, lecture de fichiers gérés, mute et gains. Écoute sous WebView2 reportée. |
| DMS-025 | Journal privé de session ou scène, historique des notes, sauvegarde automatique et vidage du brouillon avant fermeture. |

Rust transmet l’identifiant du flux, sa révision, le drapeau noir, le MIME, un jeton opaque de média et, pour une carte publiée, sa caméra publique et les seules opérations de brouillard appliquées. Les octets de l’image sont accessibles via la commande publique et son jeton courant. Les notes, le contexte de préparation et la caméra MJ restent privés. Le gel garde l’image déjà publiée. La réouverture normale de la fenêtre reprend l’image autorisée dans le même processus. Le redémarrage de l’application et la perte d’écran effacent l’autorisation temporaire.

## Essai technique réalisé

Tauri/WebKitGTK sous Ubuntu WSL2 x64, dans un affichage virtuel Xvfb 1920 × 1080. Une copie jetable du bundle MJ a piloté les commandes sur une base SQLite isolée. Les captures sont dans `~/dms-next-preuves`. Le pixel central de la fenêtre joueurs a donné, dans l’ordre, noir, A rouge, A pendant la préparation de B, noir pendant le gel, A après retrait du noir, B bleue après diffusion, puis B après réouverture. Ce test n’utilise pas d’écran physique.

Un essai natif supplémentaire a vérifié le noir initial d’une carte, la révélation du centre en bleu, le retour au noir par annulation et le rétablissement du bleu. Les commandes ont confirmé que la seconde carte gardait son brouillard indépendant, que la caméra privée se persistait et que le journal restait accessible au MJ. Le test SQLite couvre aussi la branche redo et le rechargement de la base.

L’essai natif du jukebox a affiché **En lecture** pour un WAV synthétique. WebKitGTK avait refusé le média via l’URI personnalisée lors d’un premier essai. Le moteur peut alors réessayer depuis une URL Blob privée. Les réponses aux requêtes partielles sont testées côté Rust. La lecture audio simultanée est couverte par un adaptateur de test, et l’écoute physique, le seek avec la WebView cible et le comportement de la diffusion par plages sous WebView2 restent à valider.

Le renderer rasterise le masque à la taille du viewport, avec des valeurs d’alpha binaires côté joueurs. Il limite les allocations du masque sur les grandes cartes. Les mesures de rendu interactif 8K sous Windows et DPI mixtes restent ouvertes. Le panneau audio est disponible dans la régie et le studio audio. L’écran de combat dédié relève d’un ticket ultérieur.

Les contrôles locaux couvrent le formatage, lint, typecheck, 19 tests Vitest, 15 tests Rust, Clippy, le build frontend et le build Tauri Linux. Le processus enfant du test SQLite est lancé par son test parent. Les fixtures de géométrie 1K, 4K et 8K passent sous Vitest. Le profil de pixels Chromium de cette tranche n’a pas abouti à cause d’un délai d’attente. Les captures de pixels 2D et la synchronisation native proviennent de l’essai Xvfb sur une carte synthétique.

## Refaire sur WSLg

Depuis la racine du dépôt, lancer `pnpm tauri dev`.

1. Importer deux images différentes en Bibliothèque. Sur le tableau de bord, sélectionner une campagne et lancer une session prête en privé.
2. Ouvrir un écran joueurs, puis la régie. Créer une scène pour A et diffuser. Préparer B et vérifier que seule la fenêtre MJ affiche B.
3. Geler, vérifier que le bouton Diffuser est indisponible, puis activer le noir depuis la barre haute. Retirer le noir. L’image A et l’état Gelé doivent revenir. Dégeler avant de diffuser B.
4. Fermer puis rouvrir l’écran joueurs. Il doit retrouver B. Quitter entièrement l’application, la relancer et ouvrir les joueurs. La dernière scène Live doit rester identifiable côté MJ et l’écran joueurs doit démarrer noir.
5. Si une copie de données de test est disponible, déplacer le média géré d’une scène et essayer de diffuser cette scène. Le MJ doit voir une erreur et la fenêtre joueurs rester neutre.

La recette Windows/WebView2 et la latence de projection de cette tranche sont **NOT RUN**.

## Suite de la recette à reprendre après le redémarrage

1. **Cartes et caméra.** Créer une scène carte depuis une image gérée et la diffuser. Déplacer, zoomer au pointeur et tourner côté MJ. Vérifier que la vue joueurs reste stable, puis essayer **Envoyer la caméra** et **Suivi joueurs**. Refaire après un redimensionnement de la fenêtre.
2. **Brouillard.** Tracer rapidement avec le pinceau et vérifier que les pixels non révélés restent noirs chez les joueurs. Alterner révélation et masquage, puis tester rectangle, polygone et Échap. Tester annulation, rétablissement, puis nouveau trait après annulation. Il doit supprimer la branche de rétablissement. Créer une seconde scène à partir de la même image et vérifier la séparation des brouillards. Revenir après relance et vérifier la relecture.
3. **Audio.** Depuis la régie ou le studio Audio, charger musique, ambiance, environnement et un effet court. Essayer volume, boucle, pause, saut, fondu et mute. Changer de vue, fermer les joueurs et vérifier que l’audio reste côté MJ. Relancer l’application et vérifier que les gains sont conservés sans reprise audio automatique.
4. **Journal.** Dans la régie, écrire une note de session et une note de scène. Fermer aussitôt la fenêtre MJ et vérifier à la relance que le dernier texte est conservé. Vérifier le retour d’état de sauvegarde et l’absence de notes dans la fenêtre joueurs.

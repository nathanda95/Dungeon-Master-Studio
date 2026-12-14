# Baseline de conception — DMS V0.1

Synthèse opérationnelle rédigée pour le backlog à partir du PDD V1.1, FDD V1.0 et TDD V1.0 validés dans la conversation AppDND. Ce fichier n’est pas leur transcription intégrale. Le DDD et les maquettes sont joints dans leur version originale. Si les trois documents complets sont exportés, les placer dans `docs/reference/` sans écraser cette synthèse. En cas de divergence, demander une décision humaine et documenter l’ADR ; ne pas modifier la conception validée silencieusement.

## Produit (PDD V1.1)
- Windows x64, français, local-first hors ligne, monolithe desktop pour MJ en présentiel. Deux fenêtres : GM privée et player publique. Aucun compte, serveur, cloud, abonnement, jet de dés numérique ou résolution automatique D&D.
- Preview et Live distincts ; seuls les éléments volontairement publiés sont montrés. Noir d’urgence couvre tous les calques, gel conserve le dernier rendu ; audio indépendant de la diffusion. Ouverture initiale noire, réouverture normale restaure snapshot si autorisé, déconnexion/redémarrage exigent une reprise volontaire. Pas de rejeu des effets.
- V0.1 P0 : campagnes/sessions, import local, images/cartes, caméras, brouillard manuel, mixage audio, initiative/ordre/PV manuels, notes et sauvegarde. P1 : scènes, grille/tokens, fiches, rencontres, conditions/concentration, playlists/presets/soundboard, révélations. P2 : SRD initial, personnalisation et transitions supplémentaires. V0.2 tactique avancée ; V0.3 campagne complète ; V0.4 immersion dynamique.
- Aucun jet numérique, aucun calcul de dégâts/attaque/sauvegarde imposé. L’initiative est saisie à la main ; tri volontaire ; ordre effectif indépendant. Les PV personnalisés sont autorisés et zéro PV n’est pas une mort automatique. Les concentrations restent manuelles.

## Spécifications (synthèse FDD V1.0)
| Module | Références | Contrat essentiel |
|---|---|---|
| APP | APP-001 à 007 | Dashboard, shell, régie persistante, panneaux, recherche privée, notifications privées, annulation/confirmation. |
| WIN | WIN-001 à 007 | labels gm/player, écran choisi, plein écran, fermeture indépendante, réouverture et déconnexion sûre. |
| CAM/SES | CAM-001 à 006, SES-001 à 006 | Campagnes isolées, session unique en cours, cycle brouillon/préparée/en cours/suspendue/terminée/archivée ; pas de diffusion/audio automatique. Duplication complète campagne différée. |
| AST | AST-001 à 008 | Import PNG/JPG/WebP et MP3/WAV/OGG sous réserve de codecs, fichiers copiés, hash, aperçu privé, dossiers/tags, suppression protégée. |
| SCN/PRJ | SCN-001 à 008, PRJ-001 à 009 | Préparation et Live séparés, scènes modèles/instances, diffusion volontaire, gel, blackout prioritaire, snapshot privé/public distinct. Pas de déclenchement auto de rencontre/révélation. |
| MAP/FOG | MAP-001 à 011, FOG-001 à 014 | Caméras distinctes, grille carrée, coordonnées natives, pinceau/rectangle/polygone reveal/hide, undo/redo, masque opaque joueurs. Vue MJ opacité proposée 65 %. Vision dynamique V0.4, zones sorts avancées V0.2. |
| TKN | TKN-001 à 010 | Token public soumis au fog, ennemi privé par défaut ; glisser libre et snap optionnel, retrait sans suppression fiche ; suivi de mouvement avancé V0.2. |
| AUD/SFX | AUD-001 à 012, SFX-001 à 006 | Un moteur MJ, music/ambience/environment/effects, gains piste/canal/master, loop/fondu/crossfade, playlists, presets volontairement appliqués, soundboard overlap/restart/ignore. |
| ENC/CMB | ENC-001 à 008, CMB-001 à 024 | Modèle rencontre, instances individuelles, ordre manuel, rounds, PV et undo, conditions et concentration ; rappel sans résolution, DD avancé V0.2 ; ennemis privés exclus de l’ordre public. |
| CHR/BST | CHR-001 à 007, BST-001 à 007 | Fiches initiales avec identité, portrait, CA/PV/vitesse/niveau, notes et actions descriptives simples ; variantes, consultation rapide ; fiche complète et inventaire reportés. |
| JRN/RUL | JRN-001 à 006, RUL-001 à 007 | Notes privées avec sauvegarde ; référentiel versionné facultatif, règles maison ; contenu SRD soumis au choix 2014/2024 et à la licence. |
| SAV/CFG | SAV-001 à 008, CFG-001 à 007 | Persistance, erreurs visibles, sauvegardes cohérentes, réglages et sécurité clavier. |
| FUT | NPC/QST/LOR/DOC/EXP | V0.3 : PNJ, quêtes, encyclopédie, documents, export/import complet ; images d’indices déjà possibles en V0.1 via REV. |

### Révélations (REV-001 à 033)
- Image seule suffisante, PNG transparent, nom/titre/description facultatifs ; informations privées exclues du DTO. Création rapide depuis fichier ou bibliothèque et préparation par groupes.
- Couche HTML au-dessus carte, fog, combat ; en dessous transitions/noir. Coordonnées écran normalisées (centre x/y dans [0,1], largeur relative à la plus petite dimension du viewport, rotation en degrés), caméra indépendante, proportions conservées. Images multiples et indépendantes, nouvelles instances sans déplacer les précédentes, transformations et profondeur depuis MJ.
- Animation glissement 800 ms, entrée bord supérieur, rotation initiale jusqu’à 25°, légère inertie/overshoot ; instantané si mouvement réduit. Titre indépendant 3 s ; groupe successif 250 ms ; son facultatif, une fois par groupe par défaut, audio joué uniquement par MJ. Aucun moteur physique requis.
- Par défaut persistance jusqu’au retrait ; masquage temporaire conserve disposition ; pin survit aux scènes, non-pinnées retirées par défaut ; durée optionnelle, gel suspend les expirations. Retrait ne détruit pas historique ; ancienne découverte rediffusable. Une révélation n’attribue jamais objet/quête ni ne clôt un combat.
- Pendant gel/noir : ne pas lancer de nouvelle séquence automatique ; publication bloquée si écran indisponible/gelé, relance explicite après reprise. Une animation interrompue par noir peut restaurer son état stabilisé sans rejeu. Aucun effet sonore rejoué après resync, réouverture, crash ou reprise. Dix images simultanées = objectif de recette, pas limite arbitraire.

## Architecture (synthèse TDD V1.0)
- Tauri 2, Rust, React/TypeScript/Vite, pnpm, Zustand, Tailwind, Konva/React Konva, Canvas 2D, Web Animations API, Web Audio, SQLite/SQLx, Serde, UUID, Lucide, Vitest/Playwright et tests Tauri natifs. Versions verrouillées après spikes ; préférer Web Animations API sans dépendance de plus. Backend autorité métier, pas d’accès SQL frontend. Modules Presentation/Application/Domain/Infrastructure ; abstractions pragmatiques. Frontends distincts même projet, aucun module admin initialisé dans player.
- IPC : commandes validées, événements ciblés, canaux si utiles ; labels vérifiés en Rust ET capabilities/permissions. Liste blanche DTO public. Snapshot + streamId + révision monotone, buffer initial et resync sur lacune. Événements éphémères avec eventId dédupliqués, jamais dans snapshot. 30 Hz initial pour gestes, regroupement, commit final et rollback cohérent ; aucun verrou global durant I/O. Blackout non bloqué par opérations longues.
- Map Space en pixels, Grid Space en cases, Viewport Space pour caméra, Screen Space pour reveals. Masque fog journal d’opérations + curseur, checkpoints reconstructibles, cache borné, rendu opaque joueur. Carte complète peut résider dans player : protection visuelle locale, pas cryptographique ; aucune note/token privé dans état public.
- AudioContext unique à la racine MJ, sources longues streaming et buffers courts, gains indépendants, pas de reprise automatique. Valider codecs et WebView2 ; fallback Rust seulement si spike le justifie.
- SQLite STRICT, UUID texte, ms UTC, FK par connexion, WAL/busy timeout, transactions ; état runtime de projection non persisté comme autorisation. Fichiers hors BLOB, SHA-256, chemins gérés et validés, copies temporaires, miniatures reconstructibles. Backups compatibles WAL (API backup/VACUUM INTO), ressources/manifeste/hashes, 15 min et 20 récents proposés, sauvegarde avant migration et clôture. Pas de suppression des ressources encore requises par un backup.
- Objectifs mesurés : 60 FPS nominal, p95 IPC <100 ms, carte 8192², dix révélations, six heures sans incident bloquant, démarrage <3 s sur matériel adapté. Ne pas déclarer un objectif atteint sans mesure. Windows physique et CI desktop nécessaires ; Playwright seul n’est pas la preuve native.
- Aucune télémétrie, scripts/CDN distants ni accès fichier arbitraire ; logs sans secrets. Installation NSIS x64 avec prérequis WebView2 disponibles hors ligne ; données utilisateur préservées à mise à jour.

## Arbitrages de backlog
Les six spikes sont des tickets distincts ; un résultat bloqué ou négatif n’est pas une validation. M3 constitue un alpha P0 de secours, pas la V0.1 complète. Les fonctionnalités P1 peuvent être travaillées en parallèle lorsque les dépendances sont prêtes, sans repousser le socle P0. Les tickets 049–050 sont facultatifs. Les documents originaux et la revue humaine prévalent sur une simplification du backlog.

## Extension Character & Bestiary

Le jalon M7 complète les périmètres produit, fonctionnel et technique de cette synthèse. Voir la [conception D&D 2024](CHARACTER_BESTIARY_2024.md).

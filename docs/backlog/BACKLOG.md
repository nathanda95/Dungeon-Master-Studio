# Development Backlog V1.0 — Dungeon Master Studio

**Dépôt :** https://github.com/nathanda95/Dungeon-Master-Studio  
**Cible :** V0.1.0 Windows  
**État initial :** aucun ticket implémenté ou validé.  
**Références :** PDD V1.1, FDD V1.0, TDD V1.0, DDD V1.0, DA Obsidian et maquettes Hi-Fi validés.

Les fiches et prompts sont autonomes. Les dépendances imposent un ordre partiel ; on peut avancer sur un autre ticket prêt, sans lancer plusieurs mutations concurrentes des mêmes modules. Les tailles S/M/L sont relatives et ne sont pas des délais. Priorités P0 socle, P1 V0.1 complète, P2 option. Tous les tickets sont TODO ; validation humaine requise.

## Jalons et tickets

### M0 — Fondations techniques

**Sortie :** Scaffold + design system + CI + six spikes ; décision écrite pour chaque spike. Le spike révélations est P1 et peut rester ouvert sans bloquer le socle P0.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-001](tickets/DMS-001.md) | Initialiser le dépôt Tauri 2 | P0 | M | — |
| [DMS-002](tickets/DMS-002.md) | CI et qualité du code | P0 | M | DMS-001 |
| [DMS-003](tickets/DMS-003.md) | Design system Obsidian et shell MJ | P0 | M | DMS-001, DMS-002 |
| [DMS-004](tickets/DMS-004.md) | Spike fenêtres natives | P0 | S | DMS-001 |
| [DMS-005](tickets/DMS-005.md) | Spike IPC et synchronisation | P0 | M | DMS-004 |
| [DMS-006](tickets/DMS-006.md) | Spike Canvas et grandes cartes | P0 | M | DMS-001 |
| [DMS-007](tickets/DMS-007.md) | Spike audio WebView2 | P0 | M | DMS-001 |
| [DMS-008](tickets/DMS-008.md) | Spike révélations animées | P1 | M | DMS-005, DMS-006 |
| [DMS-009](tickets/DMS-009.md) | Spike SQLite et restauration | P0 | M | DMS-001 |

### M1 — Première diffusion

**Sortie :** Deux fenêtres, image A publique pendant préparation B, gel/noir, reprise sécurisée.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-010](tickets/DMS-010.md) | Infrastructure SQLite et migrations | P0 | M | DMS-002, DMS-009 |
| [DMS-011](tickets/DMS-011.md) | Contrats IPC et autorité Rust | P0 | M | DMS-005, DMS-010 |
| [DMS-012](tickets/DMS-012.md) | Campagnes et tableau de bord | P0 | M | DMS-003, DMS-010, DMS-011 |
| [DMS-013](tickets/DMS-013.md) | Sessions et cycle de vie | P0 | M | DMS-012 |
| [DMS-014](tickets/DMS-014.md) | Import et accès aux ressources locales | P0 | L | DMS-010, DMS-011, DMS-003 |
| [DMS-015](tickets/DMS-015.md) | Gestionnaire natif de fenêtres | P0 | M | DMS-004, DMS-011, DMS-003 |
| [DMS-016](tickets/DMS-016.md) | Machine d'état de projection | P0 | M | DMS-013, DMS-015 |
| [DMS-017](tickets/DMS-017.md) | Synchronisation fiable des fenêtres | P0 | M | DMS-016, DMS-005, DMS-011 |
| [DMS-018](tickets/DMS-018.md) | Diffusion directe d'images et scènes minimales | P0 | M | DMS-014, DMS-017 |

### M2 — Exploration

**Sortie :** Carte réelle, caméras indépendantes, brouillard persistant, undo/redo.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-019](tickets/DMS-019.md) | Renderer cartographique partagé | P0 | M | DMS-018, DMS-006 |
| [DMS-020](tickets/DMS-020.md) | Caméras indépendantes | P0 | M | DMS-019 |
| [DMS-021](tickets/DMS-021.md) | Brouillard au pinceau | P0 | L | DMS-019, DMS-020, DMS-006 |
| [DMS-022](tickets/DMS-022.md) | Formes et historique du brouillard | P0 | M | DMS-021 |

### M3 — Alpha P0 de secours

**Sortie :** Audio réel, initiative/PV manuels, notes, sauvegardes, test physique et build alpha. Pas une V0.1 complète.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-023](tickets/DMS-023.md) | Moteur audio unique | P0 | L | DMS-007, DMS-014, DMS-003 |
| [DMS-024](tickets/DMS-024.md) | Jukebox permanent | P0 | M | DMS-023 |
| [DMS-025](tickets/DMS-025.md) | Notes privées et journal simple | P0 | S | DMS-013, DMS-003 |
| [DMS-026](tickets/DMS-026.md) | Combat : initiative et tours manuels | P0 | M | DMS-013, DMS-011, DMS-003 |
| [DMS-027](tickets/DMS-027.md) | Combat : PV, soins et historique | P0 | M | DMS-026 |
| [DMS-028](tickets/DMS-028.md) | Sauvegarde et reprise robuste | P0 | L | DMS-022, DMS-024, DMS-025, DMS-027, DMS-010 |
| [DMS-029](tickets/DMS-029.md) | Paramètres et commandes d'urgence | P0 | M | DMS-017, DMS-024, DMS-028 |
| [DMS-030](tickets/DMS-030.md) | Jalon de secours : V0.1-alpha jouable | P0 | M | DMS-002, DMS-018, DMS-022, DMS-024, DMS-025, DMS-027, DMS-028, DMS-029 |

### M4 — Préparation et combat enrichis

**Sortie :** Scènes, grille, tokens, fiches, rencontres, conditions, concentration, affichage combat et audio enrichi.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-031](tickets/DMS-031.md) | Bibliothèque organisée et recherche | P1 | M | DMS-014, DMS-003 |
| [DMS-032](tickets/DMS-032.md) | Studio de préparation des scènes | P1 | L | DMS-018, DMS-031, DMS-013 |
| [DMS-033](tickets/DMS-033.md) | Grille, calibration et mesure | P1 | M | DMS-020 |
| [DMS-034](tickets/DMS-034.md) | Tokens et annotations privées | P1 | L | DMS-032, DMS-033, DMS-022 |
| [DMS-035](tickets/DMS-035.md) | Fiches PJ et bestiaire personnalisé | P1 | M | DMS-012, DMS-031, DMS-027 |
| [DMS-036](tickets/DMS-036.md) | Rencontres préparées et improvisées | P1 | L | DMS-032, DMS-034, DMS-035, DMS-026 |
| [DMS-037](tickets/DMS-037.md) | Conditions et concentration | P1 | M | DMS-035, DMS-027, DMS-034 |
| [DMS-038](tickets/DMS-038.md) | Affichage public du combat | P1 | M | DMS-036, DMS-037, DMS-017 |
| [DMS-039](tickets/DMS-039.md) | Playlists et presets d'ambiance | P1 | M | DMS-023, DMS-031, DMS-032 |
| [DMS-040](tickets/DMS-040.md) | Soundboard | P1 | M | DMS-023, DMS-031, DMS-024 |

### M5 — Narrative Reveal Engine

**Sortie :** Plusieurs images animées et transformables au-dessus de la carte, groupes, sons et historique.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-041](tickets/DMS-041.md) | Studio des révélations : préparation | P1 | M | DMS-031, DMS-032, DMS-008 |
| [DMS-042](tickets/DMS-042.md) | Moteur de révélation et animation | P1 | L | DMS-041, DMS-017, DMS-019, DMS-028 |
| [DMS-043](tickets/DMS-043.md) | Disposition et transformations des découvertes | P1 | M | DMS-042 |
| [DMS-044](tickets/DMS-044.md) | Groupes, titres et sons | P1 | M | DMS-042, DMS-040 |
| [DMS-045](tickets/DMS-045.md) | Cycle de vie et historique des révélations | P1 | M | DMS-043, DMS-044, DMS-032 |

### M6 — V0.1.0 Première aventure

**Sortie :** Recette P0/P1, 6 h, deux écrans Windows, installation hors ligne et validation humaine.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-046](tickets/DMS-046.md) | Fidélité graphique et accessibilité | P1 | M | DMS-003, DMS-032, DMS-034, DMS-038, DMS-039, DMS-040, DMS-045 |
| [DMS-047](tickets/DMS-047.md) | Recette complète, stabilité et performance | P1 | L | DMS-030, DMS-046, DMS-045 |
| [DMS-048](tickets/DMS-048.md) | Release Windows V0.1.0 | P1 | M | DMS-047, DMS-002 |

### OPTION — Options P2

**Sortie :** À sélectionner selon le temps et la version de règles ; ne bloquent pas DMS-048.

| Ticket | Intitulé | Priorité | Taille | Dépendances |
|---|---|---|---|---|
| [DMS-049](tickets/DMS-049.md) | Compendium SRD initial | P2 | M | DMS-035, DMS-010 |
| [DMS-050](tickets/DMS-050.md) | Confort et transitions complémentaires | P2 | M | DMS-046, DMS-045 |

## Workflow

TODO → IN PROGRESS → READY FOR REVIEW → DONE. BLOCKED si dépendance, test indispensable ou décision manquante. Les tickets spike produisent une décision ADR, même si le résultat est négatif ; ne pas intégrer une hypothèse non vérifiée comme un fait. Si Nathan accepte une dérogation, la documenter explicitement. Les gates DMS-030, DMS-047 et DMS-048 exigent une recette humaine sur Windows ; les résultats CI seuls ne suffisent pas.

## Roadmap au-delà de V0.1 (épics non détaillés)

- V0.2 — Tactique : déplacements par tour, diagonales, zones de sorts, bestiaire enrichi, actions/réactions, durée/conditions avancées et DD indicatifs de concentration par référentiel.
- V0.3 — Campagne : fiches complètes, inventaire et progression, PNJ, quêtes, relations, encyclopédie/panthéon, documents/énigmes et hypothèses, recherche globale, export/import campagne, historique enrichi.
- V0.4 — Immersion : vision dynamique, murs/portes/lumière, cartes animées, météo, effets et transitions spécialisées.
- V1.0 — Stabilisation, optimisation, documentation et distribution.

Ces épics restent dans la vision produit ; aucun ticket de V0.2+ n’est nécessaire pour déclarer la V0.1 complète. Les spécifications et migrations associées seront détaillées au moment utile.

# Dungeon Master Studio — Data Design Document V1.0

**Date :** 13 décembre 2026  
**Références :** PDD V1.1, FDD V1.0, TDD V1.0, maquettes Obsidian validées.  
**Statut :** proposition de conception à valider.  
**Cible physique :** V0.1, SQLite ≥ 3.38, accès Rust via SQLx.  
**Annexes normatives :** `0001_initial.sql` et `Dictionnaire_SQL.md` ; `validate_schema.py` est une recette de référence autonome.

## 1. Objectif et périmètre

Conserver les campagnes, la préparation et la progression réelle sans transformer le logiciel en moteur de règles. Une base locale commune, des fichiers multimédias gérés hors base, deux fenêtres et un seul backend autoritaire. Aucun compte, aucun service externe, aucun jet de dé numérique. Le schéma physique couvre le socle P0/P1 et les points d'extension de V0.1. Les modules V0.2–V0.4 sont décrits conceptuellement, sans créer prématurément leurs tables. Aucune donnée SRD officielle n'est fournie dans cette livraison.

## 2. Conventions de stockage

| Type métier | SQLite | Règle |
|---|---|---|
| Entité | TEXT | UUID v4 canonique, généré et validé par Rust |
| Booléen | INTEGER | 0 ou 1, CHECK |
| Horodatage | INTEGER | Millisecondes Unix UTC ; conversion Europe/Paris uniquement à l'affichage |
| Durée | INTEGER | Millisecondes ; NULL signifie absence de limite si prévu |
| Distance | REAL | Mètres pour vitesse ; coordonnées de carte en pixels natifs |
| Position de révélation | REAL | Centre normalisé dans [0,1] |
| Taille de révélation | REAL | Largeur relative à la plus petite dimension du viewport, strictement positive |
| Rotation | REAL | Degrés, finitude contrôlée en Rust |
| Volume | REAL | Gain linéaire [0,1] ; slider perceptuel possible côté UI |
| Énumération stable | TEXT | CHECK pour les états fermés ; libellé traduit dans l'interface |
| Ordre | INTEGER | Rang non négatif ; distinct de la valeur d'initiative |
| JSON | TEXT | JSON valide, objet ou tableau selon la colonne ; structures versionnées par contrat Rust |

Tables STRICT, PK explicites, relations FK. Les tests emploient des alias courts au lieu d'UUID pour leur lisibilité. Les UUID, les chaînes de chemin sûres, la finitude, les unités, les structures JSON et certaines cohérences inter-tables restent validés côté Rust. Ne pas ajouter des IDs métier dans les JSON pour contourner les FK. Les données dérivées (miniatures, masque raster, indicateurs, durée calculée) ne sont pas les sources de vérité. Les dates de mise à jour sont écrites par les services, pas par triggers implicites.

## 3. Vue d'ensemble relationnelle

```mermaid
erDiagram
    RULESETS ||--o{ RULE_ENTRIES : contient
    RULESETS o|--o{ CAMPAIGNS : reference
    ASSET_FILES ||--o{ ASSETS : stocke
    CAMPAIGNS ||--o{ SESSIONS : organise
    CAMPAIGNS ||--o{ CHARACTERS : possede
    CAMPAIGNS ||--o{ CREATURE_TEMPLATES : possede
    CAMPAIGNS ||--o{ MAPS : possede
    CAMPAIGNS ||--o{ SCENE_TEMPLATES : prepare
    SCENE_TEMPLATES o|--o{ SESSION_SCENES : instancie
    SESSIONS ||--o{ SESSION_SCENES : contient
    SESSIONS ||--o| SESSION_STATE : conserve
    MAPS o|--o{ MAP_INSTANCES : instancie
    SESSION_SCENES ||--o| MAP_INSTANCES : affiche
    MAP_INSTANCES ||--o{ FOG_OPERATIONS : masque
    MAP_INSTANCES ||--o{ TOKENS : positionne
    ENCOUNTER_TEMPLATES ||--o{ ENCOUNTER_MEMBERS : prepare
    ENCOUNTER_TEMPLATES o|--o{ COMBATS : instancie
    SESSIONS ||--o{ COMBATS : joue
    COMBATS ||--o{ COMBAT_PARTICIPANTS : contient
    CREATURE_TEMPLATES o|--o{ COMBAT_PARTICIPANTS : modele
    CHARACTERS o|--o{ COMBAT_PARTICIPANTS : modele
    COMBAT_PARTICIPANTS ||--o{ COMBAT_CONDITIONS : subit
    COMBAT_PARTICIPANTS ||--o| COMBAT_CONCENTRATIONS : maintient
    REVEAL_GROUPS ||--o{ REVEAL_GROUP_ITEMS : contient
    REVEAL_DEFINITIONS ||--o{ REVEAL_GROUP_ITEMS : reference
    REVEAL_DEFINITIONS o|--o{ REVEAL_INSTANCES : instancie
    SESSIONS ||--o{ REVEAL_INSTANCES : affiche
    REVEAL_INSTANCES ||--o| REVEAL_DISCOVERIES : memorise
    SESSIONS ||--o{ JOURNAL_NOTES : conserve
```

Diagramme volontairement simplifié. Les cardinalités physiques exactes et les FK figurent dans la migration. Les contraintes de campagne et session sont souvent des FK composites, même lorsque chaque ID est globalement unique.

## 4. Catalogue des tables V0.1

44 tables métier et techniques (hors tables internes SQLite/SQLx). Le dictionnaire annexe contient toutes les colonnes, leurs types, nullabilités, valeurs par défaut et contraintes.

| Domaine | Tables | Fonction |
|---|---|---|
| Règles | rulesets, rule_entries | Référentiels versionnés et entrées licites, données souples |
| Ressources | asset_files, asset_folders, assets, asset_tags, asset_categories | Contenu physique dédupliqué, organisation et références logiques |
| Campagnes | campaigns, sessions, session_state | Racines métier, cycle de vie, scène et combat sélectionnés |
| Fiches | characters, creature_templates | Personnages et modèles personnalisables |
| Cartes | maps, map_instances, fog_operations, tokens, map_annotations | Références, copies de session et mutations de carte |
| Scènes | scene_templates, scene_template_tokens, scene_template_fog, scene_template_reveals, session_scenes, session_scene_reveals | Préparation réutilisable et déroulé effectif |
| Rencontres | encounter_templates, encounter_members | Modèles de combats et membres préparés |
| Combat | combats, combat_participants, combat_conditions, combat_concentrations, combat_history | Instances, tours, PV, états et historique |
| Audio | audio_presets, audio_preset_tracks, playlists, playlist_items, soundboard_buttons, session_audio_tracks | Presets, playlists, sons rapides et intention de reprise |
| Révélations | reveal_definitions, reveal_groups, reveal_group_items, reveal_instances, reveal_discoveries | Préparation, composition écran, historique |
| Notes | journal_notes | Notes privées de session, contexte scène et combat |
| Configuration | app_settings, backup_records | Préférences et catalogue indicatif des sauvegardes |

## 5. Campagnes et sessions

Une campagne possède plusieurs sessions. Les ressources et référentiels sont globaux et partageables ; les fiches personnalisées, scènes, cartes et rencontres sont isolées par campagne. Les références à une session incluent campaign_id ; les références à une instance de session incluent campaign_id et session_id. Le service vérifie l'appartenance de tous les arguments d'une commande, indépendamment de la FK.

Cycle session : draft → ready → running → suspended/finished → archived. Reprise/rouverture explicite. Une seule session running est autorisée globalement (index partiel). Une session terminée peut être rouverte sur décision du MJ. Les transitions exactes et l'archivage sont validés par Rust. `session_state` possède au plus une ligne par session ; créée transactionnellement au démarrage ou à la première préparation nécessitant cet état. La scène Live et le combat actif sont des références, et non des copies JSON complètes.

La révision persistante de session identifie les mutations sauvegardées ; elle n'est pas la révision du flux IPC. Le flux de projection possède un streamId et une révision en mémoire, renouvelés au changement de contexte/reconnexion si nécessaire. Au redémarrage : reprise privée, fenêtre publique noire, audio arrêté, aucune animation rejouée. L'état de fenêtre, le gel et le snapshot effectivement publié sont des états de runtime, non des autorisations de diffusion persistantes.

## 6. Bibliothèque et fichiers

`asset_files` est indexée par SHA-256 du contenu. `assets` porte les métadonnées et références logiques. Deux noms ou usages peuvent donc référencer le même fichier physique. Les tags et catégories sont des relations N:N via tables de jointure. Les dossiers ont un parent facultatif ; Rust refuse toute boucle indirecte et empêche la sortie de la racine gérée. Les chemins relatifs sont générés côté backend, jamais fournis directement par une fenêtre.

Exemple de stockage : `assets/images/<sha256>.png` ou `assets/audio/<sha256>.ogg`. Les miniatures et checkpoints de brouillard sont reconstructibles et stockés en cache. Les ressources graphiques originales, les audio et les documents sont immuables physiquement après import ; un remplacement crée un nouveau contenu et ne modifie les références existantes que sur demande.

Import : écrire dans temporary, calculer et vérifier l'empreinte, valider dimensions/codec/taille, déplacer atomiquement sur le même volume, puis transaction SQL pour enregistrer fichier et référence logique. Un crash entre le déplacement et la transaction peut laisser un orphelin : un balayage prudent peut le récupérer ou le supprimer après délai. Pas d'asset enregistré pointant vers un fichier non validé. La suppression physique intervient seulement après disparition des références actives ET vérification de la politique des sauvegardes ; ne jamais déduire qu'un fichier est inutile de la seule présence/absence d'une ligne `assets`.

## 7. Scènes et cartes : modèle vs instance

`maps` décrit une carte et sa configuration de référence. `scene_templates` associe une carte ou image à un nom, des notes, un preset et une rencontre. Les tables `scene_template_tokens`, `scene_template_fog` et `scene_template_reveals` préparent les données réutilisables. Les paramètres initiaux de brouillard (activation, base) peuvent figurer dans `scene_templates.config_json`. Les scènes non cartographiques ne possèdent pas de carte ou de tokens ; invariant vérifié par Rust.

Instancier une scène : créer `session_scenes`, copier les paramètres et notes, créer exactement une `map_instances` si type map, copier la configuration graphique, les tokens, les opérations de brouillard et les associations de révélations. L'image référencée reste partagée. Les identifiants des copies sont nouveaux. Les références aux presets, rencontres et révélations préparées peuvent rester partagées intentionnellement ; leurs instances jouées sont figées au déclenchement.

Préparation et Live : sélectionner une scène non Live ne modifie pas la diffusion. Éditer une scène Live exige soit le mode Live explicite, soit une copie de travail (nouvelle instance de scène, avec remappage de ses enfants et rang distinct). Publier cette copie remplace le pointeur Live, sans supprimer l'ancienne scène. Les brouillons de copie peuvent être supprimés s'ils ne sont pas utilisés. Ce comportement prévient les fuites via une édition privée du même objet ; il constitue une décision fonctionnelle supplémentaire à confirmer. L'application doit indiquer clairement quel mode est actif.

Les caméras sont distinctes : `gm_camera_json` et `public_camera_json`. Les tokens et annotations utilisent Map Space (pixels natifs), sans dépendance au zoom. Les tokens publics sont sous le masque ; les tokens privés ne sont pas sérialisés publiquement. Une annotation secret ne peut pas être publique. Les liens token/encounter_member doivent appartenir à la rencontre pertinente de la scène, et token/participant au combat de la carte pertinente si associé : vérifications Rust.

## 8. Brouillard de guerre

`map_instances.fog_base` : hidden ou visible. `fog_enabled` contrôle l'affichage du masque ; désactivation ne détruit pas les opérations. `fog_operations` conserve une séquence contiguë 1..N par instance. `fog_cursor` est la dernière opération active, 0 pour aucune. `sequence <= fog_cursor` est rejouée. Le curseur doit être entre 0 et N, validé par le service. Un pinceau utilise un rayon strictement positif, une suite de points et un mode reveal/hide. Rectangle : deux points distincts ; polygone : au moins trois sommets valides ; all : tableau vide. Le service valide les bornes, la finitude, la géométrie, le nombre maximal de points et les tailles raisonnables ; le SQL ne valide pas toute la géométrie.

Transaction trait : supprimer les opérations de la branche redo au-delà du curseur, insérer la nouvelle opération à cursor+1, avancer le curseur, mettre à jour la révision persistante. Undo/redo modifient le curseur sans modifier l'image. Le rendu transitoire pendant le geste ne devient durable qu'à la validation. En cas d'annulation ou d'erreur, reconstruire le dernier état autorisé ; en cas d'erreur de masque public, masquer entièrement la carte.

Les checkpoints raster sont des caches identifiés par map_instance_id, révision/empreinte des opérations, dimensions et version du renderer ; ils sont invalidés si une branche change. Ils peuvent être reconstruits et ne figurent pas dans la base métier. Pour les grandes cartes, le choix du tuilage est réservé au SPIKE-003. Les opérations all modifient le masque via une entrée historique, plutôt qu'en effaçant l'historique.

## 9. Fiches, rencontres et combats

`rule_entries` contient des données de référence versionnées (par exemple une créature SRD ou une condition). `creature_templates` est une fiche de campagne, éventuellement issue d'une entrée de référence ; duplication/copie plutôt que modification du compendium. `characters` conserve la fiche propre au joueur. Les colonnes de combat essentielles sont relationnelles ; les statistiques secondaires et les données de fiche extensibles peuvent résider dans des JSON typés.

`encounter_templates` représente une rencontre préparée. `encounter_members` contient un exemplaire par ligne (trois gobelins = trois lignes), avec identité facultative, ordre et configuration initiale. À l'activation, créer `combats` puis `combat_participants` en copiant les caractéristiques pertinentes et un snapshot de fiche. Les participants ne dépendent pas des modifications ultérieures du modèle. Un participant improvisé peut n'avoir ni personnage ni créature de référence. Une seule rencontre preparing/running est autorisée par session ; des combats suspendus peuvent coexister. `session_state.active_combat_id` désigne celui actuellement sélectionné ; le service maintient sa cohérence avec les statuts.

`initiative` est nullable en préparation, entier éventuellement négatif. `sort_order` représente l'ordre effectif ; le tri par initiative n'est qu'une commande volontaire. La FK composite de `combats.active_participant_id` garantit l'appartenance au combat ; la vérification est différée à la transaction. Un combat running doit avoir un participant actif. Le passage au tour suivant utilise l'ordre, incrémente le round lorsqu'il repasse au premier ; tour précédent ne restaure pas automatiquement les PV/conditions. Les égalités sont arbitrées par le MJ. Les PV actuels peuvent être négatifs ou dépasser le maximum si le MJ le souhaite ; le maximum et les PV temporaires ne sont pas négatifs. Zéro PV n'entraîne aucun changement de statut imposé.

Réordonnancement : dans une transaction, déplacer tous les rangs vers une plage temporaire supérieure au maximum, puis attribuer les rangs finaux. SQLite vérifie UNIQUE immédiatement ; une permutation directe peut échouer. L'identifiant actif ne change pas. Si le participant actif est retiré, sélectionner un autre participant ou suspendre le combat avant de supprimer la ligne. Un token lié à un participant doit être dissocié avant suppression. Les références d'historique à un participant supprimé sont des identifiants historiques, volontairement non FK ; stocker un libellé de contexte dans payload_json.

Conditions : plusieurs par participant, durée facultative et visibilité individuelle. Concentration : au plus une ligne active par participant ; remplacement/interruption explicite. Les règles maison peuvent être décrites sans imposer leur résolution. Les rappels de DD ne génèrent jamais de jet. Le report de PV sur une fiche joueur est une action volontaire, transactionnelle. Le compendium de référence et les modèles de monstres ne sont pas mis à jour à la fin du combat.

## 10. Révélations narratives

`reveal_definitions` est la fiche préparée : image obligatoire, texte public facultatif, informations privées, style, paramètres animation, son. `reveal_groups` et `reveal_group_items` forment des ensembles ordonnés. Un groupe peut contenir plusieurs fois une définition ; chaque item est indépendant. Les scènes préparent des références de groupes ou de définitions (exclusivité par CHECK).

`reveal_instances` est la composition réelle de la session. À chaque révélation, créer une nouvelle instance avec les champs publics copiés, l'image et le style figés, sa position, sa taille, sa rotation, son z-index, son épinglage et sa visibilité. Le lien vers la définition est facultatif pour une image improvisée. La source scène reste la scène de découverte, même si l'élément est épinglé et visible dans une autre scène. Les notes privées de définition ne sont pas copiées dans l'état public. `reveal_discoveries` conserve une entrée par instance publiée avec nom et image, session, scène et horodatage. L'historique signifie que le MJ a validé une publication, pas une preuve que les joueurs ont physiquement regardé l'écran.

Repère : x/y normalisés sur largeur/hauteur du viewport, centre de l'image. Taille relative à min(viewport_width, viewport_height), largeur en pixels = size_relative × min(...). Hauteur = largeur / aspect original, ou aspect_override explicite. Le service garantit des transformations finies, une zone accessible et un rendu lisible lors du redimensionnement de la fenêtre. Un centre en dehors du repère est possible uniquement transitoirement pendant l'animation, pas dans la base. Le z-index est indépendant de la carte ; tri stable par (z_index, id), puis renumérotation si nécessaire.

Transaction de publication : vérifier le contexte Live et la disponibilité du player, créer l'instance et sa découverte, mettre à jour état/titre et révision, commit. Ensuite seulement transmettre l'état et émettre un événement d'animation et éventuellement audio identifié. Un échec après commit ne rejoue pas le son automatiquement ; la reprise du snapshot montre l'état stable. Le MJ peut choisir Rejouer. Les séquences d'apparitions de groupe sont des tâches runtime annulables, pas des événements durablement rejoués. Chaque item est validé au moment de sa publication. Le gel bloque les nouvelles publications et suspend les durées ; l'écran noir bloque la composition publique et annule/suspend les apparitions restantes selon TDD, qui requièrent un nouveau déclenchement volontaire.

Masquer temporairement toute la couche utilise `session_state.reveal_layer_hidden` (ne change pas l'état de chaque carte). Le retrait individuel passe visibility à removed, le masquage individuel à hidden. L'historique est conservé. Lors d'un changement de scène, les instances non épinglées passent à removed par défaut ; les autres restent disponibles. Les durées NULL sont illimitées ; les remaining_ms sont des valeurs sauvegardées, pas des échéances UTC : le temps passé application fermée n'est pas décompté. Le titre actif et sa durée indépendante sont stockés dans `session_state`. Les timers runtime utilisent une horloge monotone. Le service doit sauvegarder le temps restant aux frontières (pause, gel, clôture, sauvegarde périodique), et ne reprendre les timers qu'après activation volontaire de la diffusion. Une animation visuelle aléatoire n'a aucun effet sur le jeu.

## 11. Audio

`audio_presets` et ses tracks décrivent des ambiances. `playlists` et `playlist_items` conservent les pistes et leur ordre ; `soundboard_buttons` contient les commandes de sons ponctuels. Les gains sont linéaires ; le mix global et les gains de canaux résident dans `session_state.audio_mix_json` ou les préférences globales. `session_audio_tracks` représente les pistes longues que le MJ pourra reprendre, avec position approximative, boucle et gain ; ce n'est pas un lecteur vivant. Le moteur Web Audio de la fenêtre MJ reste l'autorité sur la lecture réelle. Aucun effet court déjà joué, AudioContext, buffer ou événement audio n'est stocké comme ordre à rejouer. Après redémarrage, la reprise audio est manuelle.

## 12. Notes et paramètres

`journal_notes` contient un titre et un corps privés, rattachés à une session ; scène et combat facultatifs, nécessairement dans la même session. Markdown simple, jamais rendu HTML non filtré. `app_settings` est un registre clé/valeur JSON ; les clés sont connues et typées par Rust, avec valeurs par défaut et migration de format. Les préférences concernent écran, UI, audio, raccourcis, outil de brouillard et animations. Les données temporaires de navigation ne sont pas des états de jeu. `backup_records` indexe les sauvegardes connues ; leur manifeste sur disque est la référence pour la récupération en cas de perte de base.

## 13. Contrats JSON V0.1

Chaque payload non trivial est validé par une structure Rust Serde et un numéro `v` interne. Les structures suivantes sont des exemples de contrat initial, à compléter au fil des tickets. `{}` représente les valeurs par défaut lorsque la colonne le permet ; à la première écriture normalisée, produire le format versionné. `points_json` est un tableau simple, versionné par la migration de sa table. Les unités sont fixes.

```json
{"v":1,"cellSizePx":64,"originX":0,"originY":0,"metersPerCell":1.5,"visible":true,"snap":true,"color":"#C5A46D","opacity":0.3}
```
Grille (`grid_json`) : taille positive, mètres par case positifs, opacité [0,1].

```json
{"v":1,"centerX":1200,"centerY":850,"zoom":1.0,"rotationDeg":0}
```
Caméra : centre en coordonnées map, zoom positif, rotation finie ; dimensions viewport éphémères.

```json
[[120.0,80.0],[124.0,87.0],[130.0,93.0]]
```
Points de brouillard : couples x/y en pixels natifs ; rayon colonne séparée.

```json
{"v":1,"mode":"raw","shadow":true,"showName":false,"showDescription":false,"frameColor":"#C5A46D"}
```
Style révélation : mode raw/card/document/custom ; couleur non révélatrice de rareté si le MJ ne l'a pas autorisée.

```json
{"v":1,"entry":"slide","exit":"fade","durationMs":800,"origin":"top","maxInitialRotationDeg":25,"soundGain":0.7}
```
Animation : types fermés connus, durée et gain contrôlés ; pas de script arbitraire. Le backend émet l'angle initial choisi dans l'événement transitoire.

```json
{"v":1,"x":0.5,"y":0.4,"sizeRelative":0.35,"rotationDeg":-6}
```
Transformation par défaut d'une définition ; les valeurs définitives d'instance sont relationnelles.

```json
{"v":1,"abilities":{"str":10,"dex":14,"con":12,"int":8,"wis":10,"cha":8},"traits":[],"actions":[{"name":"Attaque fictive","description":"À résoudre manuellement"}]}
```
Snapshot de fiche : contenu privé ; aucune génération de dés. Les colonnes relationnelles de PV, CA et vitesse prévalent pour l'état effectif.

```json
{"v":1,"showTurnOrder":true,"showActive":true,"showRound":true,"showExactEnemyHp":false}
```
Options combat public : liste explicite ; l'état projeté n'inclut jamais les champs interdits même si un JSON corrompu contient une option inconnue.

```json
{"v":1,"master":0.75,"music":0.35,"ambience":0.65,"environment":0.5,"effects":0.8,"muted":false}
```
Mix audio : pas d'identifiant de ressource ; les pistes persistées sont relationnelles. Les autres JSON (config de scène, overrides de groupe, annotations, notes de combat historiques) sont des objets typés à définir par feature, sans pointeur métier caché ni contenu exécutable. Les valeurs inconnues sont traitées selon la version, pas simplement acceptées dans la projection.

## 14. Projection publique et synchronisation

Aucune table publique n'est directement lue par React. Rust construit `PlayerProjectionState` avec des DTO dédiés à partir de la session et des instances autorisées. Les notes privées, ennemis non révélés, fiches, définitions de révélations non publiées, chemins locaux et paramètres administratifs sont exclus par construction. Une carte complète chargée dans la WebView publique reste visuellement protégée par le brouillard ; ce n'est pas une barrière cryptographique pour un utilisateur ayant accès au PC et à ses outils. Les assets non autorisés ne doivent pas être accessibles via une API générique de la fenêtre player.

La base garde l'état Live durable, pas une copie de chaque frame. Rust conserve PublishedState (gelé ou actualisé) en mémoire, et un état blackout prioritaire. L'IPC transmet snapshot + deltas révisionnés. Les événements ponctuels possèdent un eventId de runtime et ne sont jamais rejoués depuis SQLite. Le gel de diffusion est une barrière indépendante de la sauvegarde. Une session restaurée doit rester masquée tant que le MJ n'a pas explicitement autorisé la diffusion. Les erreurs de sauvegarde sont indiquées à l'utilisateur ; aucune mutation non enregistrée ne doit être annoncée comme durable.

## 15. Intégrité et suppressions

FK activées sur chaque connexion (avant transaction). Les FK composites empêchent les références cross-campaign et cross-session. Les index uniques partiels garantissent une session running et au plus un combat preparing/running par session. Les CHECK garantissent les enums, les formats JSON de premier niveau, certains intervalles et les exclusivités. Les FK composées nullable ne contrôlent pas une référence si sa partie facultative est NULL ; les références obligatoires sont NOT NULL.

Politique de suppression : RESTRICT pour les modèles ou ressources utilisés et les objets historiques ; CASCADE uniquement pour les enfants dont le cycle de vie appartient entièrement au parent (ex. items de playlist, opérations de masque, tokens d'une instance). Archiver par défaut. La purge explicite d'une campagne ou session est un service transactionnel : confirmer, sauvegarder, retirer les pointeurs actifs, supprimer les historiques et dépendances dans l'ordre inverse, puis les parents ; ne jamais effacer les fichiers partagés sans vérification. La purge complète et son UX restent à implémenter/tester. Définir les règles de copie et de remappage de tous les UUID avant duplication de campagne. La suppression d'un template utilisé ne doit pas modifier l'état d'une session existante ; privilégier archivage ou dissociation explicite selon l'entité.

Invariants exclusivement métier à tester en Rust : transitions de statuts, sélection du combat, création obligatoire d'une carte pour une scène map, cohérence du lien token/rencontre/carte, cursor de brouillard, géométrie, validation JSON détaillée, références du compendium appropriées, absence de cycles de dossiers, sécurité de projection, limites mémoire, atomicité fichier/base, positions adaptées au viewport, politique de sauvegardes et récupération. Les contraintes SQL ne remplacent pas ces tests.

## 16. Index et accès

Les index de la migration couvrent les clés étrangères enfants et accès courants ; les index redondants avec le préfixe d'une clé unique ont été évités lorsque possible. Les index d'accès principaux incluent sessions(campaign_id, updated_at_ms), session_scenes(session_id, sort_order), tokens(map_instance_id, z_index), reveal_instances(session_id, visibility, z_index), reveal_discoveries(session_id, created_at_ms), combat_history(combat_id, created_at_ms), journal_notes(session_id, updated_at_ms), recherches de nom de ressources/fiches. Les rangs de listes ont UNIQUE(parent, sort_order). Certains index pourront être ajustés après EXPLAIN QUERY PLAN et mesures. Recherche initiale par nom/tags ; pour la recherche plein texte française de V0.3, évaluer FTS5, index dérivé et tests d'accents. Pas de FTS5 obligatoire pour V0.1.

## 17. Transactions critiques et gestion des écritures

| Cas | Frontière transactionnelle |
|---|---|
| Création de session | Session et état initial cohérents |
| Activation de scène | Instanciation complète, relations et pointeur Live |
| Trait de brouillard | Branche redo, nouvelle opération, curseur, révision |
| Déplacement | Position finale + révision |
| Rencontre | Combat, participants, associations tokens, état actif |
| Ordre de combat | Rangs temporaires puis finaux, actif stable |
| Modification PV | Valeur, éventuelle trace d'historique, révision |
| Révélation | Instance, découverte, titre éventuel et révision |
| Changement de scène | Nouveau pointeur, retrait des révélations non épinglées, état cohérent |
| Reprise de session | Vérification du contexte, état privé, jamais d'activation publique automatique |

Un seul service d'écriture ordonne les mutations concurrentes. Pas de verrou long durant E/S fichiers ou diffusion. Les gestes continus ont un état temporaire et un commit final. Les notes sont sauvegardées avec debounce court proposé de 500 ms et flush à la fermeture. En cas d'échec, l'état non sauvegardé est clairement distingué et l'opération peut être retentée. Aucun journal d'événements global ni event sourcing : seuls les historiques nécessaires aux fonctionnalités sont conservés.

## 18. SQLite et migrations

Configuration à établir sur la connexion ou le pool : foreign_keys=ON, busy_timeout initial 5000 ms, WAL, synchronous=FULL initialement (benchmark), nombre limité de connexions et écritures ordonnées. WAL et les réglages de connexion sont configurés hors migration ; SQLx gère les transactions et sa table de migrations. La migration 0001 ne comporte pas de BEGIN/COMMIT explicite. Le minimum 3.38 découle du recours aux tables STRICT et aux fonctions JSON ; le binaire SQLite réellement livré devra être vérifié et verrouillé sur une version corrigée. Ne jamais modifier une migration déjà appliquée sur une base utilisateur : ajouter 0002, etc. Les migrations suivantes doivent être testées sur des données de version précédente, avec sauvegarde préalable pour les transformations risquées.

Sauvegardes : API SQLite Online Backup ou VACUUM INTO hors transaction. Ne pas copier le seul fichier de base en WAL. Suspendre les suppressions physiques pendant la constitution de la sauvegarde, capturer une base cohérente, lister les assets référencés par cet instantané, copier/vérifier les ressources nécessaires, écrire manifeste avec version du schéma, empreintes, date et inventaire. Finaliser par renommage atomique du répertoire temporaire lorsque possible. Conserver 20 périodiques à 15 min à titre de proposition du TDD ; contrôler le budget disque, séparer manuelles/pré-migration, ne jamais considérer une sauvegarde incomplète comme valable. Une sauvegarde de la base seule ne suffit pas à restaurer une campagne avec médias. Restaurer sur emplacement temporaire, vérifier intégrité, FK et manifeste, puis basculer après confirmation. Préserver l'ancienne base jusqu'au succès. La restauration n'envoie ni son ni révélation automatique.

## 19. Extensions V0.2 à V0.4 (modèle logique, non migré)

| Module | Entités futures envisagées | Relations et contraintes |
|---|---|---|
| Combat V0.2 | participant_movements, spell_zones, condition_triggers, combat_actions | Rattachées au combat/participant, mesures indicatives, aucun jet numérique |
| Personnages V0.3 | character_spells, character_features, character_resources, inventory_items, inventory_entries, progression_history | Fiche campagne ; références aux règles licites ; attribution manuelle du butin |
| PNJ | npcs, npc_relationships, npc_combat_profiles | Campagne, liens explicites aux PNJ/lieux, secrets distincts |
| Quêtes | quests, quest_objectives, quest_dependencies, quest_npcs, quest_rewards | Statuts manuels, dépendances validées sans cycles non souhaités, objectifs publics/privés |
| Encyclopédie | lore_categories, lore_entries, lore_links, lore_assets | Liens N:N et catégories custom ; panthéon comme catégorie, pas de table par dieu |
| Documents | documents, document_assets, document_discoveries, document_hypotheses | Image publique, solution privée, historique indépendant de l'affichage |
| Journal étendu | journal_tags, journal_links | Liens aux entités, typés ; éviter FK polymorphes non contrôlées |
| Révélations avancées | reveal_object_links, reveal_quest_links, reveal_document_links | Tables de jointure spécifiques vers les nouvelles entités ; aucun inventaire automatique |
| Export/import | export_manifests, import_jobs (si nécessaire) | Format d'archive versionné ; remapper IDs et FK, dédupliquer assets par hash, aucune écrasement silencieux |
| Vision V0.4 | map_walls, map_doors, map_lights, token_vision, explored_regions | Rattachés aux instances de carte, géométrie map space ; conserver le brouillard manuel |
| Immersion V0.4 | scene_effects, animated_asset_metadata, transition_presets | Configurations versionnées, séparées des effets runtime |

Les entités futures devront faire l'objet de migrations et de contraintes détaillées lorsqu'elles entrent dans le backlog. Le modèle V0.1 permet déjà d'afficher des glyphes, objets et portraits sans fiche d'encyclopédie, PNJ ou document spécialisée.

## 20. Données de démonstration

Un seed de développement séparé des migrations de production devra fournir une campagne fictive « Le sanctuaire oublié », quatre personnages correspondant aux classes/espèces du groupe, quatre scènes (taverne, forêt, ruines, sanctuaire), deux instances de même carte, une rencontre de gobelins, un groupe de révélations (épée, potion, lettre) et des pistes audio de test libres ou synthétiques. Ne pas importer automatiquement ces données dans une campagne réelle. Le script de validation fourni crée des données fictives minimales en mémoire ; il n'est pas le seed complet d'interface. Aucune statistique fictive ne doit être présentée comme une règle officielle.

## 21. Recette et traçabilité

| Domaine FDD | Contrôles SQL fournis | Contrôles restant en Rust/Tauri |
|---|---|---|
| CAM/SES | Isolation, une session running | Transitions, duplication/purge, reprise |
| AST | Déduplication, suppression référencée | Fichiers réels, codec, nettoyage, sauvegarde |
| MAP/FOG | Instances séparées, séquence, rayon | Rendu, undo/redo, reconstruction, zoom, performance |
| CMB/ENC/BST | Rang unique, actif cohérent, PV indépendants, ordre libre | Tours, rappels, report volontaire de PV, historique |
| REV | Plusieurs instances, retrait non destructif, coordonnées, historique | Animations, timers, épinglage, synchronisation, confidentialité |
| AUD | Structures et références de pistes | Mixage et lecture WebView2 |
| PRJ/WIN | Isolation des références en base | DTO publics, permissions, blackout, double écran |
| SAV | Intégrité, FK, sauvegarde SQLite en mémoire | Migrations SQLx, vraie sauvegarde médias, crash recovery |

Exécution : `python validate_schema.py` (Python avec SQLite >= 3.38). Rapport `validation.txt`. Tests positifs et négatifs avec savepoints ; les violations FK différées sont vérifiées explicitement. Les tests ne couvrent pas toutes les règles métier ni toutes les migrations futures. Ils ne constituent pas une validation Windows/Tauri.

## 22. Décisions ouvertes et prochaines étapes

- Référentiel D&D 2014/2024 à intégrer en premier et modalités d'attribution ; pas bloquant pour les fiches personnalisées.
- Format exact et version de chaque JSON avancé lors des tickets concernés.
- Placement automatique, seuils de tailles et de points du brouillard, stratégie raster/tuiles à confirmer par les spikes.
- Fréquence d'écriture des timers et stratégie de conservation des backups à mesurer sur le PC cible.
- Règles précises de duplication d'une scène actuellement Live et UX d'archivage/purge ; proposition dans ce DDD.
- Les choix de migration et le schéma physique des versions futures seront détaillés au moment de leur implémentation.

Le prochain livrable est le backlog DMS : fondations, spikes, migration SQLx, repositories, cas d'utilisation, UI Obsidian, puis recette. Chaque ticket doit référencer FDD/TDD/DDD, contenir ses critères d'acceptation et préciser les contraintes de confidentialité et de persistance applicables.

## 23. Sources techniques

- SQLite STRICT tables : https://www.sqlite.org/stricttables.html
- SQLite foreign keys : https://www.sqlite.org/foreignkeys.html
- SQLite partial indexes : https://www.sqlite.org/partialindex.html
- SQLite WAL : https://www.sqlite.org/wal.html
- SQLite backup : https://sqlite.org/backup.html
- SQLite VACUUM : https://www.sqlite.org/lang_vacuum.html

---
Fin du Data Design Document V1.0 — Obsidian / Dungeon Master Studio.

## Extension DMS-051

La migration de production 0004 ajoute D&D 2024, version 5.2.1, à rulesets. Le service Rust l’assigne aux nouvelles campagnes. Les associations existantes sont conservées. Les profils facultatifs sont enregistrés sous dnd2024V1 dans characters.sheet_json et creature_templates.statblock_json. Les colonnes de santé, défense et vitesse de marche existantes restent propriétaires de ces valeurs. Les écritures de profil ciblent la clé JSON et préservent les autres champs. Le profil de référence et ses valeurs dérivées sont copiés dans le snapshot privé lors d’un ajout au combat. Voir la [conception M7](../reference/CHARACTER_BESTIARY_2024.md).

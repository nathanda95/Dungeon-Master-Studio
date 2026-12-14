# Character & Bestiary Update — D&D 2024

Ce document complète le PDD, le FDD et le TDD tels que synthétisés dans la [baseline](BASELINE.md). Les documents d’origine et la référence V0.1 restent consultables. Le [jalon M7](../backlog/BACKLOG.md) et ses dix tickets contiennent les exigences détaillées.

## Produit et audit initial

Le poste MJ local propose déjà campagnes, sessions, médias, cartes avec brouillard, deux fenêtres, régie, son, combat manuel, notes et révélations. Fiches PJ et créatures disposent d’une identité simple, d’un portrait, de valeurs de combat, de traits et d’actions textuels. Le combat capture une copie privée de la fiche. Les PV live sont propres au participant et le report des PV d’un PJ est volontaire. Les rencontres instancient séparément leurs membres. Les sauvegardes précèdent une migration d’une base existante. Les tables de référentiels et d’entrées existent. Le catalogue et le pipeline français SRD restent à réaliser.

La branche locale contient du travail au-delà de DMS-015. Les recettes fonctionnelles et qualifications Windows précédentes gardent leurs propres résultats et validations. Aucun statut DMS-001 à DMS-050 ne change par effet du jalon M7. Les principaux risques sont la conversion implicite des campagnes, la duplication de l’état de santé, la perte de données optionnelles, les fuites via les DTO publics et les mises à jour du catalogue qui écraseraient des variantes.

## Règles et contenu

Les nouvelles campagnes utilisent D&D 2024. Les campagnes existantes gardent leur association, y compris un référentiel non renseigné. Les fiches complètes, l’assistant de jets physiques, les capacités et ressources, le grimoire, l’inventaire, les repos, le bestiaire et le compendium sont livrés par tickets distincts. La consultation est privée et hors ligne. Une action affectant la partie reste à la main du MJ.

La fiche officielle et les règles de jeu documentent les champs et comportements. Le SRD français 5.2.1 constitue la source du contenu redistribuable. DMS-060 conservera la langue, la version, la référence précise et l’attribution de chaque entrée et indiquera les modifications de normalisation. Les contenus commerciaux absents du SRD restent saisissables manuellement. [Fiche officielle](https://media.dndbeyond.com/compendium-images/free-rules/downloads/2024-character-sheet.pdf) · [Création](https://www.dndbeyond.com/sources/dnd/br-2024/creating-a-character) · [Règles](https://www.dndbeyond.com/sources/dnd/br-2024/playing-the-game) · [Glossaire](https://www.dndbeyond.com/sources/dnd/br-2024/rules-glossary/) · [SRD français et attribution](https://media.dndbeyond.com/compendium-images/srd/5.2/FR_SRD_CC_v5.2.1.pdf) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

## Décisions techniques DMS-051

La migration 0004 ajoute un référentiel versionné dans la table existante. La commande de création assigne son UUID. Le modèle commun utilise les documents SQLite existants et la clé versionnée dnd2024V1. Une ancienne fiche peut rester sans profil. Une valeur absente reste absente. La lecture calcule les modificateurs par division euclidienne de score moins dix par deux, et la maîtrise d’un PJ par paliers de quatre niveaux. Les créatures utilisent pour cette fondation un bonus explicite ou une valeur absente. La table FP et les règles de multiclassage sont prévues dans les tickets des fiches complètes.

Les PV, CA, vitesse de marche et niveau utilisent les colonnes existantes. Les autres déplacements et modes de calcul peuvent enrichir le profil. Conditions et concentration actives restent dans les tables de combat. Les résistances, vulnérabilités, immunités et configurations de ressources sont des données de référence. Les consommations live et la synchronisation PJ seront définies dans les tickets métier, puis consolidées par DMS-058. Le snapshot privé fige la fiche à son ajout. La projection utilise toujours son DTO dédié.

Les deux commandes de profil contrôlent le label MJ et le périmètre campagne/fiche. Les anciennes commandes de fiche et leur interface restent compatibles. Obsidian conserve ses tokens et typographies. DMS-052 et DMS-059 définiront les vues détaillées, en réutilisant les composants communs.

## Recette DMS-051

Dans une copie de travail Windows, installer les dépendances verrouillées puis lancer les vérifications.

```powershell
pnpm.cmd install --frozen-lockfile
python scripts/validate_backlog.py
cargo test --locked --manifest-path src-tauri/Cargo.toml
pnpm.cmd tauri dev
```

Ouvrir une copie de données existantes et vérifier les campagnes, les fiches et les rencontres. Une ancienne campagne auparavant sans référentiel affiche « Référentiel non renseigné ». Créer une campagne et vérifier « D&D 2024 · 5.2.1 ». Modifier son nom, relancer et vérifier que cette association persiste. Créer une fiche simple et ajouter une créature au combat, puis vérifier que les écrans de consultation habituels restent privés et que la projection continue. Les champs avancés sont vérifiables par les tests Rust de persistance du profil. Leur édition graphique commence avec DMS-052.

## Recette du lot DMS-052 à DMS-060

La [recette fonctionnelle globale](../cahier-recette-fonctionnelle-v0.1.md) rassemble les cas M701 à M716. Les profils étendus continuent à utiliser les documents existants. La copie de combat reste privée. Une modification explicite des PV d’un PJ D&D 2024 est reportée à sa fiche dans la transaction du combat. Les usages de créature restent propres à l’instantané du combattant. L’attribution d’une découverte est une commande privée confirmée.

Le compendium est intégré au binaire à partir de la sortie de scripts/import-srd-fr.py. Reproduire l’extraction avec Python et PyMuPDF 1.26.7 depuis le PDF officiel, dont le SHA-256 est épinglé par le script. Le JSON contient la page, la version, la langue, l’identifiant stable, la licence et l’attribution. L’application initialise rule_entries localement. Les variantes conservent leur entrée source. Le texte extrait garde les valeurs et le découpage en lignes du PDF. La relecture des éléments complexes reste nécessaire avant de déclarer les champs entièrement normalisés.

La plupart des formulaires avancés fonctionnent avec saisie manuelle. Le moteur de jets utilise des ajustements saisis, des seuils et des probabilités conditionnelles. Les calculs de règles particuliers restent soumis à l’arbitrage du MJ. Les parcours encore partiels incluent le suivi automatisé de l’éligibilité des repos selon le temps fictif et les effets temporaires, la synchronisation complète des emplacements/concentration/inventaire pendant le combat, le calcul automatique détaillé de CA et la normalisation exhaustive des profils du SRD. La validation Windows reste à effectuer.

| Ticket | Parcours livré | Points de recette ouverts |
| --- | --- | --- |
| DMS-052 | Profil PJ, classes, caractéristiques, compétences, sauvegardes et synthèse | Comparaison champ par champ avec la fiche papier |
| DMS-053 | Seuil, détail des bonus, probabilités simples, résultats physiques et groupes | Effets à distribution particulière traités conditionnellement |
| DMS-054 | Attaques, capacités, catégories et usages par combattant | Règles d’effet particulières arbitrées manuellement |
| DMS-055 | Profils d’incantation, copie du catalogue, emplacements et pacte distincts | Synchronisation complète entre grimoire et concentration de combat |
| DMS-056 | Inventaire, équipement, harmonisation, monnaie, poids et attribution confirmée | Calcul détaillé de CA et exceptions d’objets |
| DMS-057 | Prévisualisation, validation transactionnelle, dés physiques, soins, pacte et récupérations | Effets temporaires et conditions d’éligibilité complexes |
| DMS-059 | Fiche de créature, défenses, profils SRD copiables et usages indépendants | Comparaison de l’intégralité des champs des profils complexes |
| DMS-060 | 1 295 entrées françaises, dont 330 créatures et 339 sorts | Normalisation complète, validation de la segmentation et filtres structurés avancés |
| DMS-058 | Accès au profil et aux jets en combat, écriture des PV PJ, attribution explicite | Synchronisation restante et recette physique Windows |

Le code ajoute les modules dnd_checks.rs et compendium.rs, le jeu de données embarqué et son script d’extraction. dnd2024.rs, sheets.rs, combat.rs et la liste des permissions MJ sont complétés. Le frontend ajoute DndSheet, DndRoll et Compendium et les raccorde à Fiches et Combats. Les modifications restent soumises à la revue du MJ.

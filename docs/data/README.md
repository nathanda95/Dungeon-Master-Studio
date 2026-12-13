# DMS — Dossier Data Design V1.0

1. `DMS_DDD_V1.0.md` : conception logique et physique, décisions, invariants, transactions, extensions.
2. `Dictionnaire_SQL.md` : toutes les déclarations de colonnes et contraintes, table par table.
3. `0001_initial.sql` : proposition de première migration SQLite V0.1, à intégrer dans SQLx après validation.
4. `validate_schema.py` : tests SQLite en mémoire, sans dépendance externe.
5. `validation.txt` : rapport de recette exécutée dans le conteneur.

Exécution : `python validate_schema.py` (SQLite ≥ 3.38). Le dossier ne contient ni application compilée, ni données personnelles, ni contenu SRD officiel. Les tests métier, les performances et les tests Windows restent à réaliser.

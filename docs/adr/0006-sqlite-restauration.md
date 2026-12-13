# ADR 0006 — SQLx, WAL et copie de sauvegarde

**DMS-009 · Décision proposée après essai local**

Retenir SQLx 0.8.6 et SQLite 3.46.0 embarqué par le build local, avec clés étrangères activées pour chaque connexion, WAL, attente de cinq secondes lorsque la base est occupée, et synchronisation FULL. La migration 0001 livrée reprend à l’octet près le SQL du DDD.

`python3 validate_schema.py` dans `docs/data` passe 29/29 sur SQLite 3.45.1. Les tests Rust ouvrent une base temporaire, vérifient 44 tables, les FK sur deux connexions, la réouverture et l’erreur d’un chemin invalide. Le parent valide une écriture et un processus enfant quitte avec une seconde transaction non commise, sans dérouler les destructeurs. Le test retrouve la seule écriture validée et restaure un fichier créé avec `VACUUM INTO`, puis contrôle l’intégrité et les références.

La copie ainsi testée couvre la base SQLite. La sauvegarde des médias et le basculement de restauration applicatif restent dans le périmètre des tickets dédiés.

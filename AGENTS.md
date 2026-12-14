# AGENTS.md — Dungeon Master Studio

Dépôt officiel : https://github.com/nathanda95/Dungeon-Master-Studio

## Avant toute modification
1. Lire ce fichier, `docs/reference/BASELINE.md`, `docs/design/OBSIDIAN.md`, `docs/data/DMS_DDD_V1.0.md` et le ticket demandé sous `docs/backlog/tickets/`.
2. Consulter `docs/backlog/BACKLOG.md`, l’état réel du dépôt (`git status`, historique, code) et les dépendances du ticket. Les tickets initialement TODO ne prouvent aucun avancement.
3. Vérifier les maquettes Hi-Fi concernées dans `docs/mockups/` et les migrations existantes. Ne pas importer le code de prototype comme code de production.
4. Ne réaliser que le ticket demandé ; dépendance absente ou décision contradictoire = signaler le blocage, ne pas inventer une validation.

## Invariants non négociables
- Français, Windows desktop, local/offline, deux fenêtres, aucun compte ni réseau obligatoire. Pas de dés virtuels ou de jets/résolution D&D automatiques. Initiative manuelle et ordre libre.
- Backend Rust autoritaire ; commandes validées, capabilities et labels de fenêtre, état player explicitement public. Ne jamais envoyer notes, ennemis privés, découvertes non révélées, traductions ou fiches secrètes à player. Aucun accès SQL direct frontend.
- Preview ne modifie pas Live. Noir prioritaire sur toute composition, y compris animation. Gel ne déclenche pas d’effets en attente à la reprise. Redémarrage : reprise privée, aucun son/animation/diffusion automatique. Audio unique côté GM.
- Modèles et instances indépendants. Fog par instance, opérations persistantes. Révélations en screen space, au-dessus carte/fog, indépendantes de la caméra ; plusieurs images, aucune conséquence métier automatique.
- Fichiers locaux gérés, chemins sûrs, FK, transactions, migrations versionnées, sauvegardes cohérentes SQLite/WAL. Ne jamais modifier une migration déjà appliquée : ajouter une migration et des tests. Avant intégration, la copie `docs/data/0001_initial.sql` est une référence, non une migration déjà déployée.
- Obsidian fidèle aux maquettes, composants réutilisables, pas de contrôles factices. Une fonctionnalité future est masquée/désactivée et identifiée. Pas de CDN ni ressources non autorisées.

## Qualité et livraison
- Respecter les lockfiles, formatage, lint, typecheck, tests frontend, build, cargo fmt/clippy/test/check et tests d’intégration concernés ; utiliser les scripts réellement disponibles. DMS-001/002 introduisent ces scripts.
- Ajouter des tests ciblés, y compris erreurs et invariants. Ne jamais désactiver des tests pour rendre la CI verte.
- Distinguer test navigateur, test natif Windows, test physique double écran et inspection manuelle. Si une commande ou un matériel manque, indiquer BLOCKED/NOT RUN avec raison ; ne pas prétendre avoir testé. Mesures avec environnement et protocole.
- Ne pas commiter de données privées ou de secrets. Ne pas pousser, créer de release, modifier GitHub, ni faire de commit automatiquement sans demande explicite ; ne pas effacer de modifications utilisateur.
- Compte rendu final : ticket, fichiers, changements, commandes et résultats réels, limites, étapes de recette humaine, état READY FOR REVIEW / BLOCKED. L’utilisateur valide avant DONE. Aucun autre ticket ne doit être commencé automatiquement.

## Jalon M7
- Lire la [conception Character & Bestiary](docs/reference/CHARACTER_BESTIARY_2024.md). Préserver le référentiel des anciennes campagnes et garder les profils complets dans l’espace MJ.
- Les calculs peuvent détailler le seuil et interpréter un résultat physique saisi. Le MJ contrôle les jets, l’application des effets et les changements narratifs.

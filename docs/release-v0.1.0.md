# Dungeon Master Studio V0.1.0

Préparation de la livraison Windows x64. La diffusion du binaire, le tag et la publication restent en attente de la validation Windows de DMS-047 et DMS-048.

## Notes de version

Dungeon Master Studio est une application locale en français pour animer une partie sur deux fenêtres. Le MJ prépare ses scènes, pilote une carte avec brouillard, diffuse des révélations indépendantes et règle le son depuis son espace privé. La fenêtre joueurs s’ouvre en noir. Un arrêt ou un redémarrage ne relance ni son, ni animation, ni diffusion.

Cette version inclut campagnes et sessions, médias locaux, préparation des scènes, notes, combat manuel, grilles et jetons, fiches et rencontres, playlists, soundboard et historique des découvertes. Les données restent sur le poste. Le compendium SRD exige un choix de référentiel et une attribution approuvée.

## Fabrication locale

Sur Windows x64 avec la chaîne MSVC, le SDK Windows, Node et pnpm installés, ouvre PowerShell dans une copie Windows des sources. La fabrication requiert les dépendances verrouillées et peut télécharger le redistribuable WebView2 à incorporer. L’essai hors ligne se fait après la fabrication dans une VM ou sur un poste séparé.

```powershell
.\scripts\release-windows.ps1 -Destination .\distribution-dms-v0.1.0
```

Le script produit un fichier NSIS français avec WebView2 hors ligne, un inventaire de dépendances, les notices locales et le SHA-256 de l’installateur. Le script ne signe ni ne publie le binaire. Contrôle le hash avec `Get-FileHash -Algorithm SHA256`. Avant distribution, vérifie les obligations de redistribution des dépendances inventoriées et la licence de l’application. Les notices Inter, Cinzel, JetBrains Mono et Lucide sont dans `public/licenses/`.

## Recette installation et mise à jour

1. Sur une VM Windows x64 sans WebView2 préinstallé, sauvegarde un instantané système, coupe le réseau, puis installe le paquet. Démarre l’application et ouvre l’écran joueurs.
2. Sur un profil qui utilise la version précédente, crée une campagne et une session avec une carte, du brouillard, un combat et une révélation. Crée une sauvegarde dans Paramètres et copie le dossier de sauvegarde sur un autre support.
3. Ferme l’ancienne application et lance l’installateur de mise à jour dans le même compte Windows, avec le même identifiant d’application. Vérifie campagne, fichiers et historique. La reprise reste privée.
4. Redémarre, lance le test rapide hors ligne et compare le SHA-256 avec le manifeste. Vérifie la désinstallation sur le profil de test. Vérifie séparément le comportement des données avant et après désinstallation.
5. Ouvre la copie restaurée dans un dossier isolé et contrôle base et médias avant tout remplacement manuel. Garde la sauvegarde originale et copie-la avant d’y appliquer une migration.

Notes de recette à renseigner avec le numéro de build, la version Windows, l’état de WebView2, le SHA-256, le résultat de la mise à jour et l’accord du responsable produit.

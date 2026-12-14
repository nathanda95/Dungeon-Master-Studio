# Cahier de recette fonctionnelle — Dungeon Master Studio V0.1

**Testeur** · …  **Date** · …  **Version ou commit** · …  
**Environnement** · WSLg / Windows natif / les deux  **Écrans et mise à l’échelle** · …

Note un résultat par ligne. Utilise **OK** si tous les résultats attendus sont observés, **KO** si l’application se comporte autrement, **BLOQUÉ** si un prérequis gêne le test, ou **NON FAIT** si tu n’as pas encore essayé. Si tu refais un cas sur Windows, conserve le résultat WSLg et ajoute le résultat Windows. Les lignes sont vierges pour ta recette.

Commence par **F01 à F05**, puisque l’ouverture des fenêtres t’a déjà bloqué. Si la fenêtre joueurs reste absente, tu peux continuer les cas privés tels que la bibliothèque, le combat et les sauvegardes. Une divulgation de données MJ, une perte de données ou un noir d’urgence qui échoue mérite un retour immédiat avec l’identifiant du cas.

## Préparer le jeu d’essai sous WSL

Depuis le dépôt contenant les derniers changements. La commande Python crée un dossier neuf avec une carte 8K, dix images PNG transparentes et un WAV. Si tu as déjà le dossier d’une ancienne recette, choisis un autre nom.

```bash
cd ~/Dungeon-Master-Studio
pnpm install --frozen-lockfile
python3 scripts/recette-v01.py ~/dms-recette-globale
pnpm tauri dev
```

Utilise une **campagne de test « Le Gué »** et une seconde **« La Tour »**. Prépare deux scènes visuellement distinctes, **A (carte)** et **B (illustration)**. Pour les deux instances de carte, réutilise le même fichier 8K. Prévois si possible un second fichier audio court pour distinguer les pistes de la playlist et du preset. Pour le crash et les suppressions, reste sur ces données de test.

## 1. Fenêtres, campagnes et médias

| Cas | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- |
| F01 | Démarre DMS après le redémarrage du PC. | Le tableau de bord MJ s’ouvre et répond. | |
| F02 | Dans la barre haute, ouvre **Écran joueurs**, sélectionne un écran puis **Ouvrir en noir**. | Une seconde fenêtre s’ouvre sur la cible choisie. Elle est entièrement noire, sans commandes MJ. | |
| F03 | Passe les joueurs en plein écran puis en mode fenêtré. Ferme-les avec la croix, puis rouvre-les. | L’affichage change de mode. Le MJ reste ouvert et utilisable. Avant toute diffusion, la réouverture est noire. | |
| F04 | Crée deux campagnes et une session dans chacune. Passe la première à **Prête**, puis **En cours**. Essaie de démarrer la seconde. | Une seule session peut être en cours. Les scènes et les données de chaque campagne restent isolées. | |
| F05 | Avec les joueurs ouverts, tente de changer de campagne, annule, puis recommence et confirme. | Une confirmation est demandée. Annuler préserve le contexte. Confirmer ramène les joueurs au noir. | |
| F06 | Sur une campagne et une session de test, vérifie édition, suspension, reprise et fin. Essaie de rouvrir une session terminée. Archive puis restaure une campagne vide. | Les changements persistent. Rouvrir une session terminée demande confirmation et la reprise reste privée. | |
| F07 | Importe la carte, les PNG et le WAV via le dialogue. Glisse-dépose un doublon et un fichier de format invalide. Déplace ensuite les fichiers source de test. | Le résultat est indiqué par fichier. Les médias valides restent utilisables depuis la bibliothèque grâce aux copies locales. Les aperçus restent privés. | |
| F08 | Crée un dossier et son sous-dossier. Tente de déplacer le parent sous l’enfant. Ajoute l’étiquette **Gué**, marque un favori et cherche **gue** avec les filtres. | Le cycle est refusé. Recherche, filtres, favoris et miniatures fonctionnent et persistent. | |
| F09 | Tente de supprimer une image liée à une scène, puis supprime une ressource de test sans lien. | La ressource utilisée est protégée. La ressource libre disparaît après confirmation. | |

## 2. Régie, carte, brouillard et notes

| Cas | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- |
| F10 | Prépare A, diffuse-la, puis prépare B. | Le MJ voit B en préparation. Les joueurs gardent A jusqu’à la diffusion volontaire de B. | |
| F11 | Gèle A, tente de diffuser B, puis active **Écran noir** ou **Alt+B** pendant la saisie dans une note. Retire le noir et dégèle. | Le gel bloque la publication. Le noir couvre toute la sortie. Retirer le noir revient à l’image gelée jusqu’au dégel. B exige une action de diffusion. | |
| F12 | Diffuse B. Ferme et rouvre les joueurs pendant la même session, puis quitte entièrement DMS et relance-le. | Dans la même session, la réouverture ordinaire retrouve la diffusion si elle est encore autorisée. Après redémarrage complet, la reprise reste privée et les joueurs démarrent en noir. | |
| F13 | Sur A, déplace, zoome et tourne la caméra MJ. Utilise **Envoyer la caméra**, puis essaie le suivi. Redimensionne les joueurs. | La caméra des joueurs reste indépendante tant qu’elle n’est pas envoyée ni suivie. Le redimensionnement préserve les proportions. | |
| F14 | Révèle au pinceau, au rectangle puis au polygone. Masque une zone. Annule avant de valider un geste avec **Échap**, puis teste annulation et rétablissement du brouillard. Après une annulation, trace une nouvelle zone. | Les zones protégées restent opaques. Le geste annulé ne change rien. Le nouveau trait écarte la branche de rétablissement. | |
| F15 | Crée deux scènes à partir de la même carte. Capture A comme modèle, duplique le modèle, instancie la copie et modifie son brouillard. Réordonne les scènes. | Chaque instance garde son brouillard et sa caméra. La copie démarre avec la configuration du modèle. La préparation et l’ordre ne publient aucune scène. | |
| F16 | Calibre la grille, mesure entre deux points, puis recommence après rotation et zoom. Change les visibilités MJ et joueurs. | La distance entre les mêmes points reste identique. Les affichages suivent leurs réglages. Une carte sans calibration reste utilisable. | |
| F17 | Sur la carte, pose un jeton public et un ennemi privé. Déplace et redimensionne les jetons, essaie l’alignement et ajoute une annotation privée. Révèle puis remasque le jeton public. | Le jeton public suit le brouillard. L’ennemi et l’annotation restent privés. Retirer un jeton laisse la fiche liée en place. | |
| F18 | Écris une note de session et une note de scène. Ferme le MJ juste après la dernière saisie, puis relance et reviens au journal. | Les deux notes se retrouvent dans leur contexte. Le dernier texte est conservé. Aucune note n’apparaît côté joueurs. | |

## 3. Combat et fiches

| Cas | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- |
| F19 | Ajoute trois participants avec des initiatives **12, 12, −4**. Trie, puis réordonne au glisser-déposer et avec les boutons. | Les initiatives sont saisies à la main. Le tri est volontaire. L’ordre peut être modifié et le tour actif reste sur le même participant. | |
| F20 | Démarre, passe au round suivant, reviens d’un tour, retire le participant actif, puis suspends et reprends le combat. | Le changement de round est cohérent. Revenir d’un tour ne restaure aucune action. Le retrait choisit un successeur déterministe. | |
| F21 | Saisis des PV supérieurs au maximum, négatifs, temporaires et à zéro. Applique une variation puis annule-la pour un seul participant. | Zéro PV est indiqué sans supprimer le participant. Seuls ses PV reviennent à leur valeur précédente. L’historique est privé. | |
| F22 | Crée un PJ et une créature, duplique une fiche en variante et ajoute une fiche au combat. Modifie la fiche puis les PV en combat. Essaie le report des PV vers le PJ. | Variante, fiche et participant évoluent indépendamment. Le report de PV sur le PJ exige confirmation. | |
| F23 | Active une rencontre avec trois exemplaires d’une créature et place-les sur la carte. Tente de l’activer une deuxième fois avant la fin. Termine et réactive. | Trois participants distincts, sans initiative générée ni jet automatique. Les jetons ennemis sont privés au départ. Le combat actif est protégé. La réactivation crée un nouveau combat. | |
| F24 | Ajoute une condition privée, une condition publique et une concentration. Baisse les PV, puis avance jusqu’à l’expiration de la condition. | La baisse de PV déclenche un rappel. La concentration reste sous contrôle du MJ. L’expiration est signalée. | |
| F25 | Autorise un seul participant et publie l’ordre avec les options round, tour et conditions. Passe sur le tour d’un ennemi masqué, puis active le noir. | Aucun nom, portrait, PV, initiative ou condition privée n’est affiché. L’actif invisible n’ajoute aucun indice. Le noir couvre le panneau. | |

## 4. Audio et révélations

| Cas | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- |
| F26 | Lance musique, ambiance, environnement et un effet court. Essaie volume global, gains, pause, saut, boucle et fondu. Ferme la fenêtre joueurs et change de vue MJ. | Les pistes restent indépendantes et le son continue côté MJ. Après relance complète, aucun son ne reprend de lui-même. | |
| F27 | Crée une playlist à deux pistes. Écoute le passage à la suivante, la boucle et le mélange. Lie un preset à B, prépare B, puis applique le preset deux fois volontairement. | Les modes correspondent à la lecture choisie. Préparer B ne change pas le son. Réappliquer le preset n’empile pas deux sources sur un canal. | |
| F28 | Déclenche un bouton du soundboard pendant la musique. Essaie superposer, recommencer et ignorer. Teste le raccourci hors saisie et l’arrêt individuel puis collectif. | Les modes donnent trois comportements distincts. L’arrêt des effets garde la musique. Les raccourcis d’effet n’interfèrent pas avec la saisie. | |
| F29 | Prépare une découverte à partir d’un PNG transparent seul. Ajoute une note privée, un nom public et un titre. Prévisualise, puis publie deux fois la même image. | La préparation reste privée. La transparence est conservée. Les deux images existent indépendamment. Seules les données publiques apparaissent. | |
| F30 | Déplace, redimensionne, tourne et change la profondeur d’une révélation. Zoome ou tourne la carte et redimensionne les joueurs. | Les révélations gardent leur placement relatif à l’écran, au-dessus de la carte, du brouillard et du panneau de combat. | |
| F31 | Crée un groupe de dix glyphes. Publie une sélection de trois, puis lance le groupe complet. Interromps une séquence avec le gel ou le noir. | Seuls les trois choix apparaissent au premier essai. Le titre a sa propre durée, le son de groupe joue une fois et la musique continue. Aucune rafale ne part après reprise. | |
| F32 | Épingle un glyphe, change de scène, puis masque et rétablis le calque. Essaie une durée courte et gèle plus longtemps que cette durée. | L’épinglé survit au changement de scène. Les autres quittent la diffusion. Le rétablissement ne rejoue pas l’entrée. Le gel suspend le compte à rebours. | |
| F33 | Retire trois glyphes, compare-les depuis l’historique, puis rediffuse-en un. Relance DMS, rediffuse la carte puis utilise **Reprendre la dernière disposition**. | Les retraits conservent l’historique. Après redémarrage, la disposition revient seulement sur action volontaire, sans rejouer les animations et sons précédents. | |

## 5. Données, paramètres et accessibilité

| Cas | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- |
| F34 | Avec carte, notes, combat et médias, crée une sauvegarde dans **Paramètres**. Modifie la copie active et restaure la sauvegarde dans un dossier séparé. | Le dossier restauré contient `dms.sqlite` et `media`. La base active continue d’afficher tes modifications récentes. | |
| F35 | Sur la campagne synthétique, interromps le processus après des modifications enregistrées et pendant une diffusion, puis relance. | Les dernières opérations confirmées restent accessibles. Aucune diffusion, animation ou lecture ne reprend automatiquement. | |
| F36 | Change l’écran cible, le volume, l’opacité, la disposition et les raccourcis. Affecte la même lettre aux deux commandes, puis corrige. Redémarre et réinitialise. | Les préférences valides persistent. Le doublon est signalé. La réinitialisation préserve les campagnes et médias. Le raccourci noir agit dans un champ texte et le mute reste hors saisie. | |
| F37 | Active les animations réduites, puis essaie avec et sans fondu de scène. Teste le noir pendant le fondu. Navigue avec Tab, Maj+Tab et Échap à **1280 × 720** puis **1920 × 1080** si possible. | Les animations sont réduites selon le réglage. Le noir coupe aussi le fondu. Le focus est visible et les commandes utiles restent accessibles aux deux tailles. | |

## 6. À refaire sous Windows natif quand disponible

| Cas | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- |
| W01 | En bureau étendu, place l’écran joueurs à gauche du principal avec une autre mise à l’échelle. Reprends F02, F03 et F11, puis débranche et rebranche l’écran. | La bonne cible est utilisée. Le plein écran s’affiche sans chrome MJ. La perte d’écran sécurise la diffusion et la réouverture se fait volontairement. | |
| W02 | Sous WebView2, écoute un WAV, un MP3 et un Ogg de test. Reprends F26, F28 et F31. | Note chaque codec accepté ou refusé. Les sons et effets restent côté MJ, sans effet rejoué à la reprise. | |
| W03 | Installe le paquet NSIS sur un poste ou une VM de test déconnectés, dont tu connais l’état initial de WebView2. Vérifie le SHA-256 et démarre. | L’installation et le démarrage hors ligne réussissent. Les commandes locales restent utilisables. | |
| W04 | Sur un profil de test existant, sauvegarde puis mets à jour. Contrôle les données et teste séparément la désinstallation. | La mise à jour conserve les données. Le résultat de la désinstallation sur le profil et les fichiers est consigné. | |
| W05 | Joue une partie hors ligne sur deux écrans pendant six heures avec la carte 8K, les dix glyphes, les pistes multicanales et des sauvegardes. | Consigne les incidents, la mémoire et le p95 IPC avec le matériel et le protocole. Termine par une reprise privée et une restauration séparée. | |

Pour fabriquer le paquet et vérifier le hash, suis le [guide Windows V0.1.0](release-v0.1.0.md). Le compendium SRD (DMS-049) reste hors de la recette courante, en attente du choix de référentiel.

## Compte rendu à me renvoyer

```text
Environnement et version
Cas OK
Cas KO
Cas BLOQUÉS ou NON FAITS
Pour chaque KO, identifiant, étapes, résultat observé et capture si possible
```

Si le problème de fenêtres revient, indique si le MJ ou les joueurs manquent, l’action juste avant le problème et la sortie du terminal. Pour retrouver les preuves et les essais spécialisés, voir les rapports [DMS-006 à 015](recette-dms-006-015.md), [DMS-016 à 025](recette-dms-016-025.md), [DMS-026 à 040](recette-dms-026-040.md) et [DMS-041 à 050](recette-dms-041-050.md).

## 7. Extension Character & Bestiary — D&D 2024

Crée une **nouvelle campagne de test D&D 2024**, puis une session en cours. Les campagnes existantes gardent leur référentiel. Dans **Fiches**, crée une fiche simple, sélectionne-la, puis ouvre son **profil D&D 2024** sous le formulaire de base. Les tests marqués **À compléter** couvrent des exigences encore partielles. Tu peux reprendre les cas F01 à F37 indépendamment.

| Cas | Ticket | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- | --- |
| M701 | DMS-051 | Ouvre les anciennes campagnes. Crée et renomme une nouvelle campagne, puis relance DMS. | Les anciennes associations et fiches sont préservées. La nouvelle affiche D&D 2024 · 5.2.1. | |
| M702 | DMS-052 | Dans Vue générale, saisis Force 9 et Charisme 16. Ajoute deux classes de niveaux 3 et 2, puis enregistre. Rouvre la fiche après redémarrage. | Les modificateurs affichent −1 et +3. Le niveau total est 5 et la maîtrise +3. Les scores laissés vides restent non renseignés. | |
| M703 | DMS-052/053 | Renseigne Force 17 sur un PJ niveau 1, puis Expertise en Athlétisme. Dans Combat → Assistant de jets physiques, compare Force brute et Athlétisme au DD 10. | Le seuil est 7 en Force brute et 3 en Athlétisme. Les choix sont indépendants des maîtrises de sauvegarde. | |
| M704 | DMS-053 | Obtiens un seuil 11. Calcule sans avantage, avec avantage, avec désavantage, puis les deux. Saisis physiquement 10 puis 11. | Les probabilités sont 50 %, 75 %, 25 %, puis 50 %. Le résultat physique 11 atteint le DD. Aucun dé numérique ne part. | |
| M705 | DMS-053 | Teste un bonus physique inconnu, puis saisis sa valeur. Active ensuite une distribution particulière. Compare deux combattants dans l’assistant collectif. | Probabilité masquée tant que le bonus manque ou si une distribution particulière est signalée. Chaque combattant garde son propre seuil. | |
| M706 | DMS-054/059 | Dans Capacités et dons, crée une ressource « Souffle » avec un usage, relie une capacité et enregistre. Ajoute deux fois le même monstre au combat. Passe la ressource du premier à zéro. | Le premier affiche zéro. Le second et la fiche modèle gardent un usage. La remise à un reste manuelle. | |
| M707 | DMS-055 | Sur un PJ niveau 1 au Charisme 16, ajoute un profil d’incantation de Charisme. Ajoute un sort et des emplacements classiques et de pacte de même niveau. | Le DD de sort enregistré est 13 et l’attaque +5. Le compteur de pacte reste distinct. | |
| M708 | DMS-056 | Ajoute deux objets, équipe l’un et renseigne poids et monnaie. Saisis 1 PP, 1 PO, 1 PE, 1 PA et 1 PC. Tente d’harmoniser quatre objets. | Les quantités persistent. Le total est 1 161 PC. Un quatrième objet harmonisé est refusé. | |
| M709 | DMS-057 | Dépense des emplacements classiques et de pacte. Dans Repos, confirme l’éligibilité, renseigne les dés physiques si utilisés, prévisualise un repos court puis confirme. Recommence avec un repos long. | Le court récupère le pacte et les ressources éligibles. Le long récupère les deux catégories, les dés suivis et les PV. La prévisualisation seule ne modifie pas la fiche enregistrée. | |
| M710 | DMS-059/060 | Depuis Fiches, sélectionne Bestiaire, ouvre le compendium et cherche Aboleth. Vérifie le FP, puis copie la fiche dans la campagne. Change son nom et cherche à nouveau la source. | La variante garde ses propres valeurs. Le profil de référence reste accessible sous son nom initial, avec la page et la licence. | |
| M711 | DMS-060 | Coupe le réseau, relance DMS et recherche Alarme au niveau 1. Explore les catégories Créatures, Équipement, Dons et États. | Les références sont consultables localement. Les résultats gardent leur page et leur attribution. | |
| M712 | DMS-058 | En combat, modifie les PV d’un PJ D&D 2024 puis annule. Consulte sa fiche et la fenêtre joueurs. Fais aussi l’essai sur une créature. | Les PV du PJ suivent l’écriture et son annulation. Le modèle de la créature reste indépendant. Les valeurs exactes et fiches privées restent côté MJ. | |
| M713 | DMS-058 | Publie une révélation dans la campagne. Consulte l’inventaire d’un PJ. Choisis ensuite la découverte et confirme l’attribution. | La publication seule ne change pas l’inventaire. La confirmation ajoute l’objet au PJ dans la campagne en cours. | |
| M714 | DMS-058 | Démarre la musique et une scène Live. Ouvre une fiche et utilise l’assistant de jets depuis le combat. | La musique, la scène et le combat continuent. L’assistant et les DD restent privés. | |
| M715 | DMS-055/057/058 | À compléter · éligibilité automatisée selon le temps fictif, effets temporaires et synchronisation intégrale du grimoire et de la concentration. | Exécuter après livraison des parcours restants. | |
| M716 | DMS-060 / DMS-069 | Exécute M801 à M816. Note ton environnement et tout écart à la page SRD indiquée, en particulier les profils complexes et les liens marqués à vérifier. | Le cas du Chef gobelin, les filtres, les copies et la reprise sont validés sur ton installation. La revue exhaustive ligne à ligne reste ouverte. | |


## Recette M8 — Notes privées et source SRD

Utilise une copie de ta base si tu veux vérifier une ancienne variante ou un ancien combat.

| Cas | Ticket | Action | Résultat attendu | Résultat |
| --- | --- | --- | --- | --- |
| M801 | DMS-061 | Dans **Fiches → Bestiaire**, ouvre le **Chef gobelin (variante)** existant et déplie **Source SRD 5.2.1 FR** au clavier. Répète dans **Combat → Consulter la fiche copiée** pour un combat existant, si disponible. Réduis la fenêtre à 1280 × 720. | Le résumé affiche une fois la CA, les PV et la vitesse. Le bloc SRD reconnu est replié par défaut, sa page est visible et la lecture reste possible sans défilement horizontal. L’écran joueurs ne reçoit ni les notes ni le texte source. | |
| M802 | DMS-061 | Copie de nouveau le Chef gobelin depuis le compendium. Saisis une note privée avec deux lignes et un antislash littéral, enregistre puis relance DMS. | Les notes étaient vides lors de la copie. Après relance, les deux lignes, l’antislash et la source distincte sont conservés. | |
| M803 | DMS-061 | Ouvre une fiche créée à la main et une ancienne variante annotée. Pour la variante historique, compare le texte visible avec la copie de la base. | La fiche personnelle affiche ses notes seules. Une annotation placée après le bloc généré est conservée. Si le bloc historique a été remanié, la note d’origine reste disponible en entier. | |
| M804 | DMS-062 | Coupe le réseau, relance DMS, puis consulte Zone de vérité, Bouclier et Âme-en-peine dans le compendium. | Les entrées s’ouvrent localement. Zone de vérité se termine avec la description du sort. Bouclier conserve son bonus de CA et son prix. Âme-en-peine conserve le passage sur la limite de sept spectres. | |
| M805 | DMS-063 | Copie le Chef gobelin et le Dragon rouge adulte depuis le compendium. Vérifie leurs caractéristiques et les capacités de leurs nouvelles variantes. | Le Chef gobelin a six caractéristiques et sauvegardes, trois actions, une action bonus et une réaction avec déclencheur. Le dragon garde sa recharge 5–6 et la limite distincte dans son antre. | |
| M806 | DMS-063 | Copie l’Aboleth, prépare une rencontre avec trois exemplaires du même modèle et active-la. Après l’ajout, modifie le compteur de Domination d’esprit d’un seul combattant. | Les deux autres combattants et le modèle conservent leurs usages. Les valeurs sont gérées manuellement. | |
| M807 | DMS-064 | Consulte le Chef gobelin dans le Compendium puis une variante fraîchement copiée dans Fiches, à 1280 × 720 et 1920 × 1080. Utilise Tab et Entrée pour consulter les réactions puis la source. | CA, PV, vitesse, initiative de référence et FP sont repérables en tête. Le tableau aligne Valeur, MOD et JS. Les actions et les notes se lisent sans défilement horizontal. | |
| M808 | DMS-064 | Ajoute la variante au combat, modifie ses PV et son initiative puis ouvre sa fiche copiée. Consulte une action, utilise « Retour au combat » et ouvre l’écran joueurs. | Les PV et l’initiative de l’instance apparaissent en premier. La fiche se replie sans perdre le combat sélectionné ni le focus. Notes et capacités restent privées. | |
| M809 | DMS-065 | Dans le compendium d’une fiche de PJ, consulte Trait de feu, Alarme, Bénédiction et Boule de feu. | Trait de feu est un tour de magie. Alarme est un rituel. Bénédiction exige de la concentration et affiche la composante au complet. Boule de feu mentionne sa sauvegarde de Dextérité et sa mise à l’échelle. | |
| M810 | DMS-065 | Clique sur « Ajouter au grimoire » pour Boule de feu, annule, puis recommence et confirme. Modifie la copie et enregistre le profil. Recharge la fiche puis reviens au compendium. | L’annulation ne crée aucun brouillon. La copie éditée persiste avec sa source, l’entrée du compendium garde son texte et les emplacements du PJ restent intacts. | |
| M811 | DMS-066 | Dans le compendium d’une fiche, consulte Épée longue, Cotte de mailles, Matériel d’alchimiste et Cape de protection. | L’arme affiche Sape, l’armure affiche CA 16, l’outil affiche 4 kg et 50 po. La cape indique l’harmonisation requise et son prix reste non renseigné. | |
| M812 | DMS-066 | Annule une première copie d’Épée longue. Recommence, indique deux exemplaires, confirme puis enregistre le profil. Recharge la fiche. | L’annulation ne crée aucun objet. Deux exemplaires sont enregistrés avec leur provenance et leurs valeurs. La monnaie, les états équipé et harmonisé ainsi que l’entrée du compendium restent inchangés. | |
| M813 | DMS-067 | Recherche Druide dans le compendium. Déplie la dernière page, puis suis les liens vers Cercle de la Terre et un sort. Reviens en arrière et consulte « Références à vérifier ». | Les aptitudes et pages étendues sont consultables, les liens permettent le retour à la classe, la recherche est conservée et les renvois sans entrée restent signalés. | |
| M814 | DMS-068 | Recherche Chef gobelin par nom et FP. Filtre ensuite Taille P + Marche, puis Sorts avec Rôdeur + Concentration Oui, puis Objets magiques avec Peu courant + Harmonisation Oui. Réinitialise les filtres au clavier. | Chaque combinaison réduit les résultats avant pagination. La remise à zéro restaure le catalogue. Harmonisation « Non renseigné » et « Non » donnent des résultats distincts. | |
| M815 | DMS-069 | Sur une copie de ta base, relève les notes du Chef gobelin et les PV de trois exemplaires d’une rencontre. Ferme DMS puis relance hors ligne. | Les notes, le lien SRD et les PV par combattant sont conservés. La fermeture et la reprise n’entraînent aucune diffusion automatique. | |
| M816 | DMS-069 | Dans une campagne de test ou une base neuve, confirme la copie d’un sort et d’un objet, crée une rencontre avec trois exemplaires du Chef gobelin, puis rends un seul combattant public. | Le compendium fonctionne hors ligne. Les copies sont éditables et les trois combattants sont indépendants. L’écran joueurs présente uniquement les données publiées. | |

# ADR 0003 — Masque indépendant et tuilage expérimental

**DMS-006 · Décision proposée**

Conserver la carte seule comme source, et traiter le brouillard comme un masque séparé reconstruit par un journal reveal/hide. Les zones sans opération sont opaques. Chaque trait relie ses points successifs, avec extrémités rondes. L’annulation et le rétablissement déplacent le curseur du journal.

Sur Chromium headless sous Ubuntu/WSL2, Ryzen 7 5700X, 15 Gio visibles dans WSL, les médianes de sept reconstructions forcées par lecture d’un pixel ont été de 0,40 ms (1K), 7,10 ms (4K) et 32,60 ms (8K). Les deux surfaces RGBA représentent respectivement 8, 128 et 512 Mio théoriques. Un passage distinct du profil surface unique a mesuré environ 107 Mio de PSS initial et 2 156 Mio en pic échantillonné pour les processus Chromium renderer et GPU. Ce pic inclut les allocations et copies internes du navigateur.

À 8K, le masque paresseux en tuiles 512² a passé les assertions aux coutures avec 33 Mio de masque RGBA allouable pour cette fixture, contre 256 Mio pour le masque unique. Médiane 24,10 ms. Cette comparaison porte sur la reconstruction du masque avec lecture d’un pixel, sans mesure de la composition de toutes les tuiles à l’écran. Les assertions portent sur l’opacité, reveal/hide, annulation et conservation du pixel original.

Retenir les tuiles paresseuses comme candidat à 8K quand le masque est clairsemé. Mesurer les cas denses et la composition avant intégration du renderer. Le budget 60 Hz reste à démontrer.

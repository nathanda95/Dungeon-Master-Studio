# ADR 0005 — Révélations en espace écran

**DMS-008 · Décision proposée · Essai Windows à réaliser**

Retenir un overlay HTML indépendant de la caméra et des transformations exprimées dans l’espace écran. Les positions sont normalisées, la largeur est relative à la plus petite dimension de l’overlay et la rotation est en degrés. L’événement déclenche une animation Web Animations de 800 ms. L’application d’un instantané pose immédiatement l’état, sans animation. Le noir couvre la scène et l’overlay et annule les animations en cours. Les identifiants déjà traités sont dédupliqués dans la session du banc d’essai.

Sous Chromium headless, dix images synthétiques, un événement dupliqué, le zoom de la carte, le retour d’instantané et le noir ont été testés. Sur 60 intervalles rAF, p50 50,00 ms et p95 50,10 ms. Ces mesures décrivent une fenêtre Chromium headless sous WSL, pas le débit sur Windows. Sous Tauri/WSLg, deux fenêtres natives ont été ouvertes. Une capture a confirmé le noir initial, une capture a montré les révélations reçues dans la fenêtre joueurs et une capture a confirmé le retour au noir. La recette deux fenêtres Windows reste à faire.

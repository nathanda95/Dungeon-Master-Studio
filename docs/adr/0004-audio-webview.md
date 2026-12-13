# ADR 0004 — Audio local et Web Audio

**DMS-007 · Décision provisoire · WebView2 et écoute manuelle à réaliser**

Le banc utilise des éléments audio alimentés par des URL blob locales et reliés à un seul AudioContext. Une piste par canal rejoint le gain général. L’effet est joué sans boucle. Le démarrage et le fondu sont commandés depuis le MJ.

Sur Chromium headless sous WSL, un MP3 synthétique de 180 s, un WAV PCM et un Ogg Vorbis de 30 s ont démarré simultanément. Un effet WAV de 2 s s’est ajouté. Le seek a été confirmé par les événements `seeked`, le fondu de 2 s a été programmé avec Web Audio et la boucle MP3 a réellement franchi la fin du média. Aucun objet audio n’a été créé avant l’action de lecture. L’arrêt a mis les quatre éléments en pause.

Retenir cette architecture comme candidate. La compatibilité MP3/WAV/Ogg de WebView2, la courbe audible du fondu et les effets d’un fichier local long sur Windows restent à établir. Reporter tout choix de fallback à cette recette. Les fichiers de test sont générés par `spikes/lab/fixtures.py` et ne contiennent que des sons de synthèse.

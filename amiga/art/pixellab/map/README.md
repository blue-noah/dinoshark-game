# Le isole della mappa

Generate con [PixelLab](https://www.pixellab.ai) il 1º gennaio 2027, con `create_1_direction_object` a 85 punti e la
terra del gioco con una fragola come riferimento (ADR 0090). Le caselle si contano da sinistra a destra, da zero.

- `original-houses.png`: le 16 casette di frutta. Scelte la 0 (fragola), 1 (zucca), 2 (ananas), 3 (mela verde), 4
  (mirtillo), 12 (uva) e 6 (castello di nuvole). «cute tiny house made from a giant fruit or vegetable, with a little
  round door and window, standing on a small round floating grassy island with brown stony earth below».
- `original-gardens.png`: le 16 isole con alberi e piante, non scelte.

La mappa c'è solo nella versione moderna: `tools/map_art.py` le ridisegna in vettoriale in `assets/art/map`.

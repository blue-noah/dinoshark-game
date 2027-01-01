# Il sole

Generato con [PixelLab](https://www.pixellab.ai) il 1º gennaio 2027, con `create_1_direction_object` a 32 × 32 punti e
due colori soli: 64 proposte, di quattro tipi, in una chiamata.

- `original-31.png`: la proposta scelta, com'è uscita. «cute smiling sun, big round face with two dot eyes and a small
  smile, short rounded rays all around, flat two tones».
- `sun.py`: ne riprende disco e viso, più grandi, e disegna dodici raggi che girano: quattro quadri, più l'occhiolino
  (ADR 0086). Scrive `sun.png` e stampa le righe per `beach/src/art/heaven.rs`.
- `sun.png`: il sole del gioco. I colori li dà la luce della giornata (ADR 0084).

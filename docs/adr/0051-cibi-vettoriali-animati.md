# 51. I cibi del gioco ridisegnati dagli sprite, animati

## Stato

Accettata. Sostituisce i 31 disegni fermi dei cibi, e per loro il volume calcolato
dell'[ADR 0018](0018-volume-e-scenario.md).

## Contesto

Sull'Amiga i cibi sono di PixelLab e si muovono ([ADR 0047](0047-cibi-animati-con-pixellab.md)). Nel
gioco desktop e web erano ancora piccoli, semplici e fermi, accanto a dinoshark, animaletti e letto
già ridisegnati (ADR [0043](0043-dinoshark-vettoriale-dallo-sprite.md),
[0046](0046-animaletti-vettoriali-dagli-sprite.md), [0048](0048-letto-animato.md)).

## Decisione

- **Stesso metodo**: `tools/food_frames.py` scrive gli SVG ricalcando gli sprite, un punto sono 4
  unità. I cibi stanno in `tools/foods/`, divisi in alberi, agrumi e sud, orto e bacche. Le luci sono
  nel disegno.
- **Otto fotogrammi per cibo**, con il movimento del suo sprite: la fragola è una gelatina, il
  ravanello batte le foglie, le ciliegie dondolano, nel lime passa un lampo. Il giro dura 1,1 secondi
  e ogni cibo è sfasato rispetto al vicino. Il fotogramma 0 è il cibo a riposo.
- **Nel riepilogo della sera stanno fermi**: lì si guardano e si contano.
- **Il disegno è grande 0,95 caselle**, invece di 0,7. Urti e regole non cambiano.
- **Si caricano solo i cibi del livello**, e di notte anche quelli di domani, già apparecchiati per il
  mondo giusto. Lo stesso calcolo del domani serve agli animaletti.
- **192 punti di lato** invece di 256: è la risoluzione proporzionata alla misura a schermo, e costa
  poco più della metà.

## Misure

Spiaggia 1, build web; i KiB sono la somma dei file chiesti nei primi 16 secondi.

| | Prima | Dopo |
| --- | --- | --- |
| Cibi per iniziare | 675 KiB, 31 disegni | 532 KiB, 32 disegni |
| Disegni e livelli per iniziare | 6.714 KiB | 6.570 KiB |
| Tutti i cibi del gioco | 675 KiB | 4.982 KiB |

Nei 16 secondi, in Chrome su un Mac, i quadri più lunghi di 50 ms sono 2, l'ultimo a 0,6 secondi.

## Conseguenze

- I cibi sono gli stessi su desktop, web e Amiga.
- Per iniziare si scarica un po' meno; il resto arriva di notte, livello per livello.
- Un cibo occupa 1,1 MiB di memoria grafica: da 1 a 4 cibi nei mondi colorati, fino a 14 nel mondo
  arcobaleno, il doppio circa di notte. Prima erano 7,8 MiB sempre.
- Un cibo nuovo è una funzione in `tools/foods/`, oltre alla riga in `Place::foods`.
- Se dalla mappa si sceglie un altro mondo, i cibi possono comparire con un attimo di ritardo.

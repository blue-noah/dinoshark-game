# 39. Le caselle dell'Amiga da 32 punti, con la terra di Sunny Land

## Stato

Accettata. Sostituisce la misura della casella dell'[ADR 0032](0032-pixel-art-24-punti.md) e la
terra disegnata a mano dell'[ADR 0035](0035-terra-disegnata-a-mano.md).

## Contesto

Con le caselle da 24 punti e la terra disegnata da noi l'Amiga sembrava ancora un disegno da
principianti, lontano dai platform commerciali dell'Amiga (Zool, Superfrog, Ruff 'n' Tumble). Due
cose pesavano:

- **La misura.** A 24 punti la casella è troppo piccola per i dettagli: i sassi e l'erba sono
  macchie di pochi punti. Nei giochi professionali i personaggi sono alti circa 32 punti, e le
  caselle del disegno sono da 16, raccolte in blocchi più grandi.
- **Il disegno.** Le texture fatte da noi restavano rumorose o piatte. Fra i disegni liberi la
  famiglia Sunny Land di ansimuz è al livello che cerchiamo: terra a rilievo, erba a più toni,
  caselle da 16 punti, e di pubblico dominio.

I livelli sono alti 9 caselle e la prima riga è vuota in tutti e 15: a 32 punti lo schermo, alto
256 righe, ne mostra esattamente 8.

## Decisione

- **La casella è da 32 punti** (`TILE` in `beach/src/lib.rs` e `artgen/src/ground.rs`): 10 caselle
  in larghezza, 8 in altezza.
- **La terra viene dal foglio di Sunny Land**, `amiga/art/sunny-land/tileset.png`, copiato com'è.
  Ogni casella del gioco è fatta di 2 × 2 caselle del foglio, alla loro risoluzione: niente si
  ingrandisce. Ogni quarto sceglie, nella griglia 3 × 3 di bordi del foglio, quella dei lati liberi
  che tocca; la seconda variante mette i sassi in un quarto di terra piena.
- **La tavolozza dello scenario** prende i colori di Sunny Land per la terra e l'erba, ai posti
  della terra e dell'erba di prima: i cibi, il ponte e il letto si riducono ancora su di essa. Un
  colore del foglio che non è nella tavolozza è un errore di `make art`.
- **Lo schermo sale nel salto.** I bitplane sono alti quanto tutto il livello, 288 righe; lo schermo
  mostra le ultime 256 e sale fino a 32 righe perché la testa del dinoshark resti 16 punti sotto il
  bordo alto (`view::lift`). Lo sfondo non sale.
- **Gli sprite restano quelli di prima**, alti 24 punti, finché non arrivano quelli larghi 64.
- **Lo sfondo resta quello di prima**, disegnato con la casella da 24, finché non arriva quello di
  Sunny Land.
- **I crediti** di ogni disegno preso da altri stanno in `CREDITS.md`, con la licenza originale
  accanto ai file.

## Conseguenze

- La terra ha il dettaglio di un gioco commerciale.
- I tempi restano dentro il quadro: la riga più tarda passa da 277 a 280 sull'A1200 senza
  espansioni e da 52 a 59 con il 68030; la preparazione da 67 a 76 quadri e da 16 a 19.
- I bitplane del livello crescono: 304 byte per riga invece di 232 per la spiaggia, e 288 righe
  invece di 256.
- Gli sprite da 24 punti sono piccoli sulle caselle da 32: è il prossimo passo.
- Le caselle del foglio non si ritoccano a mano: se serve una casella che il foglio non ha, si
  disegna nello stesso stile e si dice da dove viene.

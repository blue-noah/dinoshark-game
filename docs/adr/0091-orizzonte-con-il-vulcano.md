# 91. Un orizzonte di isole vere, con il vulcano

## Stato

Accettata. Completa l'[ADR 0050](0050-spiaggia-con-pixellab.md). Della [0078](0078-dithering-e-copper-su-amiga.md) toglie, su Amiga, la foschia mescolata delle colline; della [0069](0069-contrasto-locale-amiga.md) il filo di contrasto sulle loro creste.

## Contesto

Su Amiga e MSX2++ l'orizzonte era una fila di sagome grigie, quasi piatte. Sole, terra e personaggi intanto erano diventati ricchi, e il fondale restava indietro.

## Decisione

- **Tre isole di PixelLab**, scelte da chi ha chiesto il gioco tra dodici proposte: un prato, un vulcano addormentato con la cascata, due colline di boschi con il faro. Stanno in `amiga/art/pixellab/beach/original-{meadow,volcano,hills}.png`, e `planes.py` le mette sulla linea dell'orizzonte. Il sole tramonta dietro le colline.
- **I colori sono scelti a mano.** Nella fascia dell'Amiga ce ne sono 13, perché due sono del sole. Il nuvolone ne tiene cinque, e alla terra ne vanno otto: quattro verdi, due rosa, un marrone e una sabbia. La riva, la cascata e il faro usano anche le creme della nuvola.
- **L'MSX ha una composizione sua**, `islands-msx.png`. Lì il fondale si ripete ogni 256 punti, metà dell'Amiga, e un'isola presa dal disegno grande verrebbe tagliata. Ci stanno il prato con il faro e il vulcano, che continua dall'altra parte della giunta.
- **Un faro solo** in ogni fondale: due uguali si notano.

## Conseguenze

- Sull'A1200 di serie non costa niente: lavoro medio 35%, quadro più pesante 75%, nessun quadro perso, come prima.
- Sull'MSX lo sfondo usa 110 dei 115 posti della tavolozza, e la foschia delle isole ha due livelli invece di sei.
- Nella fascia delle isole dell'Amiga non c'è posto per altri colori.

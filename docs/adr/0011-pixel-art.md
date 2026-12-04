# 11. Pixel art a 16 bit da disegni vettoriali

## Stato

Accettata. Sostituisce, della 0009, la conversione a 2 pixel per unità.

## Contesto

Il gioco deve avere l'aspetto di un platform a 16 bit, con pixel netti e animazioni a fotogrammi, senza rinunciare ai disegni SVG scritti a mano.

## Decisione

- La scena si disegna in una tela piccola, 24 pixel per casella e circa 240 righe, che si ingrandisce sullo schermo di un numero intero di volte, a pixel netti. Ogni sprite e la telecamera stanno sulla griglia dei pixel della tela.
- Ogni SVG dichiara con `width` e `height` quanti pixel misura sulla tela; il `viewBox` resta lo spazio del disegno. Il caricatore lo converte a quella misura senza antialiasing, riduce i colori a 16 livelli per canale e trasforma le trasparenze sfumate in una retinatura di Bayer.
- Il cielo è una sfumatura a fasce, una riga per pixel.
- Il dinoshark si anima a fotogrammi interi: camminata a quattro passi che segue la strada fatta, salto, caduta, respiro; palpebre e bocca sono disegni sovrapposti. I fotogrammi si generano da un unico disegno con `tools/dinoshark_frames.py`.
- L'esempio `screenshot` avvia il gioco vero in finestra e salva una schermata, per controllare il risultato.

## Conseguenze

- I disegni restano vettoriali e modificabili; la pixel art è una conseguenza del caricamento.
- Le misure in caselle degli sprite devono corrispondere ai pixel dichiarati dagli SVG; un test lo controlla per i piani dello sfondo.
- L'altezza della vista dipende un po' dallo schermo, perché l'ingrandimento è intero.

# 11. Animazioni a fotogrammi

## Stato

Accettata. I fotogrammi sono stati ridisegnati, e i passi sono otto, con l'[ADR 0043](0043-dinoshark-vettoriale-dallo-sprite.md).

## Contesto

Il dinoshark e il mondo devono sembrare vivi: un bambino deve vedere che il personaggio cammina, salta, mangia e dorme, senza rinunciare ai disegni SVG scritti a mano.

## Decisione

- Il dinoshark si anima a fotogrammi interi: camminata a quattro passi che segue la strada fatta, salto, caduta, respiro. Palpebre e bocca sono disegni sovrapposti. I fotogrammi si generano da un unico disegno con `tools/dinoshark_frames.py`.
- Quale fotogramma mostrare, il saltello, il battito delle palpebre, il galleggiare dei cibi e le Z del sonno sono funzioni pure del tempo e dello stato: lo shell si limita ad applicarle.
- I piani dello sfondo possono scorrere da soli (`drift`), oltre che con la telecamera: nuvole e luccichii del mare si muovono anche da fermi.
- L'esempio `screenshot` avvia il gioco vero in finestra e salva una schermata: sostituisce `postcard`, che ricomponeva la scena a mano.

## Conseguenze

- Le animazioni sono testabili senza finestra, come il resto dello shell.
- Ritoccare il dinoshark vuol dire cambiare lo script e rigenerare i fotogrammi, non modificare dieci SVG a mano.

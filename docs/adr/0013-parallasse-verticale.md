# 13. Parallasse anche in verticale

## Stato

Accettata

## Contesto

Con i salti e i ponti nel cielo il dinoshark sale in alto: lo sfondo deve dare profondità anche in verticale, non solo quando cammina.

## Decisione

- La telecamera guarda un po' sopra il dinoshark e lo segue in verticale con dolcezza: sale con i salti e con le piattaforme, mai sotto il fondo del livello.
- Ogni piano dello sfondo ha un fattore per asse: in verticale sale meno del terreno quanto più è lontano. I piani sono disegnati per la telecamera a terra, e da lì si spostano.
- Orizzonte, mare, isole, sole, riflesso e sfumatura del cielo scorrono con lo stesso fattore, così restano attaccati tra loro.
- I piani sono abbastanza alti da non lasciare buchi quando la telecamera sale; un test controlla che il mare resti dietro le dune.

## Conseguenze

- I salti si sentono anche nello sfondo.
- Un livello più alto può chiedere piani più alti o un nuovo test di copertura.

# 44. Gli animaletti dell'Amiga da PixelLab, una copia sola in Chip

## Stato

Accettata. Sostituisce gli animaletti di Sunny Land dell'[ADR 0041](0041-animaletti-di-sunny-land.md);
restano le coppie di sprite agganciati e i quadri preparati all'avvio.

## Contesto

L'opossum, la rana e l'aquila non sono le specie del gioco, e i demoniaci erano gli stessi disegni
con altri colori. Il metodo del dinoshark ([ADR 0042](0042-dinoshark-con-pixellab.md)) ha funzionato.

Cinque specie, normali e demoniache, con 8 quadri nei due versi, sono molti più dati di prima. Con
una copia per ognuna delle tre coppie di sprite, la spiaggia da sola voleva circa 410 KB, e l'A1200
di serie finiva la memoria Chip.

## Decisione

- **Granchio, riccio, pinguino, lumaca e folletto** si generano con PixelLab, normali e demoniaci:
  dieci disegni diversi, non scambi di colori. Il folletto salvato è un angioletto.
- **Ogni animazione ha 8 quadri** da 48 × 40, ripuliti con lo script della skill `diuis-pixel-art`.
  I quadri di un ciclo sono allineati insieme, così il passo conserva il suo su e giù.
- **I 15 colori degli sprite cambiano**: restano quelli del dinoshark, entrano il viola, i rossi,
  l'arancione e il giallo.
- **In Chip vanno solo le specie del livello, e una copia sola di ogni quadro.** Le parole di
  controllo stanno insieme al disegno, quindi due animaletti uguali non possono mostrare lo stesso
  quadro nello stesso momento: il secondo prende il quadro dopo.
- **Chi cammina** cambia quadro con la strada fatta, **chi vola** col tempo.

## Conseguenze

- La serie degli sprite sta sotto 160 KB in tutti i 15 livelli; prima era di circa 190.
- L'A1200 di serie gioca la spiaggia senza perdere quadri: riga più tarda 287 di 312, 48 con il 68030.
- Due gemelli vicini possono essere un quadro fuori passo: non si nota.
- Si vedono ancora al massimo tre animaletti insieme.
- Le regole e gli urti non cambiano.

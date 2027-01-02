# 99. Il bosco su MSX: ogni posto ha la sua VRAM, e la ROM è di 1 MB

## Stato

Accettata. Estende l'[ADR 0076](0076-msx2-con-il-v9968.md) e segue le giornate dell'Amiga
([ADR 0096](0096-posti-su-amiga.md)).

## Contesto

Su MSX si giocava sempre il primo livello della spiaggia. I 256 KB di VRAM erano pieni: due pagine di schermo, una di
caselle e una di sprite. Anche al codice restavano 2 KB, e la ROM di 512 KB non bastava per due posti.

## Decisione

- **Le giornate si alternano come sull'Amiga**: spiaggia e bosco, cinque livelli ognuno, con i cibi del posto. Non c'è
  salvataggio: il conto riparte quando si spegne.
- **Caselle e sprite si ricaricano quando cambia il posto**, a schermo spento, in meno di un secondo. I cinque livelli
  di un posto, alle tre difficoltà, devono stare in 72 caselle diverse. Nel bosco la nuvola è più bassa e il prato
  dietro la terra si ripete prima, per starci.
- **Ogni piano del bosco si ripete dal punto che gli conviene**: con un punto solo un albero restava tagliato.
- **I quadri degli sprite stanno nei dati**, non nel codice: 4 byte per quadro in cima a un banco, e poi i pezzi.
  `cast_put` mette quel banco in pagina 2 mentre li legge.
- **La ROM è di 1 MB**, sempre ASCII16. Ne sono occupati circa 540 KB: c'è posto per la neve.
- **Gli animaletti ci sono tutti**: qui non serve lasciarne fuori nessuno.

## Misure

openMSX, Z80 a 3,58 MHz, le dieci giornate giocate dalla prova a *easy*: da 51 a 57 passi al secondo sui 60 voluti e da
15 a 28 quadri; a *hard* da 50 a 57 passi e da 14 a 26 quadri. Nel primo livello la velocità è quella di prima, entro
il 2%: il pilota a volte incontra più animaletti e a volte meno, e i quadri vanno da 16 a 27 anche con la versione
vecchia. Le più lente sono quelle con più animaletti. Mai provato su un V9968 vero.

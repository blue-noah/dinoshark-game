# 29. Gli sprite dell'Amiga ridotti dagli SVG del gioco

## Stato

Accettata.

## Contesto

Nella prima immagine sull'Amiga ([ADR 0028](0028-prima-immagine-amiga.md)) il dinoshark e gli
animaletti erano disegni provvisori, fatti a mano a caratteri, a tre colori: un solo animaletto per
tutte le specie, rosso se demoniaco e giallo se normale. Nel gioco invece ogni specie ha il suo
disegno SVG, demoniaco e normale, e il dinoshark ha otto pose. Sulla spiaggia ci sono tre specie: la
lumaca, il diavoletto e il granchio (che da demoniaco è viola, non rosso).

Ogni sprite dell'Amiga è largo 16 punti e ha tre colori più il trasparente; due sprite della stessa
coppia si possono agganciare e allora hanno 15 colori, quelli da 17 a 31.

## Decisione

- **Uno strumento, `amiga/artgen`**, riduce gli SVG del gioco: ImageMagick li rasterizza a 8 volte
  la misura finale; per ogni punto vince il colore più presente nel suo quadrato di 8 × 8, portato
  al più vicino tra quelli dichiarati nell'SVG; il punto è trasparente se lo è più della metà del
  quadrato. Niente sfumature dell'antialias: solo i colori veri del disegno, con i bordi netti.
- **Il file generato, `beach/src/art/drawings.rs`, sta nel repository**: la spiaggia si compila e
  si prova senza ImageMagick. `make art` lo rifà, uguale byte per byte.
- **Il dinoshark** è grande come nel gioco, 4/3 di casella per una: 21 × 16 punti, nelle otto pose
  del gioco (fermo, respiro, quattro passi, salto, caduta) e con i suoi sette colori. Lo fanno
  quattro sprite, da 0 a 3: due coppie agganciate affiancate, nei colori da 17 a 23. La posa si
  sceglie con le regole del gioco: in aria sale o cade, a terra fa un passo ogni 0,35 caselle di
  strada o respira da fermo.
- **Gli animaletti** usano gli sprite da 4 a 7, a tre colori: per ogni disegno lo strumento tiene i
  tre colori che, presi al posto degli altri, cambiano meno i punti, pesando quanto è lontano il
  sostituto. Così restano gli occhi bianchi del granchio e l'aureola del diavoletto, che a contare
  solo i colori più usati sparivano.
- **Ogni coppia di sprite degli animaletti cambia colori a ogni quadro**: il copper dà a 4 e 5, e a
  6 e 7, i tre colori del tipo di animaletto che mostrano. Si vedono insieme due tipi, fino a due
  animaletti ciascuno; gli altri, rari sulla spiaggia, aspettano un posto libero.
- **Gli sprite si preparano all'avvio**: tutte le pose e tutti gli animaletti, nei due versi, già
  nelle parole dell'hardware: circa 5 KB. A ogni quadro si copiano soltanto.
- **La riga del pennello si legge due volte**: il nono bit e gli altri otto stanno in due registri,
  e passando dalla riga 312 alla 0 tra le due letture la riga risultava 256. Si rilegge finché il
  nono bit non cambia. La misura del quadro più pesante sul 68030 diceva 269 righe per questo.

Le caselle e i cibi restano disegni fatti a mano nei bitplane: sono il passo successivo (fatto
nell'[ADR 0030](0030-scenario-dagli-svg.md)).

## Misure

Copperline 1.4.0 con la ROM AROS, il 28 dicembre 2026, la giornata intera fino al letto:

| Macchina | Quadri | Riga più tarda del lavoro, dopo lo schermo | Prima (ADR 0028) |
|---|---|---|---|
| A1200 di serie, 68EC020 a 14 MHz | 854, nessuno perso | 102 su 313 | 219 |
| A1200 con 68030 a 50 MHz | 854, nessuno perso | 20 su 313 | 51 |

Preparare gli sprite all'avvio ha dimezzato il quadro più pesante: ridisegnarli punto per punto a
ogni quadro costava più dei passi del core. Il programma passa da 31 a 43 KB.

## Conseguenze

- Sull'Amiga il dinoshark e gli animaletti sono quelli del gioco.
- Sull'A1200 di serie il quadro più pesante usa un terzo del tempo: c'è posto per la parallasse e
  per i cibi e le caselle veri.
- Un disegno nuovo nel gioco arriva sull'Amiga con `make art`. Lo strumento non è in CI, come il
  resto dei programmi Amiga.
- Tre colori sono pochi per alcuni animaletti demoniaci: la lumaca demoniaca perde gli occhi che
  brillano. Si potrà dare 15 colori a un animaletto alla volta con una coppia agganciata.

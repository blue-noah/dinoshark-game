# 71. Sole, luna e stelle nello sfondo dell'Amiga

## Stato

Accettata. Completa l'[ADR 0034](0034-luce-della-giornata.md), dove il sole mancava, e precisa
l'[ADR 0068](0068-movimento-regolare-amiga.md): il vento sposta le nuvole di punti interi.

## Contesto

Nel gioco il sole attraversa il cielo e tramonta quando il dinoshark arriva a letto; poi vengono luna e
stelle. Sull'Amiga il cielo era vuoto, soprattutto di notte. Le quattro coppie di sprite servono al
dinoshark, agli animaletti e agli effetti.

## Decisione

- **Si disegnano nei bitplane dello sfondo, solo dove si vede il cielo:** nuvole e colline li coprono da
  sé. Il mare nasconde il sole che tramonta.
- **Colori riservati nelle tavolozze:** 4, 8 e 12 nella fascia delle nuvole, 8 e 12 in quella delle
  colline. `artgen` lascia liberi quei posti, togliendo colori quasi inutilizzati. Con questi numeri si
  scrive in due piani soli.
- **I colori di ogni momento li calcola `artgen`**, con quelli del sole del gioco. Luna e stelle nascono
  del colore del cielo e si accendono; all'alba si spengono allo stesso modo.
- **Il cielo sta fermo e le fasce scorrono:** quando una fascia si sposta di un punto, il sole si
  ridisegna. Il vento muove le nuvole di punti interi: con i quarti di punto il sole tremerebbe anche
  a gioco fermo.
- **Una maschera del cielo**, fatta una volta sola, dice dove si può scrivere. La forma nuova cancella
  da sé quella vecchia, e delle stelle si toccano solo le due che luccicano.

## Misure

Copperline, `spiaggia-1` giocata dal pilota.

| Riga più tarda, su 313 | Prima | Dopo |
|---|---|---|
| A1200 di serie, normale / difficile | 237 / 250 | 273 / 271 |
| 68030, normale / difficile | 61 / 61 | 65 / 61 |

Nessun quadro perso, neanche in due giornate di fila sull'A1200 di serie. La prima versione, che rileggeva
i quattro piani a ogni riga, costava 120 righe per il sole e quasi 200 per la notte, e ne perdeva 25.

## Conseguenze

- Sull'A1200 di serie in partita restano una trentina di righe libere: la prossima aggiunta va misurata.
- In corsa il sole può spostarsi di mezzo punto, perché le nuvole scorrono a quarti e lui a punti interi.
- La maschera occupa 10 KB.
- Manca il riflesso del sole sul mare, che nel gioco c'è.

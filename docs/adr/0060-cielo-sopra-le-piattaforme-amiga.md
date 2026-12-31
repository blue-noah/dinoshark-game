# 60. Il cielo sopra le piattaforme più alte dell'Amiga

## Stato

Accettata. Toglie il limite lasciato aperto dall'[ADR 0054](0054-parallasse-verticale-amiga.md).

## Contesto

I bitplane del livello finivano dove finisce il livello, 288 righe: lo schermo poteva salire di 32.
Saltando dalla piattaforma più alta il dinoshark usciva per un attimo dall'alto. In `bosco-1` e
`neve-1` c'è una piattaforma una casella più su che negli altri livelli: lì sarebbe uscito di più.

## Decisione

- **Sopra la piattaforma più alta ci sono sempre quattro caselle libere:** il salto pieno, il corpo del
  dinoshark e i 16 punti di margine dal bordo alto. Se il livello è già più alto non cambia niente.
- **La misura si calcola dal livello**, invece di essere uguale per tutti: ognuno paga solo la Chip che
  gli serve. Una casella di cielo costa 39 KB.
- **Lo sfondo si ferma dopo 32 righe di salita**, come prima: più su sale solo il livello.
- **Una prova fa il salto pieno dal punto più alto di ogni livello del gioco**, anche di quelli che
  sull'Amiga non ci sono ancora.

| Livelli | Righe dei bitplane | Chip in più |
| --- | --- | --- |
| `bosco-1`, `neve-1` | 352 | 78 KB |
| gli altri tredici | 320 | 39 KB |

## Misure

Copperline, `spiaggia-1` giocata dal pilota per una giornata. La riga più tarda è su 313.

| | 68030, prima | 68030, dopo | A1200 di serie, prima | A1200 di serie, dopo |
| --- | --- | --- | --- | --- |
| Quadri persi | 0 | 0 | 0 | 0 |
| Riga più tarda | 74 | 74 | 255 | 255 |
| Chip rimasta | 1 377 360 | 1 338 448 | 477 664 | 438 616 |

I valori di prima sono quelli dell'[ADR 0057](0057-riepilogo-della-sera-amiga.md).

## Conseguenze

- Il dinoshark resta sullo schermo in ogni salto, anche nei livelli che verranno.
- In cima ai salti più alti lo sfondo è fermo mentre il livello sale ancora.

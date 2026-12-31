# 66. Sull'Amiga si legge dal disco quello che serve, quando serve

## Stato

Accettata. Aggiorna l'[ADR 0041](0041-animaletti-di-sunny-land.md), l'[ADR 0047](0047-cibi-animati-con-pixellab.md)
e l'[ADR 0063](0063-schermata-iniziale-amiga.md): i loro disegni non stanno più nel programma.

## Contesto

Il programma conteneva tutti i disegni, anche quelli del bosco e della neve: 687 KB. AmigaDOS lo carica
intero prima di mostrare qualcosa, e sull'A1200 di serie resta in Chip per tutta la partita. Ogni livello
nuovo avrebbe tolto altra memoria a tutti gli altri.

## Decisione

- **Un file di dati accanto al programma**, `dinoshark.dat`, scritto da `make beach-build`. Ogni sezione
  comincia a un blocco da 512 byte, come in Hira Hira: il sistema la legge direttamente al suo posto. Una
  firma in cima dice se file e programma sono della stessa versione.
- **Prima solo l'immagine della schermata iniziale.** Appena c'è, si mostra. Le lettere cominciano a
  ondeggiare e il granchio a passare quando arrivano i loro disegni.
- **Poi solo quello che serve al livello**, mentre la schermata è animata: cibi, sfondo, le specie che ci
  vivono. Gli altri quadri dei cibi si leggono solo dove i cibi si animano, e solo per i cibi del livello.
- **Leggere non ferma lo schermo.** Le richieste sono pacchetti di AmigaDOS spediti senza aspettare, e a
  ogni quadro si guarda se è arrivata la risposta. `Forbid` si chiama solo a letture finite.
- **Niente memoria di passaggio.** Sfondo e animaletti si leggono in fondo al loro posto in Chip e si
  allargano da lì.
- **Nel programma resta quello che serve sempre:** il dinoshark, gli effetti, il terreno, il letto, i
  cartelli.
- **Se il file manca o non si legge** il gioco restituisce lo schermo, lo dice ed esce con 20.
- **`make adf`** fa il dischetto che parte da solo.

## Misure

Copperline. Nessun quadro perso in partita.

| A1200 di serie | Prima | Dopo |
|---|---|---|
| Programma | 687 KB | 254 KB, più 444 KB di dati |
| Chip libera in partita | 298 KB | 715 KB |
| Chip libera con la schermata iniziale | 131 KB | 486 KB |
| Dischetto a velocità vera: schermata iniziale, dall'accensione | 42 s | 24 s |

## Conseguenze

- Dal dischetto il livello è pronto circa 16 secondi dopo la schermata. Chi preme START subito aspetta,
  con i colori che si muovono: in tutto ci mette quanto prima.
- Mentre il dischetto gira la schermata perde circa un quadro su sette, e uno su diciotto con il 68030: il sistema
  decodifica le tracce con il processore. Le lettere si fermano nei quadri in ritardo.
- Il gioco ora sono due file, da tenere insieme.
- Un livello nuovo costa memoria solo quando si gioca: bosco e neve possono avere il loro sfondo.

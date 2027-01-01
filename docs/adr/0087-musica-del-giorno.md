# 87. La musica del giorno, in sottofondo

## Stato

Accettata. Completa gli ADR [0062](0062-schermata-iniziale-e-difficolta.md) e [0064](0064-audio-amiga.md).

## Contesto

La musica c'era solo nella schermata iniziale. Per la giornata ne serviva una in stile J-pop: accordi e ritmo ricchi,
ma una melodia facile da ricordare, da sentire a lungo senza stancarsi. Chi ha chiesto il gioco l'ha ascoltata e
approvata, a patto che restasse un sottofondo appena accennato.

## Decisione

- **Un solo spartito**, nel crate `dinoshark_tune`: 32 battute a 126 battiti al minuto, 61 secondi, che ricominciano
  senza stacco. Strofa, ponte e ritornello. Ogni versione lo suona con quello che ha.
- **Comincia la mattina e tace al letto**, dove la ninna nanna resta sola. Su computer e web sfuma con il buio.
- **I suoni del gioco vengono prima.** Mentre ne suona uno la musica si abbassa, e poi torna com'era.
- **Amiga:** melodia e basso sui primi due canali di Paula, accordi e risposte sugli altri due. Di giorno i suoni prendono
  sempre questi ultimi, uno per lato: l'accompagnamento si ferma, la melodia mai.
- **MSX2++:** la musica la suona l'FM dell'MSX-MUSIC, lo YM2413, con uno strumento nostro che somiglia alla campanella
  delle altre versioni, e una batteria leggera. I suoni restano sul PSG, quindi nessuno ruba voci all'altro. Il gioco
  cerca il chip all'avvio, anche su cartuccia. Se manca, melodia e basso vanno su due canali del PSG.
- **Computer e web:** un piccolo sintetizzatore la calcola mentre suona, con in più gli accordi pieni, la batteria e il
  raddoppio della melodia nel ritornello. Calcolarla tutta all'inizio fermerebbe il gioco, un file peserebbe.

## Alternative scartate

- **L'OPL4 del MoonSound**, il chip più ricco che openMSX emula: gli serve la ROM dei campioni di Yamaha, che non si può
  distribuire, e ce l'hanno in pochi.
- **L'OPL3 su cartuccia:** non vuole ROM, ma nella macchina dell'emulatore non c'è, mentre l'MSX-MUSIC sì.

## Conseguenze

- Sull'A1200 di serie il lavoro medio passa dal 34% al 35% del quadro e il più pesante dal 72% al 73%, senza quadri persi.
- Le registrazioni degli emulatori, confrontate con quella approvata, hanno le stesse note. La musica sta circa 15 dB
  sotto quella del titolo sull'MSX.
- Il cibo mangiato suona note di do maggiore: nelle battute in cui gli accordi ne escono può stridere un po'.
- Su un MSX a 50 Hz va un sesto più piano, come gli altri suoni.

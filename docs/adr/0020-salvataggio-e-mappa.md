# 20. Salvataggio dei progressi e mappa dei mondi

## Stato

Accettata

## Contesto

Accendere tutta la cresta richiede trenta giornate, e una bambina di cinque anni gioca a sessioni brevi: senza salvataggio ogni partita ripartiva dal primo mondo. Chi la accompagna vuole anche poter scegliere da quale mondo partire, per esempio per rigiocare quello preferito.

## Decisione

- **La progressione ricorda il mondo, non solo le giornate.** `Progress` tiene il mondo in corso, le giornate fatte in quel mondo, le placche accese (un bit per colore) e le giornate completate in tutto, che decidono il posto (ADR 0019). Così si può andare in un mondo qualunque senza spegnere le placche già conquistate; finire un mondo accende la sua placca e porta al mondo dopo.
- **Il salvataggio è testo, scritto dal core.** `Progress::to_text` scrive poche righe leggibili che iniziano con il nome del gioco e la versione del formato; `Progress::from_text` le rilegge, salta le righe che non conosce e rifiuta valori fuori misura. Il core resta senza dipendenze.
- **Lo shell sceglie dove.** `SaveSlot` salva nel `localStorage` sul web e nella cartella dei dati dell'utente sul desktop, scrivendo un file accanto e rinominandolo, perché una chiusura a metà non lasci un salvataggio rotto. Si salva ogni volta che la progressione cambia e si rilegge prima dell'avvio. Il posto predefinito è "da nessuna parte": solo il binario sceglie quello vero, così test ed esempi non toccano i progressi della bambina.
- **La mappa è fatta di sprite**, come i comandi touch (ADR 0016), senza la UI di Bevy: sette isole su un sentiero, colorate come i mondi, con una stellina sui mondi finiti e il dinoshark sull'isola scelta. Si apre e si chiude con il pulsante in alto a sinistra, il tasto M o Start del gamepad; Esc la chiude. Si sceglie toccando un'isola, oppure con destra, sinistra e il salto, gli stessi comandi del gioco.
- **Con la mappa aperta il mondo si ferma.** La simulazione non avanza e i comandi touch sono spenti, anche dopo la chiusura finché tutte le dita non si alzano: il tocco che sceglie un'isola non fa camminare né saltare il dinoshark. Scegliere un mondo ricomincia la giornata dall'inizio, nel posto di oggi.

## Conseguenze

- Un salvataggio di una versione futura con righe in più si legge ancora; un formato incompatibile cambierà il numero di versione e verrà ignorato, ripartendo da capo.
- La progressione salvata vive per dispositivo e per browser: sul web, cancellare i dati del sito la azzera.

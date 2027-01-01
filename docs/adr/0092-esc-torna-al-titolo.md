# 92. I tasti in una tabella sola; Esc torna al titolo, Q esce

## Stato

Accettata. Completa l'[ADR 0062](0062-schermata-iniziale-e-difficolta.md), che non lo prevedeva.

## Contesto

Per cambiare difficoltà bisognava riaprire il gioco. Su computer e web Esc non faceva niente mentre si
giocava, e sull'Amiga chiudeva tutto il programma. Solo la versione MSX tornava al titolo. Su computer Q chiudeva il
gioco subito, e un bambino che preme a caso poteva trovarlo chiuso.

Ogni versione aveva i suoi tasti scritti nel suo codice, e si erano allontanate: W e A, D e invio c'erano solo
su computer e web, o solo in parte sull'MSX. Le pagine del sito li ripetevano a mano.

## Decisione

- **Tutti i tasti stanno nel crate `dinoshark_controls`,** senza dipendenze, come in Hira Hira: una tabella
  comune, le eccezioni di ogni versione e, per ogni azione che una versione non ha, il motivo. Le quattro
  versioni leggono i tasti solo da lì, su Amiga e MSX mentre si compila. Le prove controllano che un tasto non
  faccia due cose insieme e che ci sia sulla tastiera di quella macchina.
- **Ora si gioca con gli stessi tasti dappertutto:** frecce o A e D; barra, su, W o invio per saltare. V è il
  suono ovunque; M è la mappa dove c'è, se no anche lei il suono.
- **Il sito li riceve dalla release:** il workflow `retro` pubblica `keys.json` accanto al dischetto e alla
  cartuccia, scritto dalla stessa tabella.
- **Esc, mentre si gioca, riporta alla schermata iniziale, in tutte le versioni.** La difficoltà resta
  quella scelta.
- **Chiude prima quello che è aperto sopra il gioco:** la mappa su computer e web, le impostazioni
  sull'Amiga.
- **Su computer e web il gioco aspetta sotto il titolo:** se si riparte con la stessa difficoltà la
  giornata riprende da dov'era, così un Esc per sbaglio non fa perdere niente. Con un'altra difficoltà
  ricomincia, come prima.
- **Su Amiga e MSX START comincia una giornata nuova:** titolo e livello non stanno insieme nella memoria
  di serie. I conti delle giornate finite restano.
- **Q esce dal gioco, su computer e Amiga, e prima chiede:** QUIT?, con Y per il sì e N per il no. Anche
  Esc, e sul computer un tocco fuori dal sì, vogliono dire no; la barra e le frecce non rispondono. Il
  gioco intanto aspetta. Nella schermata iniziale Esc non fa niente.
- **Conta il posto del tasto, non la lettera,** come per gli altri: su una tastiera tedesca Y e Z sono
  scambiate. Sul computer si può anche toccare YES.
- **Nel browser e su MSX Q non c'è:** una pagina non può chiudere la sua scheda, e una cartuccia non ha un
  sistema a cui tornare.
- Sull'Amiga, chi comincia da riga di comando senza titolo esce con Esc, come prima.

## La memoria dell'Amiga

Provando la domanda è uscito un difetto che c'era già: a Normale, sull'A1200 di serie, anche le impostazioni
aperte in partita fermavano il gioco. Le tabelle della schermata iniziale, 71 KB dei 128 dell'arena, si
liberavano dopo che la giornata aveva preso i suoi, e ne restava meno di 1. Ora si liberano prima, e i livelli
delle tre difficoltà si preparano all'inizio, sotto di loro: in partita si usano 60 KB invece di 130.

## Conseguenze

- Tornando al titolo i suoi disegni si ricaricano, perché si liberano quando si comincia: su computer e web
  dietro al velo, sull'Amiga con lo schermo nero per il tempo della lettura dal disco.
- Nel browser a schermo intero il primo Esc lo prende il browser, che torna alla finestra.
- Sui telefoni, senza tastiera, al titolo si torna riaprendo il gioco.

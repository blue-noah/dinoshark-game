# 97. Su Amiga due animaletti con gli stessi sprite, uno più in alto e uno più in basso

## Stato

Accettata. Estende l'[ADR 0041](0041-animaletti-di-sunny-land.md) e l'[ADR 0096](0096-posti-su-amiga.md).

## Contesto

Gli animaletti hanno tre coppie di sprite, quindi se ne vedevano al più tre insieme. Con i livelli veri ne restavano
fuori 40 su 93 (ADR 0096), e con tre sullo schermo non c'era posto per le stelline.

## Decisione

- **Una coppia di sprite riparte più in basso**: quando il primo disegno è finito, il copper scrive il puntatore ai
  dati, la posizione e l'altezza del secondo. Le parole di controllo in memoria del secondo disegno non si toccano.
- **I posti nella lista sono fissi**, uno ogni sei righe e più fitti dove serve (`copper::reuses`): di solito scrivono
  nel registro che non fa niente. Mancano dove il copper è già occupato con il riflesso del mare o con il cambio di
  fascia dello sfondo.
- **La riga sta tra i due disegni**: dopo quella che segue il primo, in cui l'hardware legge la chiusura, e prima di
  quella in cui comincia il secondo. Gli animaletti camminano su caselle da 32 righe e sono alti 40, quindi chi vola e
  chi cammina di solito possono dividere la coppia, due piattaforme vicine no.
- **Chi divide con chi lo decide `cast`**, a ogni quadro. Con uno o due animaletti non divide nessuno: avanza già una
  coppia per gli effetti. Se non ci stanno tutti restano i più vicini al dinoshark.
- **La tabella di chi resta fuori** scende da 40 a 24 animaletti, e la prova che gioca ogni livello usa la stessa
  assegnazione del gioco, contando anche l'altezza dello schermo.

Scartato: copiare il secondo disegno in memoria sotto il primo, così lo sprite continua da solo. Sono 640 parole di Chip
per animaletto a ogni quadro, troppe per l'A1200 di serie.

## Misure

A1200 di serie in Copperline, dieci giornate del pilota automatico, con i dati compressi dell'[ADR
0098](0098-dati-compressi-su-amiga.md): lavoro medio dal 37 al 39% di un quadro (dal 32 al 36% con meno animaletti), il
più pesante 86%. Si perde un quadro ogni due giornate, di notte, come senza questa modifica. Con 68030 e Fast RAM
nessuno, e il più pesante è sotto il 50%.

Da provare su un Amiga vero: l'emulatore segue le regole dell'hardware, ma il riuso degli sprite è una delle cose in
cui i dettagli contano.

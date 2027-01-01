# 83. Sull'A1200 di serie i lavori pesanti vanno a turno

## Stato

Accettata.

## Contesto

Sull'A1200 di serie, con 2 MB di Chip e nient'altro, un quadro della spiaggia prendeva in media il 40% del tempo e
il più pesante il 90%. Nessun quadro si perdeva, ma non restava posto per altro. Misurando ogni lavoro con il
pennello si è visto che:

- i colori della luce costavano molto più dei loro conti: un colore passava da catene di iteratori che il
  compilatore per il 68020 traduce male;
- sole, luce del giorno e riepilogo della sera potevano cadere nello stesso quadro;
- il sole si cancellava e si ridisegnava anche quando il disegno nuovo copriva già il vecchio;
- scorrimento e avanzamento della giornata facevano moltiplicazioni e divisioni a 64 bit, che il 68020 fa a pezzi.

## Decisione

- **Cicli semplici** dove si passa per decine di righe: cielo, sole e acqua delle buche. Solo somme e spostamenti
  di bit, senza iteratori concatenati.
- **A turno:** se si è appena ridisegnato il sole la luce aspetta un quadro, e recupera quando il sole è fermo.
- **Di notte** il riepilogo si dipinge un quadro sì e uno no, e negli altri cambia luce l'acqua. Le figure grandi
  si dipingono in due metà.
- **Il sole** si cancella solo quando il disegno nuovo non copre il vecchio.
- **Gli animaletti lontani** si scartano prima dei conti precisi.

## Conseguenze

- Il lavoro scende al 33% in media e al 71% nel quadro più pesante, misurato in emulatore sulla giornata di prova.
- Lo schermo mostra le stesse cose. La luce può arrivare qualche quadro più tardi.
- Il limite che resta è la memoria: mentre si disegna lo schermo il processore aspetta la Chip, e per il quadro
  più pesante contano soprattutto gli accessi.

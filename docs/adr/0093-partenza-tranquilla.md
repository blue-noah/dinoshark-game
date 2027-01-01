# 93. Una zona tranquilla alla partenza

## Stato

Accettata. Precisa l'[ADR 0017](0017-animaletti-demoniaci.md).

## Contesto

Chi si sveglia e resta fermo a guardare il mare veniva spinto: in tutti i 15 livelli, a Facile e Normale,
un animaletto arrivava alla partenza dopo 6-20 secondi, e in un minuto spingeva il dinoshark fino a sei
volte, contro il bordo sinistro dello schermo. Chi gioca ha cinque anni: può fermarsi prima ancora di
capire che si comincia.

## Decisione

- **Gli animaletti demoniaci si girano prima delle quattro colonne intorno alla partenza**, come fanno
  davanti a una buca. Vale per chi cammina e per chi vola, da tutti e due i lati.
- **Chi è nato lì ci resta**, e chi ci finisce spinto può uscirne. Tornati buoni possono venirci: non
  spingono nessuno.
- **Più avanti le spinte restano:** fanno parte del gioco.
- La regola sta nel core, quindi vale per tutte le versioni, e si guarda solo quando un animaletto cambia
  colonna: sull'A1200 e sull'MSX non costa niente di più a ogni passo.

## Alternative scartate

- **Dinoshark intoccabile finché non si preme un tasto:** gli animaletti gli passerebbero attraverso.
- **Spostare gli animaletti nei livelli:** camminano su tutta la piattaforma, che spesso arriva alla
  partenza.

## Conseguenze

- Un test gioca un minuto da fermo in ogni livello, a ogni difficoltà: un livello nuovo con un animaletto
  disegnato troppo vicino alla partenza non passa.

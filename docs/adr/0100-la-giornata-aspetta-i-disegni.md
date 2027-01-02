# 100. La giornata aspetta i suoi disegni

## Stato

Accettata. Completa l'[ADR 0049](0049-disegni-web-gia-convertiti.md).

## Contesto

Su un iPhone SE 2 il bosco si componeva un pezzo alla volta, con gli alberi per ultimi, e alcuni
animaletti comparivano e sparivano. Il gioco cominciava appena si premeva START, anche se i disegni
erano ancora in viaggio. Un animaletto ha 16 disegni: finché ne manca qualcuno, nei fotogrammi che non
ci sono non si vede niente, e lampeggia. Lo stesso poteva succedere al risveglio in un posto nuovo.

## Decisione

- **La giornata comincia quando i suoi disegni ci sono tutti** (`ready.rs`). Premuto START, la scritta
  saltella e il titolo resta, con la sua musica, finché non sono arrivati.
- **Di notte si dorme finché non ci sono i disegni di domani**: resta il riepilogo della sera.
- **Un disegno che non arriverà non si aspetta**: senza rete il gioco parte lo stesso.
- **Cibi e animaletti tengono il fotogramma di prima** se quello nuovo non c'è ancora. Serve quando si
  cambia mondo dalla mappa, a giornata già aperta: in quel caso il dinoshark aspetta fermo.
- **Sul web i disegni del titolo passano per primi** (`web/index.html`): quelli della giornata partono
  quando sono arrivati. Prima viaggiavano insieme, e lo schermo restava vuoto più a lungo.

Scartato: cominciare a scaricare il posto di domani durante il giorno. Aprire i disegni grandi blocca il
gioco per qualche decimo di secondo su un telefono, e di notte non si nota.

## Misure

Build web in Chromium su un Mac, processore rallentato 4 volte, schermo di un iPhone SE 2, prima visita.
START premuto appena si vede:

| | Prima | Dopo |
| --- | --- | --- |
| Rete a 10 Mbit/s, si riparte dal bosco | il bosco si compone in oltre 4 secondi, sotto gli occhi | dopo circa 5 secondi sul titolo compare intero |
| Rete a 4 Mbit/s, dalla spiaggia al bosco di notte | non misurato | al risveglio il bosco è intero |

Con i disegni del titolo per primi, a 10 Mbit/s su HTTP/2, la schermata iniziale compare dopo 3,1 secondi di
schermo vuoto invece di 9,2; l'ultimo disegno del bosco arriva nello stesso momento di prima.

Da riprovare sull'iPhone vero.

## Conseguenze

- Con una rete lenta si aspetta qualche secondo in più sul titolo, o a letto.
- I disegni nuovi della giornata vanno aggiunti a `Art::of_the_day`.

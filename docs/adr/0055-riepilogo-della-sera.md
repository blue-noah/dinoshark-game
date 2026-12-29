# 55. Il riepilogo della sera e i conti che restano

## Stato

Accettata. Sostituisce la fila di cibi nel cielo dell'[ADR 0010](0010-luce-e-parallasse.md).

## Contesto

Quando il dinoshark va a letto i cibi della giornata comparivano in fila nel cielo: niente numeri,
niente animaletti, e la mattina dopo tutto era dimenticato. Serve un riepilogo a pieno schermo con
quanta e quale frutta si è mangiata e quanti animaletti sono tornati buoni, e dei conti che
crescano da un mondo all'altro. Chi gioca ha cinque anni: niente parole, solo figure e cifre.

## Decisione

**Il conto sta nel core.** `Tally` tiene un numero per ogni cibo e per ogni specie. Quello della
giornata si ricava dalla simulazione (`Tally::of_day`): i cibi del pasto e gli animaletti che non
sono più demoniaci, quindi ognuno conta una volta sola. Il totale è una somma che, piena, resta al
massimo. È `no_std` e non sa niente di schermi: l'Amiga lo potrà usare com'è.

- Il totale cresce **quando la giornata è completa**, cioè al risveglio. Una giornata lasciata a metà
  per cambiare mondo non conta, e tornare indietro sulla mappa non azzera niente.
- `Tally` è separato da `Progress`: sono due domande diverse, e ripartire da un mondo tocca solo la
  seconda.

**Il salvataggio ha due righe in più**, `foods strawberry:3 kiwi:1` e `critters crab:2`, nello stesso
formato «dinoshark 1». Chi non le conosce le salta; chi non le trova parte da zero. Una riga rovinata
perde solo le voci che non si capiscono, mai la progressione.

**Lo schermo** ha due cartelli sopra la notte velata:

- quello chiaro, con il sole che fa capolino, è **oggi**: ogni cibo una volta sola con il suo numero
  accanto, poi gli animaletti nella versione buona. Senza niente da contare c'è il dinoshark che
  sorride;
- quello blu con le stelle è **dall'inizio del gioco**: un cesto per i cibi, un cuore alato per gli
  animaletti. I conti partono da quelli di stamattina e salgono fino a comprendere la giornata.

Le figure compaiono una alla volta con il saltello di sempre e il suono di quando le si è prese. La
disposizione è una funzione pura: sceglie le colonne che danno le figure più grandi, dentro lo
schermo sicuro e lontano dal pulsante della mappa. I comandi touch si fanno da parte. Con la mappa
aperta il riepilogo si nasconde.

**La notte dura quanto serve**: mai meno dei 7 secondi di prima, altrimenti quanto basta perché
compaia tutto più 4 secondi per guardarlo. Il velo cala dopo un secondo e mezzo, così si vede il
dinoshark infilarsi a letto.

**Un salto, un tocco o un clic mandano avanti**: il primo mostra subito tutto, il secondo sveglia il
dinoshark. Non contano finché non compare la prima figura, né nei due terzi di secondo dopo che si
vede tutto: chi preme due volte di fila vede comunque i conti. Vale solo una pressione nuova.

**Le cifre e i cartelli** li disegna `tools/scoreboard.py`: Bevy qui è compilato senza testo, e
così i numeri hanno lo stile del resto. I cartelli si allargano a qualunque misura, con gli angoli
interi.

**Sulla mappa dei mondi** gli stessi due conti stanno in basso al centro, piccoli.

## Misure

Build web: 15 disegni in più, 180 KiB in PNG, e 22 KiB di wasm compresso. Si caricano all'avvio.

| Giornata | Durata della notte |
| --- | --- |
| Niente | 7,8 secondi |
| 3 fragole, 1 ciliegia, 2 granchi | 8,9 secondi |
| 14 cibi e 3 specie, una volta ciascuno | 12,3 secondi |

## Conseguenze

- `NIGHT_TICKS` è la durata minima della notte e resta la misura del buio; quella vera la dice
  `Show::night`.
- Le cifre si rifanno in `Update` e non in `PostUpdate`: lì Bevy aggiunge la mesh agli sprite appena
  nati, e toglierne uno nello stesso momento manda il gioco in errore.
- Il cartello copre quasi sempre il dinoshark che dorme.
- Il riepilogo mostra i cibi fermi: sono figure da contare.
- Sull'Amiga il riepilogo manca ancora.

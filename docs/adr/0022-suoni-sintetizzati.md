# 22. Suoni sintetizzati

## Stato

Accettata

## Contesto

Finora il gioco era muto: l'audio era stato lasciato fuori per non appesantire la versione web. Per una bambina di cinque anni però un suono dice "bravo" e "attento" meglio di qualunque disegno, e la scala dei colori dell'arcobaleno si presta a farsi sentire.

## Decisione

- **Niente file audio: i suoni si calcolano all'avvio.** Ogni suono è un elenco di note con un glissando e un inviluppo morbido (attacco di pochi millisecondi, poi una discesa fino al silenzio), messe in fila in campioni da una funzione pura, `render`, che i test controllano: durata, volume mai oltre il massimo, niente clic all'inizio e alla fine, frequenza giusta, glissando nella direzione giusta. Un'armonica leggera rende il suono da giocattolo.
- **Bevy suona i campioni senza decoder.** Si attiva solo `bevy_audio`, senza vorbis o altri formati; `Tone` è una sorgente audio che restituisce i campioni calcolati. Su web l'uscita è WebAudio, su desktop quella del sistema.
- **Ogni fatto della giornata ha il suo suono**, tranne l'atterraggio, che succede troppo spesso: salto, boing sul rimbalzo, scintille quando un animaletto torna buono, testata, spinta, caduta nella buca, fanfara quando si accende una placca e ninna nanna quando si raggiunge il letto.
- **Mangiare suona la nota del colore.** Do, re, mi, sol, la e il do sopra, dal rosso al viola: stanno bene insieme in qualunque ordine, così nel mondo arcobaleno i cibi suonano una melodia e in un mondo di un colore la nota è sempre la stessa.
- **Il browser accende l'audio al primo tocco.** I browser tengono l'audio sospeso finché non si interagisce con la pagina, e iOS lo sospende tornando dalla Home: la pagina tiene nota dei contesti audio aperti dal gioco e li riaccende a ogni tocco o tasto.

## Conseguenze

- Il gioco web cresce di poco: misurato nella PR che introduce i suoni.
- Su Linux serve la libreria ALSA, che la CI già installa.
- Un suono nuovo è un elenco di note in `Cue::notes`, non un file.

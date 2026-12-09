# 16. Levetta mobile e pulsante del salto

## Stato

Accettata. Sostituisce [0015](0015-comandi-touch.md).

## Contesto

Con le zone fisse dell'ADR 0015 il pollice deve trovare il punto giusto e un dito che scivola oltre metà schermo cambia comando. Sui telefoni i platform fatti bene usano altro.

## Decisione

- **Metà sinistra: levetta mobile.** Compare dove si appoggia il pollice, che non deve mirare. Conta solo lo spostamento orizzontale, oltre una piccola zona morta. Se il pollice va oltre il bordo, la levetta lo segue: tornare indietro cambia subito direzione.
- **Metà destra: salto.** Il pulsante sta sotto il pollice destro, ma vale tutta la metà. Tenerlo premuto fa il salto alto, perché il core taglia il salto al rilascio.
- **Ogni dito resta legato alla metà dove si è appoggiato** finché non si alza. Il pollice della levetta che scivola a destra non salta, e viceversa.
- **Misure in punti dello schermo**, non in caselle: i comandi hanno la stessa grandezza sotto il dito su ogni telefono.
- **Fuori dai margini sicuri.** Notch, angoli e barra della Home arrivano dal CSS (`env(safe-area-inset-*)`), che il gioco legge sul web.
- **I comandi si vedono solo dopo un tocco** e spariscono quando si usa tastiera o gamepad.
- La logica è pura, provata senza schermo; Bevy legge le dita e disegna.

## Conseguenze

- Comandi che si usano senza guardarli, come nei giochi per telefono.
- Sul web serve `web-sys` per leggere i margini sicuri.

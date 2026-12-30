# 59. Impronte nei nomi di disegni e livelli, e regole di sicurezza della pagina

## Stato

Accettata. Completa l'[ADR 0025](0025-cloudflare.md): anche disegni e livelli sono immutabili.

## Contesto

A ogni avvio il gioco chiedeva al server circa 200 disegni e livelli, anche se non erano cambiati:
senza un'impronta nel nome, il browser non può sapere che la sua copia è ancora buona.

In WebKit, il motore di Safari, la seconda visita non partiva: con il service worker attivo, il `preload` con `integrity`
consegnava al gioco un WebAssembly troncato.

## Decisione

- **La build mette un'impronta del contenuto nel nome di ogni disegno e livello.** Lo fa
  `web/finish.py`, che `trunk` lancia alla fine. Il browser li tiene per un anno e il service worker li
  prende dalla copia salvata.
- **Il gioco continua a chiedere il nome di sempre.** La pagina, da cui passano già tutte le richieste,
  lo cambia in quello vero con una tabella scritta dalla build.
- **La pagina ha una Content-Security-Policy**: carica solo i file del gioco ed esegue solo i propri
  script, riconosciuti dall'impronta che `web/finish.py` scrive in `_headers`.
- **Niente `integrity` sui file del gioco**, che vengono dallo stesso sito della pagina.

## Conseguenze

- Un disegno cambiato è un nome nuovo: si scarica solo quello.
- La pagina pesa circa 10 KB compressi in più, per la tabella dei nomi.
- Una pagina che carica qualcosa da un altro sito richiede di cambiare la regola in `web/_headers`.
- Per la build serve Python 3, già usato dagli script in `tools/`.

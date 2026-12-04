# 5. Contenuti guidati dai dati

## Stato

Accettata

## Contesto

Livelli, cibi, amici, meteo e parametri del movimento cambieranno spesso, anche mentre una bambina prova il gioco. Aggiungerli o regolarli non deve richiedere codice nuovo.

## Decisione

- I livelli si disegnano in Tiled e si salvano in JSON (`.tmj`).
- Tipi di cibo, amici, meteo e parametri del movimento sono file RON.
- Lo shell carica i file come asset Bevy, con ricaricamento a caldo durante lo sviluppo, e passa il loro testo al core.
- Il core interpreta e valida il testo con funzioni pure e lo converte nei propri tipi.

## Conseguenze

- Un frutto o un livello nuovo è un file, non codice.
- Interpretazione e validazione dei dati sono coperte dagli unit test del core.
- Un test carica tutti i file di dati del repo: un dato sbagliato fa fallire la build, non il gioco.

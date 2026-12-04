# 12. Ponti arcobaleno attraversabili da sotto

## Stato

Accettata

## Contesto

I livelli hanno bisogno di passaggi sopra le buche e di strade in alto, belli da vedere per una bambina di cinque anni e mai frustranti.

## Decisione

- Il ponte arcobaleno è una casella del livello, `=`. Il dinoshark ci si appoggia solo scendendo da sopra; da sotto e di lato ci passa attraverso. Così ci si sale con un salto da sotto, senza battere la testa.
- La regola sta nel controller del core, che resta l'unica fonte della fisica: i ponti si provano come il resto, con test e mutanti.
- Lo shell disegna il ponte a pezzi che si ripetono, con una nuvoletta ai due capi, e lo fa luccicare con stelline che si accendono ognuna al suo tempo, calcolate da funzioni pure.

## Conseguenze

- Un ponte si aggiunge a un livello scrivendo `=` nel file di testo.
- Non si può scendere da un ponte se non camminando oltre il capo.

# 4. Controller cinematico su griglia

## Stato

Accettata

## Contesto

La sensazione del salto è il cuore del gioco e deve perdonare le imprecisioni di un bambino di 5 anni. Ogni regola del movimento deve essere verificabile al singolo passo (ADR 0003).

## Decisione

- Il movimento è scritto a mano nel core: velocità, gravità, collisione tra rettangoli (AABB) e griglia del livello, risolta un asse alla volta.
- La permissività è fatta di regole esplicite: coyote time, jump buffer, altezza del salto variabile, gravità ridotta in cima al salto, correzione sugli spigoli, forte controllo in aria.
- Nessun motore fisico.
- I parametri (velocità, gravità, tempi) stanno in un file di dati (ADR 0005), così la sensazione si regola senza ricompilare.

## Conseguenze

- Ogni regola del salto ha i suoi test. Gli invarianti, come "il dinoshark non attraversa mai un blocco solido" e "non esce mai dal mondo", hanno property test.
- Anche gli oggetti che si muovono (piattaforme mobili, palle di neve da spingere) sono scritti a mano, con regole semplici.

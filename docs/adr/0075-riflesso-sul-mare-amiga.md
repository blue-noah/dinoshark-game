# 75. Il riflesso del sole e della luna sul mare, su Amiga

## Stato

Accettata.

## Contesto

Il sole scende sul mare e la luna ci sta sopra ([ADR 0071](0071-sole-luna-stelle-amiga.md)), ma l'acqua non se ne
accorgeva. Gli sprite sono tutti occupati, e disegnare strisce nei bitplane a ogni quadro costa troppo. La prima
prova, tutta con il copper, rifaceva ogni striscia nello stesso quadro, e sull'A1200 di serie ne perdeva uno.

## Decisione

**Le strisce le fa il copper, senza toccare i bitplane.** In ogni riga del mare un colore occupa più punti degli
altri: il copper lo schiarisce sotto il sole e poco dopo lo rimette com'era. Ogni striscia ha un centro e un alone
più tenue, e una riga ogni tre resta d'acqua. Dove il mare è a puntini ([ADR 0078](0078-dithering-e-copper-su-amiga.md))
si accende solo una delle due tinte, e la striscia viene sgranata senza costare niente.

**Prima deve stare sull'A1200 di serie, poi usa quello che trova.** È la regola per ogni abbellimento nuovo:

| | A1200 di serie | 68030 con 4 MB di Fast |
| --- | --- | --- |
| righe rifatte per quadro | tre, a turno | tutte |
| che cosa si muove | la larghezza delle strisce | anche la luce e la posizione |
| nei quadri più pieni | il riflesso sta fermo | si muove sempre |

Nelle impostazioni ([ADR 0074](0074-impostazioni-amiga.md)) la voce «Sparkling sea» accende la versione ricca anche
su una macchina di serie. Il riflesso si toglie del tutto insieme al sole e alla luna.

**I conti si tengono pronti:** i colori di ogni tinta cambiano solo con la luce, e nella lista si riscrive solo la
striscia che è cambiata. Quando lo schermo sale si copiano tutte, già fatte.

## Conseguenze

- Tra un cambio di colore e l'altro al copper servono almeno 24 punti: strisce più strette non si possono fare.
- Quanto costa, in una giornata giocata da sola nell'emulatore. Nessun quadro perso, né prima né dopo.

| | lavoro medio | quadro più pesante |
| --- | --- | --- |
| A1200 di serie, facile | 36% → 40% | 84% → 89% |
| A1200 di serie, difficile | 36% → 40% | 84% → 91% |
| 68030, facile | 6% → 10% | 20% → 26% |
| 68030, difficile | 6% → 9% | 19% → 23% |

- Se cambiano i colori del mare va rifatta la tabella di `glitter.rs`: un test lo ricorda.
- Non è provato su un Amiga vero.

# 67. Sull'Amiga il movimento è regolare, a quarti di punto

## Stato

Accettata. Precisa l'[ADR 0033](0033-sfondo-a-fasce.md): le fasce ora scorrono a quarti di punto.

## Contesto

Il gioco fa 60 passi al secondo e lo schermo PAL 50 quadri: un quadro su cinque faceva due passi. In corsa
il terreno avanzava di 3 o 4 punti, e ogni cinque quadri di 6 o 7: dieci strappi al secondo. Gli sfondi
lenti restavano fermi per più quadri e poi saltavano di un punto.

Quando l'occhio segue qualcosa che si muove somma i quadri. Se il movimento è regolare e a frazioni di
punto l'immagine sembra più definita di quanto è, senza toccare i disegni.

## Decisione

- **Si mostra il momento esatto del quadro.** Ci si ricorda dov'erano tutti prima dell'ultimo passo e si
  disegna il punto in mezzo che tocca a quel quadro. Il core non cambia.
- **Le posizioni orizzontali sono in quarti di punto**, la precisione dell'AGA: i bit 8–9 e 12–13 di
  `BPLCON1` per livello e sfondo, i bit 3–4 della seconda parola di controllo per gli sprite. Cambiano
  insieme: se no il dinoshark tremerebbe sul terreno.
- **In verticale si resta ai punti interi:** l'hardware non ha di meglio.
- **Chi in un passo fa più di mezza casella non si vede per strada:** è stato rimesso altrove, come chi
  torna su dall'acqua.

## Misure

Copperline, `spiaggia-1` giocata dal pilota: nessun quadro perso.

| | Prima | Dopo |
|---|---|---|
| Differenza tra un quadro e l'altro in corsa, al più | oltre 2 punti | 1/4 di punto |
| Riga più tarda, A1200 di serie, normale e difficile | 238, 251 | 247, 260 |
| Riga più tarda, 68030 | 61 | 61 |

I bit degli sprite sono verificati nell'emulatore: un animaletto fermo, spostato di 0, 1, 2 e 3 quarti.

## Conseguenze

- Quello che si vede è in ritardo di un passo, 1/60 di secondo; prima in media di quasi mezzo.
- Su uno schermo moderno i quarti si vedono solo se l'emulatore conserva i 1280 punti di una riga; la
  regolarità si vede sempre.
- La schermata iniziale si muove ancora a punti interi.

# 70. L'acqua delle buche dell'Amiga la colora il copper

## Stato

Accettata. Sostituisce i disegni dell'acqua dell'[ADR 0061](0061-acqua-nelle-buche-e-gioco-facile.md); restano la schiuma e
i ponti.

## Contesto

L'acqua delle buche era un blu solo con il buio sul fondo e trattini fermi. I 15 colori del livello sono
tutti presi, e ridisegnare l'acqua a ogni quadro costa troppo all'A1200 di serie.

## Decisione

- **Cinque colori cambiano riga per riga**, dalla riga 196 in giù. Lì il livello mostra solo terra, ponti
  e acqua, e terra e ponti quei cinque non li usano: una prova lo controlla.
- **Uno sfuma dall'azzurro al buio**, a 24 bit; in superficie ci si specchia il cielo, e al tramonto diventa
  dorata. **Uno fa i raggi di luce**, che si perdono verso il fondo. **Tre fanno i riflessi**, che si
  accendono a turno e sembrano scorrere.
- **I bitplane non cambiano mai:** si muovono solo i colori.
- **L'acqua segue il livello** quando lo schermo sale: ogni riga ha il colore della sua profondità.
- **Si lavora solo se una buca è in vista.** Se no, e dietro al riepilogo, la lista del copper finisce
  prima: basta cambiare una parola. Ogni quadro si rifanno metà delle sfumature e un terzo dei riflessi.
- **Sotto la riga 196 il cielo non si calcola più:** lo coprono le dune.
- **Le tabelle stanno nell'arena.** Dentro `Day` facevano traboccare la pila del programma, 16 KB.

## Misure

Copperline, `spiaggia-1` giocata dal pilota: nessun quadro perso.

| Riga più tarda, su 313 | Prima | Dopo |
|---|---|---|
| A1200 di serie, normale e difficile | 248, 260 | 237, 250 |
| 68030, normale e difficile | 61, 61 | 61, 61 |

## Conseguenze

- Vale per buche profonde due caselle, come in tutti i livelli della spiaggia.
- Un disegno nuovo della terra o dei ponti non può usare i colori 1, 6, 10, 11 e 14.
- La pila ha poco margine: le strutture grandi vanno nell'arena.

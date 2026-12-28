# 27. La fisica del core a virgola fissa

## Stato

Accettata.

## Contesto

La sonda dell'[ADR 0026](0026-amiga.md) ha misurato il core in `f32` sull'Amiga 1200 emulato.
L'impronta coincideva al bit, ma l'A1200 di serie, senza FPU, faceva 39 passi al secondo contro
i 60 richiesti, e senza ancora disegnare nulla. Le strade erano tre: virgola fissa nel core per
tutte le piattaforme, solo A1200 con acceleratore, oppure meno operazioni in virgola mobile nei
punti caldi. Si è scelta la prima.

## Decisione

- **`Fixed` è un `i32` con 16 bit dopo la virgola**: l'unità è 1/65 536 di casella. La parte
  intera arriva a ±32 767 caselle, molto più dei livelli. Somme, differenze e confronti sono quelli
  degli interi. Il prodotto passa da un `i64` e arrotonda verso il basso, il quoziente tronca verso
  lo zero. `FixedVec2` è la coppia di coordinate.
- **Tutta la fisica è intera**: posizioni, velocità, parametri (`Tuning`), velocità e misure degli
  animaletti, il tempo della giornata. I parametri si scrivono come frazioni esatte,
  `Fixed::ratio(11, 5)` per 2,2, arrotondate al passo più vicino. Un passo dura 1/60 di
  secondo, quindi `per_tick` divide per 60.
- **I confronti di distanza sono al quadrato**, così non servono radici. La casella di una
  coordinata è uno spostamento di bit (`floor`), e le direzioni sono `i32` (+1 o -1).
- **Lo shell continua a disegnare in `f32`**: converte al confine con `to_vec2` e `to_f32`.
  L'interfaccia per agenti risponde ancora con numeri decimali.
- **Le regole restano le stesse**: i livelli si finiscono tutti, le proprietà casuali tengono e
  ogni test del core passa con le attese scritte in virgola fissa. Dove una misura somma molti
  passi, i test tollerano meno di un millesimo di casella perso negli arrotondamenti.

## Misure

Con la ROM AROS di Copperline 1.4.0, il 28 dicembre 2026, la stessa partita di riferimento:

| Macchina | Impronta | Quadri per 1 200 passi | Passi al secondo | Prima, in `f32` |
|---|---|---|---|---|
| Mac (riferimento) | `e7043148` | — | — | — |
| A1200 con 68030 a 50 MHz | `e7043148` | 25 | 2 400 | 213 |
| A1200 di serie, 68EC020 a 14 MHz | `e7043148` | 118 | 508 | 39 |

Sull'A1200 di serie il core è 13 volte più veloce: più di 8 volte i 60 passi richiesti. Un passo costa
circa un decimo di quadro, e il resto del quadro è libero per la grafica. L'eseguibile della sonda
scende da 28 a 18 KB, perché non porta più la virgola mobile in software.

## Conseguenze

- Un solo core, identico al bit su Mac, web e Amiga: un'impronta diversa è sempre un errore.
- Le velocità per passo perdono meno di un sessantacinquemillesimo di casella: chi corre a 6
  caselle al secondo ne fa 5,9995. Non si vede, ma i test che sommano molti passi ne tengono conto.
- Chi aggiunge una regola usa `Fixed`, non `f32`. Il compilatore lo impone, perché i tipi non si
  mescolano.
- La prossima tappa è la grafica: copper, scorrimento e sprite AGA, con il core così com'è.

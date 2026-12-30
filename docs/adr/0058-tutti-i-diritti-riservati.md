# 58. Tutti i diritti riservati

## Stato

Accettata. Sostituisce la licenza MIT dell'[ADR 0007](0007-licenza-e-distribuzione.md); il resto di
quella decisione vale ancora.

## Contesto

Il repository è pubblico, e il codice, i disegni e i suoni del gioco sono dell'autore, che vuole
decidere chi li riusa.

## Decisione

- Codice e asset del gioco hanno tutti i diritti riservati, come HiraHira: il testo è in `LICENSE`.
- Ciò che viene da altri tiene la sua licenza, scritta in `CREDITS.md`.

## Conseguenze

- Il gioco resta gratuito e il codice si può leggere su GitHub, ma per riusarlo serve un permesso
  scritto.
- Le versioni pubblicate prima di questa decisione restano sotto MIT per chi le ha già prese.
- Le dipendenze devono avere licenze permissive. `cargo deny` lo controlla e salta i crate del gioco,
  che non si pubblicano.

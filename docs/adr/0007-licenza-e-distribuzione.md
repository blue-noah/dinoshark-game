# 7. Licenza e distribuzione

## Stato

Accettata. La licenza è sostituita dall'[ADR 0058](0058-tutti-i-diritti-riservati.md).

## Contesto

Il gioco nasce per una bambina ma viene pubblicato per tutti, come progetto open source.

## Decisione

- Codice e asset disegnati per il gioco sono rilasciati con licenza MIT.
- Asset di terzi solo CC0 o CC-BY, con i crediti in `CREDITS.md` e in una schermata del gioco.
- La versione web è pubblicata su GitHub Pages; i binari per macOS e Linux su GitHub Releases.

## Conseguenze

- Le dipendenze devono avere licenze compatibili con MIT, verificate da `cargo deny` (ADR 0006).
- I binari macOS non firmati mostrano l'avviso di Gatekeeper all'apertura; la firma richiede un account Apple Developer a pagamento.

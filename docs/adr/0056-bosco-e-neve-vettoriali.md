# 56. Bosco e neve ridisegnati dai quadri, caricati con il loro posto

## Stato

Accettata. Sostituisce per bosco e neve i disegni dell'[ADR 0019](0019-ambientazioni.md); estende
l'[ADR 0052](0052-spiaggia-vettoriale-dal-quadro.md) e l'[ADR 0053](0053-terra-vettoriale-e-tramonto.md).

## Contesto

La spiaggia è ridisegnata da un quadro di PixelLab. Bosco e neve erano ancora forme semplici e sfocate.
Adesso ci sono i quadri anche per loro, in `amiga/art/pixellab/forest` e `snow`.

## Decisione

- **Stesso metodo**: `tools/woods_layers.py` scrive i disegni, con gli attrezzi di `tools/beach/kit.py`.
  I soggetti stanno in `tools/woods/`: bosco, neve e le cose in comune, come la casetta.
- **Stessa struttura**: i due posti hanno gli stessi otto piani (`highland` in `parallax.rs`) e la stessa
  radura con laghetto e casetta, visibile all'inizio del livello.
- **Le nuvole sono di tutti**: quelle della spiaggia passano in `art/sky/` e valgono nei tre posti.
  Al tramonto salgono e lasciano libero il sole.
- **Una luce del tramonto propria** (`Layer::evening`): l'arancione moltiplicato per il verde dà oliva, e
  sulla neve sembra sporco. Il bosco va verso il lilla, la neve verso il rosa.
- **Il riflesso del sole c'è solo al mare**: sulla neve finiva sopra gli abeti.
- **Particolari che si muovono** (`ornament.rs`): le pale del mulino girano piano, la finestra della
  casetta si accende al tramonto. Sono attaccati al loro piano, come gli alberi.
- **Lo sfondo si carica con il posto**, insieme alla terra: quello di oggi, e di notte quello di domani.
- **Niente mele sulle querce**: si confondevano con quelle da mangiare. La stella sugli abeti resta.

## Misure

Build web, Chrome su un Mac, primi 16 secondi. Disegni e livelli per iniziare, e quadri oltre 50 ms:

| | Prima | Dopo |
| --- | --- | --- |
| Spiaggia 1 | 7.774 KiB, 6 quadri | 6.544 KiB, 5 quadri |
| Bosco 1 | 7.733 KiB, 6 quadri | 7.136 KiB, 5 quadri |
| Neve 1 | 6.468 KiB, 6 quadri | 5.398 KiB, 5 quadri |

I quadri lenti sono tutti nel primo secondo.

## Conseguenze

- Lo sfondo del posto di domani si scarica durante la notte: con una rete lenta può comparire in ritardo.
- Dove poggiano gli alberi è scritto sia in `tools/woods/` (le ombre) sia in `trees.rs`; lo stesso vale
  per il perno del mulino e la finestra, in `ornament.rs`. Lo script stampa i numeri da copiare.
- L'Amiga ha ancora solo lo sfondo della spiaggia.

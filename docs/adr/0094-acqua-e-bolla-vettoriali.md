# 94. L'acqua nelle buche e una bolla viva, su computer e web

## Stato

Accettata. Porta su computer e web gli [ADR 0061](0061-acqua-nelle-buche-e-gioco-facile.md),
[0065](0065-effetti-della-spiaggia-amiga.md) e [0070](0070-acqua-con-il-copper-amiga.md), che valevano solo per l'Amiga.

## Contesto

Su computer e web le buche erano vuote: dietro si vedeva la sabbia, e chi cadeva scivolava via senza un effetto. La
bolla del salvataggio era un disegno fermo, con il bordo spesso, più stretto del dinoshark: muso e coda
uscivano.

## Decisione

- **Ogni buca è piena d'acqua, in tutti i posti:** il pelo ondeggia su due file, i raggi vanno e vengono, i
  riflessi si accendono a turno. I blu sono quelli dell'Amiga; nel bosco l'acqua è più verde, sulla neve più
  fredda. Prende la luce del momento, come il resto.
- **Nasce con lo scenario e sta dietro alla terra,** che ne copre i lati: le onde scorrono senza tagli.
- **Chi cade alza gli spruzzi e va sott'acqua:** passa dietro alla sponda, dietro a un velo che si fa più scuro, e
  sparisce quando è tutto sotto.
- **La bolla contiene tutto il dinoshark** e lo tiene sollevato da terra. Trema, i colori del sapone le girano
  dentro mentre i riflessi stanno fermi, e alla fine scoppia in goccioline e lo lascia scendere. Dura poco più di
  un secondo, e intanto si gioca già.
- **Chi ricade subito in acqua la fa scoppiare**, e sparisce nello stesso istante. Ce n'è sempre una sola.
- **I disegni li scrive `tools/water_art.py`.**

## Conseguenze

- Una prova prende i punti disegnati di ogni posa e controlla che stiano nel vetro, per tutto il tremolio: una
  posa nuova più grande non passa.
- È solo grafica: il core, e quindi Amiga e MSX, non cambiano.
- L'esempio `screenshot` con `buca` fa cadere il dinoshark, per riguardarlo.

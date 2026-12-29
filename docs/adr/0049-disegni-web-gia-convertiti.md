# 49. Sul web i disegni arrivano già convertiti

## Stato

Accettata. Sul web sostituisce la conversione al caricamento dell'[ADR 0009](0009-disegni-svg.md), che
resta sul desktop.

## Contesto

Nel browser il gioco gira su un filo solo, e convertiva gli SVG mentre si giocava. Con gli 80
fotogrammi degli animaletti ([ADR 0046](0046-animaletti-vettoriali-dagli-sprite.md)) i primi sei
secondi andavano a scatti e i disegni comparivano un po' alla volta. I cibi animati aggiungeranno
altri fotogrammi.

## Decisione

- **La build web converte ogni SVG in PNG**, senza perdita, prima di `trunk`:
  `cargo run -p dinoshark_game --example bake` scrive `target/web-assets`. Nel repository resta solo
  l'SVG.
- **L'elenco è quello del gioco.** `art::all` chiede ogni disegno con le sue impostazioni a una
  funzione: nel gioco lo carica, nella build lo converte. Un disegno nuovo non si può dimenticare.
- **Il codice nomina sempre l'SVG.** `drawing::load` sceglie: SVG sul desktop, PNG sul web.
- **resvg non entra più nel WebAssembly.**

## Misure

Build di release, Chrome su un Mac, server locale, primi 16 secondi della spiaggia:

| | Prima | Dopo |
| --- | --- | --- |
| Ultimo quadro più lungo di 50 ms | a 6,2 s | a 0,6 s |
| Quadri più lunghi di 50 ms | 50 | 5 |
| WebAssembly, compresso | 5,4 MB | 5,0 MB |
| Disegni e livelli per iniziare, trasferiti | circa 0,4 MB | circa 6,4 MB |

## Conseguenze

- Si scarica di più: circa 11 MB per iniziare invece di 6. È il prezzo della fluidità, e con una rete
  lenta i disegni compaiono più tardi. Se pesa, si può provare un formato più compatto.
- Telefoni e reti lente non sono stati misurati.
- `trunk serve` e `trunk build` lanciano la conversione da soli; dura un paio di secondi.

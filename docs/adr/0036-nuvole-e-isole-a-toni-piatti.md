# 36. Le nuvole e le isole dell'Amiga a toni piatti

## Stato

Accettata.

## Contesto

`artgen` riduce lo sfondo dagli SVG del gioco, 15 colori per fascia ([ADR 0034](0034-luce-della-giornata.md)).
Le nuvole e le isole degli SVG hanno sfumature continue e bordi semitrasparenti. Con 15 colori le
sfumature diventavano gradini: le nuvole a striscia finivano con una scala di toni. I bordi
lasciavano aloni di colori intermedi. La [guida alla pixel art](../guida-pixel-art.md) vieta il
banding (sezione 6) e chiede facce piatte, con il confine fra luce e ombra netto.

## Decisione

- **Prima della sovrapposizione**, le nuvole e le isole si riducono a pochi toni piatti, con i
  k-medi (`background::posterize`):

  | Piano | Toni |
  |---|---|
  | nuvole lontane | 3 |
  | isole | 3 |
  | nuvole vicine | 4 |

- **I bordi diventano pieni.** Un punto coperto almeno per metà diventa opaco; gli altri
  spariscono.
- **Il mare, i riflessi, le onde e le dune restano come prima.** Le loro strisce seguono
  l'orizzonte. I riflessi e le onde sono sottili e sparirebbero.

## Conseguenze

- Le nuvole hanno la luce sopra e l'ombra lilla sotto, nette; le strisce non hanno più gradini.
  L'isola è un tono solo, velato dalla distanza.
- I quadri e i tempi dell'Amiga non cambiano: cambiano solo i punti e i colori dello sfondo.

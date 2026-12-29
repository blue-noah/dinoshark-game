# 47. I cibi dell'Amiga da PixelLab, animati sul 68030

## Stato

Accettata. Sostituisce i cibi ridotti dagli SVG dell'[ADR 0035](0035-terra-disegnata-a-mano.md) e il
loro contorno automatico.

## Contesto

Accanto al dinoshark e agli animaletti nuovi ([ADR 0044](0044-animaletti-con-pixellab.md)) i cibi, 24
punti ricavati dagli SVG, erano piccoli, piatti e fermi. Sono ciò che il bambino deve vedere e
desiderare per primo.

## Decisione

- **I 31 cibi si generano da zero con PixelLab**, in una chiamata sola perché abbiano lo stesso
  stile, già nei 15 colori dello scenario. Mora, broccolo, mais, cavolo, albicocca, limone,
  melanzana, banana e cocomero vengono da una seconda chiamata.
- **Ognuno ha il suo movimento**, 8 quadri che si chiudono in cerchio: la fragola è una gelatina, il
  ravanello batte le foglie, il peperone scodinzola, al melograno brillano i semi.
- **Sono grandi una casella**, 32 punti. Gli urti e le regole non cambiano.
- **Un cibo riempie la sua casella**: due parole giuste per riga. Cambiare quadro è scrivere 256
  parole senza cancellare prima, quindi senza sfarfallio.
- **Ogni quadro dello schermo ne muove un gruppo su sei**, solo tra quelli che si vedono: il giro
  dura circa un secondo e cibi vicini non si muovono insieme.
- **Si muovono solo sulla macchina di riferimento** ([ADR 0045](0045-macchina-di-riferimento-68030.md)),
  riconosciuta all'avvio. Altrove resta il primo quadro.

## Misure

Spiaggia 1, in Copperline:

| Macchina | Cibi | Riga più tarda, su 312 | Quadri persi |
| --- | --- | --- | --- |
| 68030 con 4 MB di Fast | animati | 74 | 0 |
| A1200 di serie | fermi | 218 | 0 |
| A1200 di serie, per prova | animati | 312 | 4 |

## Conseguenze

- Sull'A1200 di serie il lavoro peggiore scende dalla riga 287 alla 218: cancellare un cibo mangiato
  non legge più i bitplane.
- Il programma cresce di circa 65 KB; con lo schermo pronto all'A1200 di serie restano 514 KB di Chip.
- Un cibo non può stare accanto al letto, che sporge dalla sua casella: lo controlla un test su tutti
  i livelli.

# 90. Sulla mappa ogni mondo è la casetta di un frutto

## Stato

Accettata

## Contesto

Le isole della mappa (ADR 0020) erano una sola sagoma grigia tinta con il colore del mondo: macchie tutte uguali, lontane dallo stile degli altri disegni. Il colore diceva quale mondo era, ma non che cosa ci si trova. In più la mappa disegnava tutto in riquadri quadrati, e il dinoshark, che è largo una volta e mezza la sua altezza, ci appariva schiacciato.

## Decisione

- **Ogni isola ha la casetta di un frutto del suo colore**: fragola, zucca, ananas, mela verde, mirtillo, uva. Il frutto dice a chi non sa leggere che cosa cresce in quel mondo (ADR 0021), e la porta invita a entrare. L'ultimo mondo è un castello di nuvole sotto l'arcobaleno. Scelte tra le proposte di PixelLab, contro le isole con alberi e piante: da lontano quelle erano quasi tutte verdi.
- **Sono vettoriali, generate da `tools/map_art.py`**, con la terra e l'erba uguali per tutte. Le luci stanno nel disegno, quindi niente tinta né volume calcolato.
- **Le isole sono più grandi**, fino a tre decimi dell'altezza dello schermo, perché un dito piccolo le tocchi bene.
- **Il dinoshark sta sul prato a sinistra della porta**, non più sopra l'isola: coprirebbe la casetta. Ha le sue proporzioni vere.
- **La stellina dei mondi finiti sta accanto alla casetta**, e il sentiero passa un po' sotto la metà dello schermo: su un telefono, più in alto, finirebbero contro il pulsante della mappa.

## Conseguenze

- Un mondo nuovo vuole una casetta nuova: una funzione in `tools/map_art.py` e un nome in `ISLANDS`.
- La mappa c'è solo su computer e web: Amiga e MSX non cambiano.

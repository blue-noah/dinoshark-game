# Guida alla grafica di Dinoshark

Le regole che seguiamo per disegnare la grafica del gioco. Valgono per ogni disegno nuovo e per ogni
ritocco: chi disegna le controlla una per una con la lista della sezione 16 prima di consegnare.

Le regole vengono dalle fonti in fondo, dai tutorial di artisti che fanno giochi. Dove una regola è
nostra, cioè una scelta di questo progetto e non di una fonte, è scritto "(nostra)".

## 1. Ambito

- **Amiga:** pixel art vera, 320 × 256 punti. Qui valgono tutte le sezioni.
- **Gioco nativo:** disegni SVG vettoriali. Valgono i principi che non dipendono dai punti: luce,
  colore, separazione fra primo piano e sfondo, contorni e leggibilità (sezioni 5, 6, 7, 10, 12,
  15).

## 2. Il principio: ogni punto ha un motivo

- **Prima viene la leggibilità, poi la rifinitura.** Un bambino di cinque anni deve capire al primo
  sguardo chi è il dinoshark, cosa si mangia, dove si cammina e cosa è solo sfondo.
- **"La buona pixel art elimina ogni dettaglio inutile"** (Saint11). Si ingrandisce e si esagera
  quello che conta, come occhi e bocca, e si toglie il resto.
- **Ogni punto deve migliorare la lettura.** Se un punto di anti-alias, di dithering o di
  texture fa più male che bene, si toglie (Saint11, Pixel Parmesan).
- **Un disegno ridotto in automatico da un'illustrazione non è pixel art** (nostra). La riduzione è
  solo un punto di partenza: ogni disegno si ripulisce secondo questa guida prima di entrare nel
  gioco.

## 3. Misure e colori dell'Amiga (nostra)

| Cosa | Misura | Colori |
|---|---|---|
| casella | 24 × 24 | i 15 del primo playfield, in comune con tutto il livello |
| dinoshark | 48 × 32, coppia agganciata | 15, in comune con gli animaletti |
| animaletto | 24 × 24, sprite da solo | 3 più il trasparente |
| cibo | 16 × 16, nelle caselle | i 15 del livello |
| fascia dello sfondo | 768 punti, si ripete | 15 per fascia |
| cielo | colore 0, uno per riga | dal copper, a 24 bit |

- La luce del giorno tinge tutto (ADR 0034). I colori si scelgono per mezzogiorno, ma si
  controllano anche al tramonto e di notte.
- Nell'emulatore si guarda sempre con scala intera e punti quadrati, mai sfumati (Saint11: un
  ingrandimento del 107% "rompe i punti ovunque").

## 4. Linee e curve

- **Spessore e collegamenti.** Le linee sono larghe un punto e i tratti si toccano solo in
  diagonale. Una "L" di tre punti in un angolo è un punto doppio: va tolto, come fa
  l'opzione *pixel-perfect* dei programmi di disegno (Lospec, Saint11).
- **Diagonali.** Si fanno con tratti tutti uguali: 1-1-1, 2-2-2, 3-3-3. Un tratto diverso fa una
  gobba (Lospec).
- **Curve.** I tratti crescono o calano con regolarità: lunghi in cima, in fondo e ai lati, corti
  verso le diagonali. 5-2-2-1-1 va bene, 5-2-1-2-1 fa un bozzo (Lospec). Saint11 parla di passi che
  "salgono e poi scendono".
- **Angoli.** Sono l'unico posto dove si rompe la regola, per fare una punta (Lospec).
- **I cerchi del programma sono sbagliati.** I cerchi e le curve si disegnano a mano (Lospec).
- **Jaggies.** Sono i punti o i tratti che rompono la regolarità di una linea. Si tengono solo dove
  l'immagine li chiede (Derek Yu).

## 5. Colore e tavolozze

- **Rampe con cambio di tinta.** Una rampa va dallo scuro al chiaro e cambia anche tinta: le ombre
  sono più fredde e meno sature, le luci più calde (Slynyrd, Saint11). Una rampa che cambia solo
  luminosità è "spenta e fangosa" (Saint11).
  - **Tinta:** fino a 20° di differenza fra due colori vicini; Slynyrd non va oltre.
  - **Saturazione:** massima a metà della rampa. Non arriva mai a 0 né a 100%.
  - **Luminosità:** cresce con regolarità, con passi più piccoli verso il bianco.
- **Gli errori da non fare** (Slynyrd, Saint11):
  - colori molto saturi e molto chiari insieme, che bruciano gli occhi;
  - scuri troppo saturi, che diventano pesanti;
  - grandi zone sature, che stancano. La regola è "zone grandi poco sature, dettagli piccoli saturi".
- **Luce calda, ombre fredde** (Saint11). Al sole della spiaggia le ombre vanno verso il blu e il
  viola, le luci verso il giallo.
- **Ogni colore si deve riconoscere.** Due colori troppo vicini si confondono e si sprecano:
  meglio meno colori, ben distanziati (Derek Yu).
- **Non colorare "per nome".** Una roccia non è grigia e una foglia non è verde brillante: conta
  la luce che c'è (Derek Yu).
- **Prova in grigio.** Senza colore, le forme e le ombre si devono leggere lo stesso (Derek Yu).
- **Rampe in comune** (nostra). Le caselle del livello hanno 15 colori in comune. Si costruiscono
  poche rampe e si riusano: per esempio terra, erba e sabbia, più un contorno scuro e due colori di
  accento. I colori non li sceglie un algoritmo.

## 6. Luce e ombre

- **Una sola luce, dall'alto e un poco davanti, per tutto il gioco** (Derek Yu, Slynyrd). Con la
  luce dall'alto le caselle si possono specchiare a destra e a sinistra (Slynyrd).
- **Si pensa al volume prima dei punti.** Il disegno è creta, non un insieme di linee (Derek Yu).
- **Niente "pillow shading".** È l'ombra che segue il contorno tutt'intorno, come un cuscino: non
  esiste in natura e appiattisce la forma (Derek Yu, Pixel Parmesan, Saint11).
- **Niente banding.** Sono strisce di colore parallele, con i tratti della stessa lunghezza e gli
  estremi allineati: mostrano la griglia. Si variano le lunghezze, oppure si stringe la fascia in
  poco spazio (Pixel Parmesan, Saint11).
- **Facce.** Le facce piatte hanno un colore solo; le rampe vanno sulle forme tonde (Saint11).
- **Il confine fra luce e ombra è netto** (Saint11).
- **Ordine:** prima i colori piatti, poi luce e ombra di ogni forma con pochi colori, poi le ombre
  proiettate, i dettagli e le correzioni. Anti-alias e contorni vengono per ultimi (Saint11).

## 7. Contorni

- **Il contorno serve a staccare l'oggetto** dallo sfondo e dagli altri oggetti, e serve di più
  con pochi colori (Lospec).
- **Deve aumentare il contrasto, mai ridurlo.** Va più scuro sia dell'oggetto sia dello sfondo
  dietro (Lospec).
- **Contorno colorato:** un tono più scuro del colore che circonda, per esempio rosso scuro attorno
  al rosso (Lospec).
- **Contorno selettivo (sel-out):** scuro dalla parte in ombra, più chiaro dalla parte in luce. Si
  usa solo quando segue la forma, non per "scurire gli angoli" (Lospec, Pixel Parmesan).
- **Sfondo che cambia** (spiaggia, tramonto, notte): il contorno esterno resta scuro. Il
  contorno selettivo si usa solo per le linee interne (Lospec). (nostra) Sull'Amiga è la regola per
  tutti gli sprite e per i cibi.
- **Dove un oggetto poggia o tocca qualcosa,** come i piedi sul terreno, il contorno si toglie,
  se no l'oggetto sembra galleggiare (Lospec).
- **Linee interne:**
  - un tono più scuro della zona, spezzate dove serve: l'occhio completa una linea più sottile di
    un punto;
  - si schiariscono verso la fine (Lospec);
  - fra due parti si usa il colore di quella più vicina a chi guarda (Lospec).
- **Sprite piccolissimi:** contano il colore e la forma più del contorno; Mario non ne ha (Derek
  Yu). (nostra) Ai nostri animaletti da 3 colori ne serve uno: il più scuro dei tre fa da contorno.

## 8. Anti-alias

- **Cos'è.** È un colore intermedio messo a mano negli scalini dove due tratti si incontrano (Derek
  Yu, Pixel Parmesan).
- **Lunghezza.** Più lungo è il tratto, più lungo è l'anti-alias, ma sempre più corto del tratto
  (Derek Yu, Saint11).
- **Valore.** Va a metà fra i due colori se la forma copre metà del quadretto, a un quarto se ne
  copre un quarto (Pixel Parmesan).
- **Dove non va:**
  - sugli scalini a 45° di un punto e sulle linee dritte (Saint11);
  - sul bordo esterno degli sprite, quando lo sfondo dietro non si conosce (Derek Yu, Pixel
    Parmesan). (nostra) Sull'Amiga si mette solo dentro gli sprite.
- **Colore.** Non è la media dei due, che viene fangosa: è un colore vicino, tirato verso uno dei
  due (Pixel Parmesan). Si riusa un colore che la tavolozza ha già.
- **Sugli sprite piccoli l'anti-alias diventa rumore.** Prima di metterlo ci si chiede "serve
  davvero?" (Pixel Parmesan).

## 9. Grumi, punti soli e texture

- **Il grumo** (cluster) è un gruppo di punti dello stesso colore che si toccano. Se ne fanno
  pochi, con forme volute (Saint11).
- **Niente punti soli** (orfani): un punto da solo fa rumore. Si unisce a un grumo, o si tiene solo
  se è voluto, come una stella o l'occhio di un teschio (Saint11).
- **Texture.**
  - I grumi principali si toccano per l'angolo, non per il lato: se no si fondono in rumore
    (Slynyrd).
  - Pochi colori: troppi confondono, e i motivi molto contrastati fanno rumore (Slynyrd).
  - Due texture fitte una accanto all'altra stancano: "lo spazio vuoto è tuo amico" (Slynyrd).

## 10. Primo piano e sfondo

- **Prima chi gioca, poi dove si gioca, infine il paesaggio** (nostra). Personaggi e cibi hanno il
  contrasto più forte e i contorni scuri. Le piattaforme sono decise ma più calme. Lo sfondo ha
  poco contrasto, poca saturazione e va verso il colore dell'orizzonte.
- **Lo sfondo non deve togliere leggibilità al primo piano** (Slynyrd). Su ciò che si tocca niente
  sbavature: è lo sfondo che può sciogliersi nel cielo, come le nuvole (Slynyrd).
- **Pochi piani semplici** danno più profondità di uno o due piani pieni di dettagli (Slynyrd).
  Shadow of the Beast ha 11 strisce semplici (Codetapper).
- **Prova:** in grigio, e strizzando gli occhi, il dinoshark, i cibi e il bordo delle piattaforme
  devono staccarsi da soli (nostra).

## 11. Caselle

1. **Blocchi di colore.** Si mettono le zone grandi e l'orientamento. Il bordo superiore di una
   casella di terreno si piega verso lo sfondo, come visto un po' dall'alto: è "decisivo per la
   profondità" (Slynyrd).
2. **Grumi.** Si fondono nelle zone per suggerire la texture e i passaggi di colore.
3. **Dettagli.** Luci, ombre più spinte, grumi più descrittivi. Si lascia qualche grumo grosso: il
   troppo dettaglio sembra sfocato o rumoroso (Slynyrd).

Poi:

- **Erba sopra il bordo.** Un terreno piatto in cima sembra tagliato con l'accetta. Ciuffi d'erba
  e piante sporgono sopra la casella. Sono decorazione: chi gioca ci passa davanti, e la collisione
  resta quella della casella (Slynyrd).
- **Le piattaforme si appoggiano** a un sostegno visibile, disegnato appena dietro (Slynyrd).
  Questo per noi è ancora da decidere.
- **Equilibrio:**
  - nessuna zona deve dominare, o il motivo si nota;
  - i grumi passano oltre i bordi e girano intorno alla casella, per nascondere le cuciture
    (Slynyrd).
- **Varianti.** Una casella che si ripete in fila ha almeno una variante (Slynyrd).

## 12. Sprite

1. **Schizzo grossolano.** Sugli sprite piccoli si fa con forme colorate, non con linee (Derek Yu).
2. **Pulizia** delle linee: un punto di spessore, senza jaggies.
3. **Colori piatti.**
4. **Ombre,** con la luce dall'alto e un poco davanti: l'ombra va sotto e dietro.
5. **Anti-alias** di ogni tono nuovo, solo dentro.
6. **Contorno,** esterno scuro e interno selettivo.
7. **Luci e dettagli,** per ultimi.
8. **Verifica:** si specchia il disegno e lo si guarda in grigio. Si guarda a 1× e a 3×.

Regole:

- **Forme piene.** Niente parti larghe un punto, come braccia o gambe: non si possono ombreggiare.
  Le forme hanno volume (Derek Yu).
- **La silhouette, riempita di un colore solo, deve dire chi è il personaggio** (nostra).
- **Si esagera ciò che dà carattere:** occhi grandi e regolari, bocca visibile (Saint11, Derek Yu).
  Niente disegni rigidi come cartone (Derek Yu).

## 13. Animazione

- **Squash and stretch,** a volume costante (Saint11):
  - ci si schiaccia prima del salto (anticipazione) e all'atterraggio, di più;
  - ci si allunga nel primo quadro del salto e nell'ultimo della caduta.
- **Tenute.** Un quadro che dura più degli altri dà peso, per esempio in cima al salto (Saint11).
- **Sub-pixel.** Su sprite piccoli un movimento di meno di un punto si fa con l'anti-alias che
  cambia da un quadro all'altro (Pixel Parmesan).

## 14. Amiga

- **Il copper moltiplica i colori.** Cambiare la tavolozza a fasce di righe costa quasi niente al
  processore (Amiga Graphics Archive):
  - Bio Challenge cambia i 16 colori ogni 20 righe e arriva a circa 70 colori;
  - Z-Out dà 16 colori a testa a cielo, orizzonte e acqua.

  Noi lo facciamo con cielo e fasce dello sfondo.
- **Il colore 0 è il cielo di tutti.** Shadow of the Beast e Agony lo cambiano riga per riga, e gli
  sprite ci stanno sopra (Codetapper).
- **Dual playfield con piani semplici.** Shadow of the Beast fa sfondo e primo piano con 3
  bitplane a testa, cioè 7 colori ciascuno (Codetapper). Pochi colori bastano, se il disegno è
  pensato per loro.
- **Il dithering in verticale non serve:** il copper fa sfumature a 24 bit riga per riga. Si usa
  il dithering in orizzontale, con parsimonia, sui grandi passaggi di una fascia, come mare e
  sabbia, e come texture ruvida, come la terra (Derek Yu). Mai sugli sprite.
- **La riduzione automatica è un punto di partenza** (nostra). `artgen` ricava i disegni dagli SVG;
  poi i colori si portano sulle rampe della tavolozza e i disegni si ripuliscono con le sezioni
  4–12.

## 15. Gioco nativo (SVG)

- Una luce sola, dall'alto, per ombre e riflessi (sezione 6).
- Lo sfondo a basso contrasto e velato dall'orizzonte; personaggi e cibi con il contrasto più forte
  (sezione 10).
- Contorni della stessa larghezza e dello stesso colore scuro, tinto, su tutti i personaggi e i cibi
  (sezione 7).
- Le caselle di terreno hanno erba che sporge e varianti, come in pixel art (sezione 11).

## 16. Lista di controllo

Prima di consegnare un disegno:

- [ ] Si legge a 1× e da lontano: chi è, cosa fa, cosa si tocca.
- [ ] In grigio, le forme e il primo piano si staccano.
- [ ] Linee di un punto, senza punti doppi; diagonali e curve con tratti regolari.
- [ ] Niente punti soli, se non voluti.
- [ ] Niente pillow shading né banding; una luce sola, dall'alto.
- [ ] Contorni più scuri dell'oggetto e dello sfondo; tolti dove l'oggetto poggia.
- [ ] Anti-alias solo dentro e solo dove serve.
- [ ] Colori presi dalle rampe della tavolozza, ognuno riconoscibile.
- [ ] Caselle: niente cuciture, nessuna zona dominante, erba che sporge.
- [ ] Guardato al mattino, a mezzogiorno, al tramonto e di notte.
- [ ] Controlli automatici di `artgen` passati, quando ci sono.

## Fonti

- Lospec (skeddles), [Pixel Art Outlines](https://lospec.com/articles/pixel-art-outlines) e
  [Part 2: Using Color](https://lospec.com/articles/pixel-art-outlines-part-2-using-color).
- Pixel Parmesan, [Anti-Aliasing Fundamentals for Pixel Artists](https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists).
- Derek Yu, [Pixel Art Tutorial: Basics](https://www.derekyu.com/makegames/pixelart.html) e
  [Common Mistakes](https://www.derekyu.com/makegames/pixelart2.html).
- Raymond Schlitter (Slynyrd), [Pixelblog 1: Color Palettes](https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes)
  e [Pixelblog 28: Side View Tiles](https://www.slynyrd.com/blog/2020/5/21/pixelblog-28-side-view-tiles).
- Pedro Medeiros (Saint11), [Pixel art articles](https://saint11.art/pixel_articles), parti 1–6.
- Amiga Graphics Archive, [Copper](https://amiga.lychesis.net/special/Copper.html).
- Codetapper, [Shadow of the Beast](https://codetapper.com/amiga/sprite-tricks/shadow-of-the-beast/)
  e [Agony](https://codetapper.com/amiga/sprite-tricks/agony/).

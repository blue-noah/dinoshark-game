# 45. Amiga: si punta al 68030 con 4 MB di Fast, e si degrada fino all'A1200 di serie

## Stato

Accettata. Precisa l'[ADR 0026](0026-amiga.md): cambia la macchina a cui si
punta, non quella su cui il gioco deve funzionare.

## Contesto

Finora ogni disegno doveva bastare all'A1200 di serie: 68EC020 a 14 MHz e 2 MB di Chip, dove codice,
dati e video dividono memoria e bus. Vogliamo animazioni più ricche, a cominciare dalla frutta, senza
lasciare a piedi chi ha la macchina di serie.

Con gli animaletti nuovi la Chip era finita. Misurata con `AvailMem` sull'A1200 di serie:

| Che cosa | KB |
| --- | --- |
| Programma: codice e disegni | 467 |
| Heap riservato, di cui usati 21 | 512 |
| Bitplane del livello | 342 |
| Bitplane dello sfondo | 152 |
| Serie degli sprite, con tre copie di ogni quadro | 413 |

Il resto è del sistema. Con l'acceleratore programma e heap vanno in Fast, e il problema non c'è.

## Decisione

- **La macchina di riferimento** è un A1200 con 68030, senza FPU, e **almeno 4 MB di Fast RAM**. Il
  gioco si disegna e si prova prima lì: è `amiga/a1200.toml`, con i 4 MB minimi.
- **La macchina minima resta l'A1200 di serie.** Il gioco parte, si finisce e non perde quadri.
- **Si degrada solo l'abbellimento.** Livelli, regole, urti, velocità e comandi sono identici.
- **Decide il programma all'avvio**, dal processore e dalla Fast libera; nessuna scelta da fare per
  chi gioca. Se manca una delle due cose vale la versione di serie.

| | 68030 e almeno 4 MB di Fast | Tutto il resto, fino all'A1200 di serie |
| --- | --- | --- |
| Dinoshark e animaletti | animati | animati |
| Sfondo a fasce e luce del giorno | sì | sì |
| Frutta | animata | ferma |

- **Una novità grafica entra nella colonna di destra solo se una misura dice che ci sta**: riga più
  tarda sotto 312 e memoria Chip che basta. Altrimenti resta a sinistra.
- **L'heap scende da 512 a 128 KB**, sei volte l'uso misurato.

## Conseguenze

- Ogni PR che tocca la grafica dell'Amiga si misura su tutte e due le macchine.
- `make play` apre la macchina di riferimento, `make play-stock` quella di serie.
- Sull'A1200 di serie, con lo schermo pronto, restano 579 KB di Chip: prima dell'heap ridotto 201.
- Il programma scrive, alla fine, l'heap usato e la Chip rimasta.
- La frutta animata non c'è ancora: arriva con il riconoscimento della macchina.

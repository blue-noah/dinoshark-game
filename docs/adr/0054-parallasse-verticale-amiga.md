# 54. Un po' di parallasse verticale sull'Amiga

## Stato

Accettata. Porta sull'Amiga l'[ADR 0013](0013-parallasse-verticale.md) ed estende le fasce
dell'[ADR 0033](0033-sfondo-a-fasce.md) e dell'[ADR 0050](0050-spiaggia-con-pixellab.md).

## Contesto

Sull'Amiga lo schermo saliva solo quando la testa del dinoshark arrivava in cima, e lo sfondo restava
fermo in verticale. I livelli sono alti 288 righe e lo schermo 256: può salire di 32 righe.

## Decisione

- **Lo schermo segue i salti con dolcezza:** sale di una riga ogni quattro della testa del dinoshark,
  da quando supera la riga 128. A terra è fermo. La testa resta comunque 16 punti sotto il bordo alto,
  finché il livello lo permette.
- **Le fasce scendono ognuna della sua quota**, quando lo schermo sale:

  | Fascia | Del terreno | Al più |
  | --- | --- | --- |
  | nuvole | 1/8 | 4 righe |
  | colline e mare | 1/4 | 8 righe |
  | dune | 1/2 | 16 righe |

  Colline e mare scendono insieme, come nell'ADR 0013, così l'orizzonte non si apre. Il cielo del
  copper resta fermo.
- **La lista del copper non si ricostruisce.** Nelle righe in cui una fascia può cominciare ci sono due
  posti: nella riga giusta cambiano `BPL2MOD` e `BPLCON1`, nelle altre scrivono in un registro che non
  fa niente (`$1FE`). Quando la fascia si sposta si riscrivono solo le righe attraversate, sotto lo
  schermo. I colori della fascia dopo si caricano finita la finestra.
- **Lo sfondo ha 272 righe.** Ogni fascia ha in fondo le righe che scopre quando quella sotto scende di
  più: le dune scoprono altre 8 righe di mare.

## Misure

Spiaggia 1 in Copperline, la giornata intera del pilota:

| Macchina | Riga più tarda, su 313 | Prima | Quadri persi |
| --- | --- | --- | --- |
| 68030 con 4 MB di Fast | 73 | 73 | 0 |
| A1200 di serie | 244 | 239 | 0 |

Servono circa 8 KB di Chip in più per i bitplane dello sfondo e 4 KB nel programma.

## Conseguenze

- I salti e le piattaforme si sentono anche nello sfondo, su tutte e due le macchine.
- Nessuna fascia può scendere meno di quella sopra: un test lo controlla.
- Saltando dalla piattaforma più alta il dinoshark esce ancora per un attimo dall'alto, come prima: il
  livello finisce lì.

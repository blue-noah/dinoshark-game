# 43. Il dinoshark del gioco ridisegnato dallo sprite

## Stato

Accettata. Aggiorna i fotogrammi dell'[ADR 0011](0011-animazioni.md).

## Contesto

Il dinoshark dell'Amiga ([ADR 0042](0042-dinoshark-con-pixellab.md)) ha una sagoma e
un'espressione molto migliori del disegno a ellissi del gioco desktop e web. Lo stesso personaggio
deve stare in tutte le versioni, ma uno schermo moderno può mostrare molto più di 15 colori.

## Decisione

- **Il vettoriale ricalca lo sprite**: un punto sono 4 unità, quindi un fotogramma passa da
  170,67 × 128 a 192 × 128 unità, con i piedi al centro. Lo genera ancora
  `tools/dinoshark_frames.py`, insieme a palpebra, bocca, cuffia e icona.
- **I dettagli in più**: sfumature sulla pelle, dorso a due toni con le macchie, pinna con i raggi,
  iride e riflessi, luce sul bordo, ombra sotto la pancia, unghie, denti e lingua. Sono solo
  tracciati e sfumature, senza filtri: un fotogramma si converte in circa 3 ms su un Mac.
- **Le luci sono nel disegno**, quindi il dinoshark non usa il volume calcolato dell'ADR 0018.
- **La camminata ha otto fotogrammi**, come sull'Amiga, sulla stessa strada.
- **Nel salto si inclina tutto il corpo** nel gioco, non nel disegno: occhio, bocca e cresta, che
  sono pezzi a parte, restano al loro posto.
- **La cresta** ha due placche dietro la pinna e quattro sulla testa, a posti fissi scritti sia nel
  gioco sia nello script dell'icona.

## Conseguenze

- Il personaggio è lo stesso su desktop, web e Amiga.
- Il disegno è più largo, ma il corpo che urta non cambia: contro un muro il muso sporge di più.
- Quattro fotogrammi in più e immagini più larghe: circa 2 MiB di memoria grafica in più.

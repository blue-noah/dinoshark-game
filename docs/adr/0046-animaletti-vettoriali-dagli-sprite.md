# 46. Gli animaletti del gioco ridisegnati dagli sprite

## Stato

Accettata. Aggiorna l'aspetto e i movimenti degli animaletti dell'[ADR 0017](0017-animaletti-demoniaci.md).

## Contesto

Gli animaletti dell'Amiga ([ADR 0044](0044-animaletti-con-pixellab.md)) hanno otto fotogrammi e
forme diverse da normali e da demoniaci. Quelli del gioco desktop e web erano dieci disegni fermi,
più semplici del dinoshark ridisegnato ([ADR 0043](0043-dinoshark-vettoriale-dallo-sprite.md)).

## Decisione

- **Stesso metodo del dinoshark**: `tools/critter_frames.py` scrive gli SVG partendo dalle forme
  degli sprite, un punto sono 4 unità. Un fotogramma è 192 × 160 unità, cioè 1,5 × 1,25 caselle, con
  i piedi al centro del bordo in basso. Ogni specie ha il suo file in `tools/critters/`.
- **Otto fotogrammi per aspetto**, con parti che si muovono: chele e zampe, passi, sciarpa, collo
  della lumaca, ali e coda. Chi cammina cambia fotogramma con la strada fatta, chi vola con il tempo.
- **Le luci sono nel disegno**, quindi niente volume calcolato dell'ADR 0018.
- **I movimenti del gioco si fanno da parte**: i demoniaci ondeggiano meno, e i normali camminano e
  ogni tanto fanno un saltello invece di rimbalzare di continuo.
- **Si caricano solo le specie del livello.** Un fotogramma occupa 480 KiB di memoria grafica: tutti e
  ottanta sarebbero 37,5 MiB. Di notte si aggiungono le specie del livello di domani, così al risveglio
  sono pronte; al mattino quelle di ieri si lasciano andare.

## Conseguenze

- Gli animaletti sono gli stessi su desktop, web e Amiga.
- Memoria grafica: 7,5 MiB per specie, al massimo 22,5 MiB di giorno e 30 MiB di notte, contro i
  2,5 MiB dei dieci disegni fermi.
- Il corpo che urta non cambia: il disegno è più largo e può sovrapporsi un po' al dinoshark.
- Se dalla mappa si sceglie un mondo con altre specie, gli animaletti nuovi possono comparire con un
  attimo di ritardo.

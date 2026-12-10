# 17. Animaletti demoniaci e testate

## Stato

Accettata

## Contesto

Il gioco ha bisogno di qualcuno da incontrare sulla spiaggia, ma è per una bambina di cinque anni: niente vite da perdere, niente paura. Dare una testata a una piattaforma da sotto deve anche sentirsi.

## Decisione

- **Animaletti da spiaggia** (granchio `G`, lumaca `L` nei livelli) resi dispettosi da un potere demoniaco: viola, cornini, occhi rossi. Vanno avanti e indietro sulla loro piattaforma e non cadono mai. I **demonietti** (`D`) sono diavoletti che volano intorno a casa loro.
- **Si salvano, non si sconfiggono.** Tornano normali se il dinoshark gli salta sopra, e lui rimbalza come in un salto, o se dà una testata alla piattaforma su cui camminano. Da normali saltellano contenti e sono solidi: ci si rimbalza sopra piano e di lato si spingono, finché un muro o un bordo non li ferma. Un demonietto salvato diventa un angioletto e vola in cielo, senza più toccare nessuno.
- **Toccarli di lato non fa male:** il dinoshark viene spinto via con un saltello, per un attimo non risponde ai comandi e poi lampeggia finché non può essere spinto di nuovo.
- **Una testata fa tremare tutta la piattaforma**, con i cibi appoggiati sopra. Il core segnala la casella colpita; la piattaforma è l'insieme delle caselle solide collegate.
- Regole nel core, con eventi nuovi (`Bumped`, `Purified`, `Bounced`, `Pushed`) che lo shell trasforma in effetti e l'interfaccia per agenti riporta.

## Conseguenze

- Due modi di salvare un animaletto, entrambi già noti dai platform: saltare sopra e colpire da sotto.
- Nessuna punizione: l'unico costo di un errore è qualche passo indietro.

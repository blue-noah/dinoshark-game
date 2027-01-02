# Architecture Decision Records

| # | Decisione |
| --- | --- |
| [0001](0001-rust-bevy-webassembly.md) | Rust, Bevy e WebAssembly |
| [0002](0002-functional-core-imperative-shell.md) | Functional core, imperative shell |
| [0003](0003-simulazione-deterministica.md) | Simulazione deterministica a passo fisso |
| [0004](0004-controller-cinematico.md) | Controller cinematico su griglia |
| [0005](0005-contenuti-guidati-dai-dati.md) | Contenuti guidati dai dati |
| [0006](0006-test-e-quality-gate.md) | Strategia di test e quality gate |
| [0007](0007-licenza-e-distribuzione.md) | Licenza e distribuzione |
| [0008](0008-interfaccia-per-agenti.md) | Interfaccia per agenti |
| [0009](0009-disegni-svg.md) | Disegni SVG convertiti al caricamento |
| [0010](0010-luce-e-parallasse.md) | La luce segue la strada, lo sfondo è a piani |
| [0011](0011-animazioni.md) | Animazioni a fotogrammi |
| [0012](0012-ponti-arcobaleno.md) | Ponti arcobaleno attraversabili da sotto |
| [0013](0013-parallasse-verticale.md) | Parallasse anche in verticale |
| [0014](0014-app-web.md) | App web con trunk, PWA su GitHub Pages |
| [0015](0015-comandi-touch.md) | Comandi touch a zone (sostituita) |
| [0016](0016-levetta-touch.md) | Levetta mobile e pulsante del salto |
| [0017](0017-animaletti-demoniaci.md) | Animaletti demoniaci e testate |
| [0018](0018-volume-e-scenario.md) | Volume, cornice e scenario vivo |
| [0019](0019-ambientazioni.md) | Ambientazioni a turno |
| [0020](0020-salvataggio-e-mappa.md) | Salvataggio dei progressi e mappa dei mondi |
| [0021](0021-un-colore-per-mondo.md) | Un colore per mondo |
| [0022](0022-suoni-sintetizzati.md) | Suoni sintetizzati |
| [0023](0023-cinque-livelli-per-posto.md) | Cinque livelli per posto |
| [0024](0024-gioco-web-piu-leggero.md) | Un gioco web più leggero |
| [0025](0025-cloudflare.md) | Anche su Cloudflare |
| [0026](0026-amiga.md) | Amiga 1200: il core in Rust così com'è, misurato da una sonda |
| [0027](0027-virgola-fissa.md) | La fisica del core a virgola fissa |
| [0028](0028-prima-immagine-amiga.md) | La prima immagine sull'Amiga: copper, bitplane e sprite |
| [0029](0029-sprite-dagli-svg.md) | Gli sprite dell'Amiga ridotti dagli SVG del gioco |
| [0030](0030-scenario-dagli-svg.md) | Le caselle e i cibi dell'Amiga dagli SVG del gioco, in 64 colori |
| [0031](0031-giocare-sull-amiga.md) | Giocare sull'Amiga: il joystick nella porta 2 |
| [0032](0032-pixel-art-24-punti.md) | La pixel art dell'Amiga: 24 punti per casella, sprite larghi 32 |
| [0033](0033-sfondo-a-fasce.md) | Lo sfondo dell'Amiga: due playfield e fasce che scorrono |
| [0034](0034-luce-della-giornata.md) | La luce della giornata sull'Amiga e una tavolozza per fascia |
| [0035](0035-terra-disegnata-a-mano.md) | La terra dell'Amiga disegnata a mano, con una tavolozza scelta a mano |
| [0036](0036-nuvole-e-isole-a-toni-piatti.md) | Le nuvole e le isole dell'Amiga a toni piatti |
| [0037](0037-animaletti-disegnati-a-mano.md) | Gli animaletti dell'Amiga disegnati a mano |
| [0038](0038-dinoshark-disegnato-a-mano.md) | Il dinoshark dell'Amiga disegnato a mano |
| [0039](0039-caselle-da-32-con-sunny-land.md) | Le caselle dell'Amiga da 32 punti, con la terra di Sunny Land |
| [0040](0040-sprite-larghi-64.md) | Gli sprite dell'Amiga larghi 64 punti |
| [0041](0041-animaletti-di-sunny-land.md) | Gli animaletti dell'Amiga da Sunny Land, in coppie di sprite agganciati |
| [0042](0042-dinoshark-con-pixellab.md) | Il dinoshark dell'Amiga da PixelLab |
| [0043](0043-dinoshark-vettoriale-dallo-sprite.md) | Il dinoshark del gioco ridisegnato dallo sprite |
| [0044](0044-animaletti-con-pixellab.md) | Gli animaletti dell'Amiga da PixelLab, una copia sola in Chip |
| [0045](0045-macchina-di-riferimento-68030.md) | Amiga: si punta al 68030 con 4 MB di Fast, e si degrada fino all'A1200 di serie |
| [0046](0046-animaletti-vettoriali-dagli-sprite.md) | Gli animaletti del gioco ridisegnati dagli sprite |
| [0047](0047-cibi-animati-con-pixellab.md) | I cibi dell'Amiga da PixelLab, animati sul 68030 |
| [0048](0048-letto-animato.md) | Il letto animato, da PixelLab e poi in vettoriale |
| [0049](0049-disegni-web-gia-convertiti.md) | Sul web i disegni arrivano già convertiti |
| [0050](0050-spiaggia-con-pixellab.md) | Lo sfondo della spiaggia dell'Amiga da PixelLab |
| [0051](0051-cibi-vettoriali-animati.md) | I cibi del gioco ridisegnati dagli sprite, animati |
| [0052](0052-spiaggia-vettoriale-dal-quadro.md) | Lo sfondo della spiaggia ridisegnato dal quadro, in vettoriale |
| [0053](0053-terra-vettoriale-e-tramonto.md) | La terra ridisegnata da Sunny Land, e il mare al tramonto |
| [0054](0054-parallasse-verticale-amiga.md) | Un po' di parallasse verticale sull'Amiga |
| [0055](0055-riepilogo-della-sera.md) | Il riepilogo della sera e i conti che restano |
| [0056](0056-bosco-e-neve-vettoriali.md) | Bosco e neve ridisegnati dai quadri, caricati con il loro posto |
| [0057](0057-riepilogo-della-sera-amiga.md) | Il riepilogo della sera sull'Amiga, e i conti su disco |
| [0058](0058-tutti-i-diritti-riservati.md) | Tutti i diritti riservati |
| [0059](0059-impronte-e-regole-di-sicurezza.md) | Impronte nei nomi di disegni e livelli, e regole di sicurezza della pagina |
| [0060](0060-cielo-sopra-le-piattaforme-amiga.md) | Il cielo sopra le piattaforme più alte dell'Amiga |
| [0061](0061-acqua-nelle-buche-e-gioco-facile.md) | L'acqua nelle buche dell'Amiga, e i ponti per il gioco più facile |
| [0062](0062-schermata-iniziale-e-difficolta.md) | La schermata iniziale, la difficoltà e l'interruttore del suono |
| [0063](0063-schermata-iniziale-amiga.md) | La schermata iniziale dell'Amiga: 256 colori, e il copper per averne di più |
| [0064](0064-audio-amiga.md) | Musica e suoni sull'Amiga: una sola onda, suonata dal vivo da Paula |
| [0065](0065-effetti-della-spiaggia-amiga.md) | Gli effetti della spiaggia sull'Amiga: mangiare, cadere in acqua, andare a letto |
| [0066](0066-dati-dal-disco-amiga.md) | Sull'Amiga si legge dal disco quello che serve, quando serve |
| [0067](0067-statistiche-anonime.md) | Statistiche anonime: quante visite, e quanto durano |
| [0068](0068-movimento-regolare-amiga.md) | Sull'Amiga il movimento è regolare, a quarti di punto |
| [0069](0069-contrasto-locale-amiga.md) | Sull'Amiga un filo di contrasto stacca i piani |
| [0070](0070-acqua-con-il-copper-amiga.md) | L'acqua delle buche dell'Amiga la colora il copper |
| [0071](0071-sole-luna-stelle-amiga.md) | Sole, luna e stelle nello sfondo dell'Amiga |
| [0072](0072-quadro-intero-amiga.md) | Su Amiga ogni quadro si mostra tutto insieme |
| [0073](0073-stack-e-animaletti-amiga.md) | Su Amiga lo stack è nostro e si vedono gli animaletti più vicini |
| [0074](0074-impostazioni-amiga.md) | Su Amiga una pagina di impostazioni dice che cosa si muove e quanto costa |
| [0075](0075-riflesso-sul-mare-amiga.md) | Il riflesso del sole e della luna sul mare, su Amiga |
| [0076](0076-msx2-con-il-v9968.md) | Dinoshark per MSX2++, con il V9968 e il core in Rust |
| [0077](0077-colori-del-v9968.md) | Più colori su MSX2++: toni sfumati al posto delle tinte piatte |
| [0078](0078-dithering-e-copper-su-amiga.md) | Toni sfumati su Amiga: dithering nello sfondo, copper nella terra |
| [0079](0079-toni-dei-personaggi-msx.md) | Su MSX2++ i personaggi e i cibi hanno più toni |
| [0080](0080-ponte-arcobaleno-da-pixellab.md) | Il ponte arcobaleno e le nuvolette ridisegnati, da PixelLab |
| [0081](0081-amiga-e-msx-nel-browser.md) | Le versioni per Amiga e MSX si giocano nel browser, con emulatori già pronti |
| [0082](0082-riva-sfumata.md) | La riva della spiaggia è un passaggio, non un contorno |
| [0083](0083-lavoro-a-turno-amiga.md) | Sull'A1200 di serie i lavori pesanti vanno a turno |
| [0084](0084-sole-che-sorride.md) | Il sole sorride, e il cielo cambia luce tutto insieme |
| [0085](0085-luna-ed-effetti-da-pixellab.md) | La luna dorme, e gli effetti vengono da PixelLab |
| [0086](0086-cielo-che-vive.md) | Il sole gira e fa l'occhiolino, la luna respira |
| [0087](0087-musica-del-giorno.md) | La musica del giorno, in sottofondo, e i suoni che la coprono |
| [0088](0088-terra-dagli-angoli-tondi.md) | La terra dagli angoli tondi, con qualcosa di sepolto |
| [0089](0089-riepilogo-della-sera-ridisegnato.md) | Il riepilogo della sera nello stile degli altri disegni |
| [0090](0090-isole-con-le-casette.md) | Sulla mappa ogni mondo è la casetta di un frutto |
| [0091](0091-orizzonte-con-il-vulcano.md) | Un orizzonte di isole vere, con il vulcano, su Amiga e MSX |
| [0092](0092-esc-torna-al-titolo.md) | I tasti in una tabella sola; Esc torna alla schermata iniziale, Q esce dopo una domanda |
| [0093](0093-partenza-tranquilla.md) | Una zona tranquilla alla partenza |
| [0094](0094-acqua-e-bolla-vettoriali.md) | L'acqua nelle buche e una bolla viva, su computer e web |
| [0095](0095-sfondo-vivo-a-pezzi.md) | Alberi, erba e fumo a pezzi: nello sfondo si muovono rami e foglie, e il vento passa |
| [0096](0096-posti-su-amiga.md) | Spiaggia e bosco su Amiga: il posto cambia di notte, dal dischetto |
| [0097](0097-due-animaletti-per-sprite.md) | Su Amiga due animaletti con gli stessi sprite, uno più in alto e uno più in basso |
| [0098](0098-dati-compressi-su-amiga.md) | Su Amiga i dati sul dischetto sono compressi, e si scompattano al loro posto |
| [0099](0099-bosco-su-msx.md) | Il bosco su MSX: ogni posto ha la sua VRAM, e la ROM è di 1 MB |
| [0100](0100-la-giornata-aspetta-i-disegni.md) | La giornata comincia quando i suoi disegni sono arrivati tutti |

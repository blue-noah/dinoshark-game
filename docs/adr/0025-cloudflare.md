# 25. Anche su Cloudflare

## Stato

Accettata. Dal 29 dicembre 2026 il gioco è un Worker invece di un progetto Pages, come gli altri siti di keepcalm.fun. Dal 31 dicembre 2026 il gioco sta sotto `/play/`, e la radice è del sito.

## Contesto

Il gioco web è su GitHub Pages, che comprime solo in gzip e non lascia scegliere le intestazioni HTTP: il wasm si scarica con `max-age=600` e va ricontrollato ogni dieci minuti. Il dominio keepcalm.fun è già su Cloudflare, e gli altri siti sono passati da Pages a Workers, dove Cloudflare mette le novità.

## Decisione

- **La stessa build va anche su Cloudflare Workers**, all'indirizzo `dinoshark.keepcalm.fun/play/`. Il workflow `pages` costruisce una volta e pubblica su entrambi: GitHub Pages resta com'è.
- **Il Worker, `web/cloudflare/`, serve solo file.** Il suo codice gira per i percorsi che non esistono: risponde 404 con `no-store`, così un file chiesto mentre una versione nuova si diffonde non resta "inesistente" nel browser. Nessun registro.
- **Il dominio è un custom domain di questo Worker,** che ne tiene il record DNS e il certificato. Una route porta qui `/play/*`. Alla radice c'è il sito, il Worker `dinoshark-site` del repo `blue-noah/dinoshark-site`, che passa davanti al custom domain con la route `/*`. Finché il sito non c'è, o se si toglie, la radice porta al gioco.
- **Si pubblica con `cf`,** lo strumento che Cloudflare ora consiglia al posto di Wrangler. Il suo plugin per Vite copia la build così com'è accanto al Worker, poi `cf deploy --prebuilt` la pubblica. Le versioni stanno in `web/cloudflare/package-lock.json`.
- **I file stanno in una cartella `play`,** perché Cloudflare li cerca con il percorso intero.
- Il job di Cloudflare parte solo se il repo ha la variabile `CLOUDFLARE_ACCOUNT_ID` e il segreto `CLOUDFLARE_API_TOKEN`, un token dell'account che vale solo per questo sito: Individual Workers Editor sul Worker `dinoshark` e Workers Routes Write sulla zona keepcalm.fun. Scade a dicembre 2027. Non può creare un Worker nuovo: la prima pubblicazione di un altro Worker si fa con l'accesso del proprietario.
- **`web/_headers`** rende immutabili i file con l'impronta nel nome, fa ricontrollare pagina e service worker a ogni avvio e aggiunge le due intestazioni di sicurezza che Pages metteva da sé. Cloudflare comprime in brotli da sé.
- I percorsi sono relativi (ADR 0014): la stessa build funziona sotto `/dinoshark-game/` e alla radice di un sottodominio.
- **Per i motori di ricerca vale `dinoshark.keepcalm.fun/play/`:** la pagina lo dichiara come indirizzo canonico, anche nella copia su GitHub Pages. `robots.txt` e `sitemap.xml` stanno alla radice, quindi sono del sito.

## Conseguenze

- Cloudflare accetta file fino a 25 MiB: il wasm, con i suoni, ne pesa circa 18 (ADR 0024). Se si avvicina al limite va ridotto prima.
- Il salvataggio vive nel browser per indirizzo: chi passa da GitHub Pages a keepcalm.fun riparte da capo. Vale anche per un eventuale trasloco su un altro dominio, che richiede anche di cambiare l'indirizzo in `web/index.html`, `web/stats.js` e `web/cloudflare/`. Il passaggio a `/play/` non cambia dominio: i progressi restano.

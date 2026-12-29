# 25. Anche su Cloudflare Pages

## Stato

Accettata

## Contesto

Il gioco web è su GitHub Pages, che comprime solo in gzip e non lascia scegliere le intestazioni HTTP: il wasm si scarica con `max-age=600` e va ricontrollato ogni dieci minuti. Il dominio keepcalm.fun è già su Cloudflare.

## Decisione

- **La stessa build va anche su Cloudflare Pages**, progetto `dinoshark`, all'indirizzo `dinoshark.keepcalm.fun`. Il workflow `pages` costruisce una volta e pubblica su entrambi: GitHub Pages resta com'è.
- Il job di Cloudflare parte solo se il repo ha la variabile `CLOUDFLARE_ACCOUNT_ID` e il segreto `CLOUDFLARE_API_TOKEN`, un token con il solo permesso Cloudflare Pages: Edit. La prima volta crea anche il progetto.
- **`web/_headers`** rende immutabili i file con l'impronta nel nome e fa ricontrollare pagina e service worker a ogni avvio. Cloudflare comprime in brotli da sé.
- I percorsi sono relativi (ADR 0014): la stessa build funziona sotto `/dinoshark-game/` e alla radice di un sottodominio.

## Conseguenze

- Cloudflare Pages accetta file fino a 25 MiB: il wasm, con i suoni, ne pesa circa 18 (ADR 0024). Se si avvicina al limite va ridotto prima.
- Il salvataggio vive nel browser per indirizzo: chi passa da GitHub Pages a keepcalm.fun riparte da capo. Vale anche per un eventuale trasloco su un altro dominio.

// Il service worker dell'app. I file con l'impronta nel nome (dinoshark-<impronta>_bg.wasm,
// disegni e livelli) non cambiano mai: si prendono dalla copia salvata, e salvandone uno nuovo si buttano le
// versioni vecchie, che altrimenti si accumulerebbero a ogni pubblicazione. Tutto il resto, la
// pagina per prima, viene prima dalla rete, così ogni avvio trova la versione nuova; senza rete
// si usa l'ultima copia salvata, così il gioco parte anche offline.
const CACHE = "dinoshark";
const FINGERPRINT = /-[0-9a-f]{16}(?=[._])/;

const fingerprinted = (url) => FINGERPRINT.test(new URL(url).pathname);
const withoutFingerprint = (url) => new URL(url).pathname.replace(FINGERPRINT, "");

async function store(request, response) {
  const cache = await caches.open(CACHE);
  await cache.put(request, response);
  if (!fingerprinted(request.url)) {
    return;
  }
  for (const old of await cache.keys()) {
    if (old.url !== request.url && withoutFingerprint(old.url) === withoutFingerprint(request.url)) {
      await cache.delete(old);
    }
  }
}

async function fromNetwork(request) {
  const response = await fetch(request);
  if (response.ok) {
    await store(request, response.clone());
  }
  return response;
}

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) {
    return;
  }
  if (fingerprinted(request.url)) {
    event.respondWith(caches.match(request).then((cached) => cached || fromNetwork(request)));
    return;
  }
  event.respondWith(
    fromNetwork(request).catch(() =>
      caches.match(request).then((cached) => cached || Response.error()),
    ),
  );
});

// Il Worker del gioco, su dinoshark.keepcalm.fun/play/ (ADR 0025): i file del gioco, e worker.js per le
// statistiche anonime e per i percorsi che non esistono. Il workflow `pages` mette la build in
// ../../site/play e la pubblica da qui con `cf`.
import { bindings, defineConfig, triggers } from "cf/config";
import * as entrypoint from "./worker.js" with { type: "cf-worker" };

export default defineConfig({
  worker: {
    name: "dinoshark",
    entrypoint,
    compatibilityDate: "2026-06-01",
    // Il dominio è di questo Worker, che ne tiene il record DNS e il certificato. Il sito, un altro Worker
    // (blue-noah/dinoshark-site), gli passa davanti con la route `/*`; quella di /play/, più precisa, vince.
    domains: ["dinoshark.keepcalm.fun"],
    triggers: [triggers.fetch({ pattern: "dinoshark.keepcalm.fun/play/*", zone: "keepcalm.fun" })],
    workersDev: false,
    previewUrls: false,
    // Nessun registro: conterrebbe l'indirizzo di chi gioca.
    observability: { enabled: false },
    env: {
      // Le statistiche anonime (ADR 0067): la prima nota crea la raccolta.
      STATS: bindings.analyticsEngineDataset({ name: "dinoshark_visits" }),
    },
  },
});

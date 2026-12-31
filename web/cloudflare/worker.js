// Cloudflare serve i file da sé: questo codice gira solo per un percorso che non corrisponde a
// nessun file, cioè per le statistiche anonime (ADR 0067) e per ciò che non esiste. La risposta non va
// mai conservata: mentre una versione nuova si diffonde, un browser può chiedere un file che lì non
// c'è ancora, e deve poterlo richiedere.
import { onStats } from "./stats.js";

export default {
  fetch: (request, env) =>
    new URL(request.url).pathname.endsWith("/api/stats")
      ? onStats(request, env)
      : new Response("404\n", { status: 404, headers: { "Cache-Control": "no-store" } }),
};

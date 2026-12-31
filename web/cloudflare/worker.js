// Cloudflare serve i file da sé: questo codice gira solo per un percorso che non corrisponde a
// nessun file, cioè per le statistiche anonime (ADR 0067) e per ciò che non esiste. La risposta non va
// mai conservata: mentre una versione nuova si diffonde, un browser può chiedere un file che lì non
// c'è ancora, e deve poterlo richiedere.
import { onStats } from "./stats.js";

export default {
  fetch(request, env) {
    const { pathname } = new URL(request.url);
    if (pathname === "/play/api/stats") return onStats(request, env);
    const headers = { "Cache-Control": "no-store" };
    // Finché davanti non c'è il sito, chi arriva alla radice trova il gioco (ADR 0025).
    if (pathname === "/" || pathname === "/play") return new Response(null, { status: 302, headers: { ...headers, Location: "/play/" } });
    return new Response("404\n", { status: 404, headers });
  },
};

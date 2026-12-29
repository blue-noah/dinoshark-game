// Cloudflare serve i file da sé: questo codice gira solo per un percorso che non corrisponde a
// nessun file. La risposta non va mai conservata: mentre una versione nuova si diffonde, un browser
// può chiedere un file che lì non c'è ancora, e deve poterlo richiedere.
export default {
  fetch: () => new Response("404\n", { status: 404, headers: { "Cache-Control": "no-store" } }),
};

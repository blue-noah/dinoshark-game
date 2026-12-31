// POST api/stats: riceve le statistiche anonime della pagina (ADR 0067) e le scrive in Workers
// Analytics Engine. Non legge e non conserva l'indirizzo IP, il browser o i cookie: scrive solo i
// campi della nota, e rifiuta una nota con qualsiasi altra cosa.
const ORIGIN = "https://dinoshark.keepcalm.fun";
const MOST_BYTES = 256;

const RULES = {
  v: (value) => value === 1,
  minutes: (value) => Number.isInteger(value) && value >= 0 && value <= 600,
  input: (value) => value === "touch" || value === "mouse",
  installed: (value) => typeof value === "boolean",
  more: (value) => typeof value === "boolean",
};

/** La nota scritta in `text`, o null se non ha esattamente i campi previsti, ognuno con un valore ammesso. */
export function validate(text) {
  let note;
  try {
    note = JSON.parse(text);
  } catch {
    return null;
  }
  if (note === null || typeof note !== "object") return null;
  const fields = Object.keys(RULES);
  if (Object.keys(note).length !== fields.length) return null;
  return fields.every((field) => Object.hasOwn(note, field) && RULES[field](note[field])) ? note : null;
}

const answer = (status, headers = {}) => new Response(null, { status, headers: { "Cache-Control": "no-store", ...headers } });

export async function onStats(request, env) {
  if (request.method !== "POST") return answer(405, { Allow: "POST" });
  if (request.headers.get("Origin") !== ORIGIN) return answer(403);
  // Senza la lunghezza, o se è troppa, il corpo non si legge nemmeno.
  const length = Number(request.headers.get("Content-Length") ?? NaN);
  if (!(length <= MOST_BYTES)) return answer(413);
  if (request.headers.get("DNT") === "1" || request.headers.get("Sec-GPC") === "1") return answer(204);
  const note = validate(await request.text());
  if (note === null) return answer(400);
  env.STATS.writeDataPoint({
    indexes: ["web"],
    blobs: [note.input],
    doubles: [note.minutes, Number(note.installed), Number(note.more), note.v],
  });
  return answer(204);
}

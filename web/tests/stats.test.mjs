import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

// I due file sono moduli ES con estensione .js, e il repo non ha un package.json che lo dica.
const load = async (path) => import(`data:text/javascript,${encodeURIComponent(await readFile(new URL(path, import.meta.url), "utf8"))}`);
const { createVisit, silent } = await load("../stats.js");
const { onStats, validate } = await load("../cloudflare/stats.js");

const NOTE = { v: 1, minutes: 7, input: "touch", installed: false, more: false };
const MINUTE = 60_000;

function visitWithClock() {
  const clock = { time: 0 };
  const sent = [];
  const visit = createVisit({ now: () => clock.time, send: (note) => sent.push(note), details: { input: "touch", installed: false } });
  return { clock, sent, visit };
}

test("una visita dice i minuti in cui il gioco si è visto", () => {
  const { clock, sent, visit } = visitWithClock();
  visit.show();
  clock.time = 7 * MINUTE;
  visit.hide();
  assert.deepEqual(sent, [NOTE]);
});

test("una visita breve si conta, con zero minuti", () => {
  const { sent, visit } = visitWithClock();
  visit.show();
  visit.hide();
  assert.deepEqual(sent, [{ ...NOTE, minutes: 0 }]);
});

test("chi torna aggiunge i minuti nuovi alla stessa visita, senza quelli passati altrove", () => {
  const { clock, sent, visit } = visitWithClock();
  visit.show();
  clock.time = 2 * MINUTE;
  visit.hide();
  clock.time = 50 * MINUTE;
  visit.show();
  clock.time = 53 * MINUTE;
  visit.hide();
  assert.deepEqual(sent.map(({ minutes, more }) => [minutes, more]), [[2, false], [3, true]]);
});

test("i ritorni di pochi secondi si sommano finché fanno un minuto", () => {
  const { clock, sent, visit } = visitWithClock();
  visit.show();
  visit.hide();
  for (let i = 0; i < 3; i += 1) {
    visit.show();
    clock.time += 10_000;
    visit.hide();
  }
  assert.deepEqual(sent.map(({ minutes }) => minutes), [0, 1]);
});

test("nascondere due volte, o mostrare due volte, non conta due volte", () => {
  const { clock, sent, visit } = visitWithClock();
  visit.hide();
  visit.show();
  clock.time = MINUTE;
  visit.show();
  clock.time = 2 * MINUTE;
  visit.hide();
  visit.hide();
  assert.deepEqual(sent.map(({ minutes }) => minutes), [2]);
});

test("i minuti non superano il massimo che il Worker accetta", () => {
  const { clock, sent, visit } = visitWithClock();
  visit.show();
  clock.time = 5000 * MINUTE;
  visit.hide();
  assert.notEqual(validate(JSON.stringify(sent[0])), null);
});

test("chi chiede di non essere seguito non manda nulla", () => {
  assert.equal(silent({ doNotTrack: "1" }, {}), true);
  assert.equal(silent({}, { doNotTrack: "1" }), true);
  assert.equal(silent({ globalPrivacyControl: true }, {}), true);
  assert.equal(silent({ webdriver: true }, {}), true);
  assert.equal(silent({ doNotTrack: null, webdriver: false }, {}), false);
});

async function post(body, { headers = {}, method = "POST" } = {}) {
  const points = [];
  const text = typeof body === "string" ? body : JSON.stringify(body);
  const request = new Request("https://dinoshark.keepcalm.fun/play/api/stats", {
    method,
    headers: { Origin: "https://dinoshark.keepcalm.fun", "Content-Length": String(text.length), ...headers },
    body: method === "POST" ? text : undefined,
  });
  const response = await onStats(request, { STATS: { writeDataPoint: (point) => points.push(point) } });
  assert.equal(response.headers.get("Cache-Control"), "no-store");
  return { status: response.status, points };
}

test("il Worker scrive i campi della nota e niente altro", async () => {
  const { status, points } = await post({ ...NOTE, installed: true });
  assert.equal(status, 204);
  assert.deepEqual(points, [{ indexes: ["web"], blobs: ["touch"], doubles: [7, 1, 0, 1] }]);
});

test("il Worker rifiuta una nota sbagliata", async () => {
  const { more, ...incomplete } = NOTE;
  for (const bad of ["", "null", "[]", "7", "{", { ...NOTE, name: "x" }, incomplete, { ...incomplete, name: "x" },
    { ...NOTE, v: 2 }, { ...NOTE, minutes: 1.5 }, { ...NOTE, minutes: -1 }, { ...NOTE, minutes: 601 },
    { ...NOTE, input: "x" }, { ...NOTE, installed: 1 }, { ...NOTE, more: "no" }]) {
    assert.deepEqual(await post(bad), { status: 400, points: [] }, JSON.stringify(bad));
  }
});

test("il Worker risponde solo alla pagina del gioco", async () => {
  assert.equal((await post(NOTE, { method: "GET" })).status, 405);
  assert.equal((await post(NOTE, { headers: { Origin: "https://example.com" } })).status, 403);
  assert.equal((await post(NOTE, { headers: { "Content-Length": "257" } })).status, 413);
});

test("il Worker non scrive per chi chiede di non essere seguito", async () => {
  for (const headers of [{ DNT: "1" }, { "Sec-GPC": "1" }]) {
    assert.deepEqual(await post(NOTE, { headers }), { status: 204, points: [] });
  }
});

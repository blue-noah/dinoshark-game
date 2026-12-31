// Le statistiche anonime (ADR 0067): quando la pagina si chiude o va in secondo piano, dice per
// quanti minuti il gioco è rimasto davanti a chi gioca. Nient'altro parte da qui: nessun cookie, nessun
// identificativo, niente di ciò che succede nel gioco.
const SITE = "dinoshark.keepcalm.fun";
const MS_PER_MINUTE = 60_000;
const MOST_MINUTES = 600;

/** Chi chiede di non essere seguito non manda nulla; nemmeno i browser guidati da un programma. */
export function silent(navigator, window) {
  return [navigator.doNotTrack, window.doNotTrack].includes("1")
    || navigator.globalPrivacyControl === true
    || navigator.webdriver === true;
}

/**
 * Conta il tempo in cui il gioco si vede. `hide` manda i minuti non ancora detti: la prima volta
 * sempre, anche zero, poi solo se ce n'è almeno uno, con `more`, perché la visita è già contata.
 */
export function createVisit({ now, send, details }) {
  let shownAt = null;
  let unsent = 0;
  let counted = false;
  return {
    show() {
      shownAt ??= now();
    },
    hide() {
      if (shownAt === null) return;
      unsent += now() - shownAt;
      shownAt = null;
      const minutes = Math.min(Math.round(unsent / MS_PER_MINUTE), MOST_MINUTES);
      if (counted && minutes === 0) return;
      send({ v: 1, minutes, ...details, more: counted });
      counted = true;
      unsent = 0;
    },
  };
}

function start() {
  const matches = (query) => matchMedia(query).matches;
  const visit = createVisit({
    now: () => performance.now(),
    send: (note) => navigator.sendBeacon("api/stats", JSON.stringify(note)),
    details: {
      input: matches("(pointer: coarse)") ? "touch" : "mouse",
      installed: matches("(display-mode: fullscreen), (display-mode: standalone)"),
    },
  });
  const follow = () => (document.visibilityState === "visible" ? visit.show() : visit.hide());
  // Si conta da quando il gioco è partito: una pagina che non ha finito di caricarsi non è una visita.
  addEventListener("TrunkApplicationStarted", () => {
    follow();
    document.addEventListener("visibilitychange", follow);
    addEventListener("pagehide", () => visit.hide());
    addEventListener("pageshow", follow);
  }, { once: true });
}

// Solo sul sito vero: non in sviluppo, e non nella copia su GitHub Pages, che non ha chi risponde.
if (globalThis.location?.hostname === SITE && !silent(navigator, window)) start();

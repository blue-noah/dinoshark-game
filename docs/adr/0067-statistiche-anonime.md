# 67. Statistiche anonime

## Stato

Accettata.

## Contesto

Non sappiamo se qualcuno gioca a Dinoshark, né per quanto. Le richieste contate da Cloudflare non lo dicono: sono in gran parte prove nostre e programmi automatici. Chi gioca è un bambino, quindi si raccoglie il meno possibile.

## Decisione

- **Una nota per visita, con cinque campi e nient'altro:**

  | Campo | Cosa dice |
  |---|---|
  | `v` | la versione della nota, 1 |
  | `minutes` | i minuti in cui il gioco è rimasto visibile, al massimo 600 |
  | `input` | `touch` o `mouse` |
  | `installed` | se è aperto dalla schermata Home |
  | `more` | se i minuti si aggiungono a una visita già contata |

- **Mai raccolti:** indirizzo IP, browser, lingua, paese, cookie, identificativi, e ciò che succede nel gioco. Il Worker rifiuta una nota con un campo in più.
- **La visita comincia quando il gioco è partito** e la nota parte quando la pagina si nasconde o si chiude: su un telefono è l'ultimo momento sicuro. Chi torna aggiunge i minuti nuovi con `more`.
- **Non manda nulla** chi ha attivo *Do Not Track* o *Global Privacy Control*, chi gioca dalla copia su GitHub Pages o dal desktop, e un browser guidato da un programma.
- **`web/stats.js` le manda, `web/cloudflare/stats.js` le riceve** su `/play/api/stats` e le scrive in Workers Analytics Engine, nella raccolta `dinoshark_visits`, che le tiene tre mesi.

## Conseguenze

- Le visite si leggono con l'accesso del proprietario; `double1` sono i minuti, `double3` è `more`:

  ```sh
  cf analytics-engine sql query --body "SELECT toStartOfInterval(timestamp, INTERVAL '1' DAY) AS day, blob1 AS input, SUM(IF(double3 = 0, _sample_interval, 0)) AS visits, SUM(_sample_interval * double1) AS minutes FROM dinoshark_visits GROUP BY day, input ORDER BY day FORMAT TabSeparated"
  ```

- Due visite della stessa persona sono due visite: non si può sapere quante persone giocano.
- Un campo nuovo richiede di cambiare la pagina, il Worker, i test e questa tabella.

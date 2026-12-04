# 8. Interfaccia per agenti

## Stato

Accettata

## Contesto

Vogliamo che un agente, come Claude, giochi da solo: per provare i livelli, trovare bug e verificare che salti e progressione funzionino, senza una persona davanti allo schermo. Un agente non decide 60 volte al secondo e legge meglio un testo strutturato di un'immagine.

## Decisione

- Il core espone `Simulation`: una giornata su un livello, avanzata un passo alla volta con un `Intent`, che restituisce gli eventi del passo e disegna il livello a caratteri attorno al dinoshark. Lo shell Bevy usa lo stesso oggetto: l'agente gioca con le stesse regole del gioco.
- Il crate `dinoshark_agent` è un programma a riga di comando che parla JSON Lines su stdin e stdout. Tre richieste: `reset` (anche con un livello disegnato a caratteri), `step` e `observe`.
- `step` tiene lo stesso intent per `ticks` passi, fino a un minuto di gioco, e si ferma prima se la giornata finisce. Gli eventi riportano il passo in cui sono avvenuti.
- L'osservazione è simbolica: posizione, velocità, appoggio a terra, eventi, cibi mangiati nella giornata (`meal`), giornata finita e una vista a caratteri di 40 colonne, con i cibi ancora da mangiare. L'evento `ate` porta il nome del cibo. Niente pixel.
- Ogni risposta riporta la versione del protocollo (`protocol`).

## Conseguenze

- Un agente gioca con semplici comandi di shell, a migliaia di passi al secondo, con risultati sempre uguali a parità di comandi: una sessione salvata diventa un test di regressione.
- L'agente vede le regole, non la grafica: l'aspetto del gioco si controlla a parte.
- Lo stesso protocollo potrà essere esposto come server MCP senza cambiare il core.

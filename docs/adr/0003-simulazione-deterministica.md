# 3. Simulazione deterministica a passo fisso

## Stato

Accettata

## Contesto

Un test deve poter riprodurre esattamente una situazione di gioco, ad esempio un salto o una caduta, e ottenere sempre lo stesso risultato su qualsiasi macchina.

## Decisione

- La simulazione avanza a passo fisso di 1/60 di secondo (`FixedUpdate`); il rendering interpola tra due passi.
- Ogni passo è una funzione pura del core: `step(stato, intent, mondo) -> (stato, eventi)`.
- L'input entra solo come `Intent` (direzione, salto premuto, salto rilasciato), prodotto nello shell da tastiera, gamepad o touch.
- L'esito esce solo come eventi di dominio, ad esempio `Saltato`, `Atterrato`, `Mangiato(colore)`, `AmicoAiutato`, `CadutoInBuca`, `GiornataFinita`. Lo shell li trasforma in feedback.
- Dove serve il caso, il core riceve un generatore con seme come argomento.

## Conseguenze

- Una sequenza di intent registrata riproduce una partita: diventa un test, oppure la riproduzione di un bug.
- Il comportamento è identico su un desktop veloce e su un iPhone lento.
- I tempi della permissività (coyote time, jump buffer) si verificano passo per passo.

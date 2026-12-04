# 2. Functional core, imperative shell

## Stato

Accettata

## Contesto

Vogliamo coprire con unit test quasi tutto il codice. In un platform le parti che si rompono più facilmente e che a occhio si verificano peggio sono il movimento, le collisioni e la progressione.

## Decisione

Il workspace ha quattro crate, con le dipendenze che puntano verso il core: `dinoshark` → `dinoshark_game` → `dinoshark_core` ← `dinoshark_agent`.

- **`dinoshark_core`**: tutte le regole del gioco, come funzioni pure su dati. Niente I/O, niente orologio, niente caso non controllato, niente Bevy. Dipende solo da librerie pure: oggi `glam`, lo stesso `Vec2` usato da Bevy, così tra core e shell non serve alcuna conversione.
- **`dinoshark_game`**: lo shell Bevy, organizzato in un plugin per funzionalità. Legge l'input, chiama il core, applica il risultato ai componenti e trasforma gli eventi del core in grafica, suoni ed effetti. Non contiene regole di gioco.
- **`dinoshark`**: il binario. Contiene solo `main`: crea l'`App` con `DefaultPlugins` e la configurazione della piattaforma.
- **`dinoshark_agent`**: l'interfaccia a riga di comando con cui un agente gioca (ADR 0008).

I componenti Bevy contengono direttamente le struct del core (`Player(core::Dinoshark)`), senza DTO né mapping. I trait (porte) esistono solo dove le implementazioni sono più di una: salvataggio (file, `localStorage`) e testi dell'area genitori.

## Conseguenze

- Il core si testa con unit test semplici, senza finestra né GPU.
- Lo shell resta sottile: un sistema Bevy che prende una decisione di gioco è un difetto, e quella decisione va spostata nel core.
- Una regola nuova nasce sempre come funzione del core, con i suoi test.
- Una nuova dipendenza del core si aggiunge alla lista del test di architettura (ADR 0006).

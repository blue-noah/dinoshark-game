# 15. Comandi touch a zone

## Stato

Sostituita da [0016](0016-levetta-touch.md)

## Contesto

Su iPhone e iPad non ci sono tastiera né gamepad: una bambina di cinque anni deve poter camminare e saltare con i pollici, senza mirare a pulsanti piccoli.

## Decisione

- Lo schermo è diviso in zone grandi: il primo quarto da sinistra cammina a sinistra, il secondo a destra, la metà destra salta. Più dita insieme sommano le intenzioni, come tastiera e gamepad.
- I pulsanti si vedono solo dopo il primo tocco, in basso al centro della loro zona, e si illuminano quando sono premuti: sul desktop non ingombrano.
- Le zone sono funzioni pure della posizione del dito rispetto alla larghezza della finestra, provate senza schermo.

## Conseguenze

- Il dito non deve centrare il pulsante: basta toccare la sua zona.
- Nell'emulazione mobile di Chrome i tocchi possono finire fuori zona, perché lì la tela riceve una misura sbagliata; su Safari e sui dispositivi veri la misura è giusta.

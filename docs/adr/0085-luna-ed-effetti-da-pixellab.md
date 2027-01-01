# 85. La luna dorme, e gli effetti vengono da PixelLab

## Stato

Accettata. Completa l'[ADR 0084](0084-sole-che-sorride.md); cambia i disegni dell'[ADR 0065](0065-effetti-della-spiaggia-amiga.md)
e dell'[ADR 0071](0071-sole-luna-stelle-amiga.md), non il loro funzionamento.

## Contesto

Accanto al sole che sorride la luna era una falce senza viso. Le stelline, gli spruzzi, la bolla e le zeta erano fatti
di pochi punti calcolati, e si vedeva: tutto il resto è disegnato.

## Decisione

- **La luna dorme**, scelta tra 64 proposte provate nel gioco. Il viso è ridisegnato a mano, più grande, come quello del
  sole. Amiga e MSX2++ leggono lo stesso disegno.
- **Stelline, zeta e cuffia** sono proposte di PixelLab, riportate sui colori degli sprite. Le stelline si tingono ancora
  al volo del colore del cibo.
- **Lo spruzzo** è una corona d'acqua animata da PixelLab, con la schiuma al posto della riga nera su cui poggiava.
- **La bolla** resta calcolata, perché deve contenere il dinoshark intero, ma ha il contorno scuro e i due riflessi delle
  proposte, e scoppia in gocce.
- **Computer e web** hanno gli stessi disegni in vettoriale: sole, luna, bolla, zeta e una stellina nuova, `spark`. La
  cuffia azzurra con le stelle resta la loro.

## Conseguenze

- I dati degli effetti passano da 6 a 10 KB. Sull'A1200 di serie il lavoro è il 33% in media e il 71% nel quadro più
  pesante, senza quadri persi.
- Il primo quadro del riepilogo mostra i suoi sprite insieme ai cartelli: prima, per un quadro, chi dormiva ci restava
  sopra.

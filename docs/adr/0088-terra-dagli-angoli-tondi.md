# 88. La terra dagli angoli tondi, con qualcosa di sepolto

## Stato

Accettata. Completa gli ADR [0039](0039-caselle-da-32-con-sunny-land.md) e [0076](0076-msx2-con-il-v9968.md).

## Contesto

Su Amiga e MSX la terra finiva a spigolo vivo, sulle piattaforme e ai bordi delle buche, mentre tutto il resto è tondo.
Sotto l'erba c'era una grande zona scura con gli stessi tre sassi. Su computer e web gli angoli erano già tondi.

## Decisione

- **Angoli tondi** dove due lati liberi si incontrano. L'erba gira intorno all'angolo e scende di lato; sotto, il fondo
  delle piattaforme segue i sassi, con un bordo scuro. Li disegna `amiga/artgen` sulle caselle di Sunny Land.
- **Il corpo resta quadrato:** il dinoshark cammina, cade e si appoggia come prima.
- **Qualcosa di sepolto** nella terra piena: una conchiglia, la lisca di un pesce e sassi di misure diverse, una volta
  ogni tredici colonne, così restano una sorpresa. Usano solo i colori che il copper non cambia sotto il pelo dell'acqua.
- **Su MSX le caselle passano da 64 a 68**, perché dietro un angolo si vede lo sfondo. La loro pagina era piena: le altre
  stanno nelle 32 righe libere sotto gli sprite, dove c'è posto per otto.

## Conseguenze

- Il lavoro sull'A1200 di serie non cambia: 35% in media, 73% nel quadro più pesante, 0 quadri persi.
- Su MSX la pagina degli sprite adesso è piena: un disegno nuovo che chiede un'altra riga vuole un altro posto per
  quelle caselle. Il generatore si ferma con un errore, non sovrascrive niente.

## Alternative scartate

- **Unire la casella dell'angolo al suo sfondo:** il numero delle caselle restava 68.
- **Rigenerare la terra con PixelLab:** quella di Sunny Land piace, mancavano solo i bordi.

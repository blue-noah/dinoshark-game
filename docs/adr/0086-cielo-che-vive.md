# 86. Il sole gira e fa l'occhiolino, la luna respira

## Stato

Accettata. Completa gli ADR [0084](0084-sole-che-sorride.md) e [0085](0085-luna-ed-effetti-da-pixellab.md).

## Contesto

Sole e luna hanno un viso, ma erano fermi, mentre tutto il resto del gioco si muove.

## Decisione

- **Il sole** fa girare piano i raggi e ogni tanto fa l'occhiolino. **La luna** respira: la bocca passa dal sorriso a una
  piccola «o».
- **Amiga e MSX2++** hanno gli stessi quadri, scritti da `sun.py` e `moon.py`: quattro posizioni dei raggi e l'occhiolino,
  e due quadri per la luna. I raggi sono dodici, calcolati, perché quelli di PixelLab girati perdevano la forma.
- **Sull'Amiga** i raggi cambiano posizione ogni 24 quadri sulla macchina di serie, e ogni 8 su quelle che fanno luccicare
  il mare tutto insieme.
- **Computer e web** hanno i raggi separati dal viso, così girano senza scatti; la luna in più si gonfia e si dondola
  appena.
- **Su computer e web la luna sta davanti alle nuvole**: dietro, quella grande le copriva metà viso.

## Conseguenze

- Sull'A1200 di serie il lavoro è il 34% in media e il 72% nel quadro più pesante, un punto in più, senza quadri persi.
- Quando la luna respira si ridisegnano anche le stelle: una le sta accanto, nelle stesse parole dei bitplane.

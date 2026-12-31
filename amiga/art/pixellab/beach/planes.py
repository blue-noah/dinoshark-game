"""Ricompone gli strati di PixelLab nei quattro piani dello sfondo dell'Amiga (ADR 0050).

`python3 planes.py`, da questa cartella, con Pillow: legge `original-layer-*.png` e scrive
`clouds.png`, `islands.png`, `sea.png` e `dunes.png`, grandi 512 x 256.
"""
from PIL import Image
import os
D=os.path.dirname(os.path.abspath(__file__))+'/'
W,DY=512,22
L={i:Image.open(D+f'original-layer-{i}.png').convert('RGBA') for i in (1,2,3)}
new=lambda:Image.new('RGBA',(W,256))
def lay(dst,src,y0,y1,dy):
    dst.alpha_composite(src.crop((0,y0,W,y1)),(0,y0+dy))
clouds=new(); lay(clouds,L[1],52,93,DY-34)
far=L[1].copy(); f=far.load()
# la collina dietro il nuvolone aveva preso il rosa della sua ombra
for y in range(100,216):
    for x in range(W):
        r,g,b,a=f[x,y]
        if a and r>g+4: f[x,y]=(0xaf,0xcd,0xc6,255)
islands=new(); lay(islands,far,100,128,DY+5); lay(islands,L[2],60,133,DY)
# un punto scuro isolato sul nuvolone
p=islands.load()
for y in range(1,255):
    for x in range(1,W-1):
        r,g,b,a=p[x,y]
        if a and r+g+b<300 and y<130:
            p[x,y]=p[x+1,y+1] if p[x+1,y+1][3] else (0,0,0,0); print('ripulito',x,y)
sea=new(); lay(sea,L[2],133,173,DY)
# il mare continua sotto le dune
last=L[2].crop((0,165,W,173))
for y in range(173+DY,256,8): sea.alpha_composite(last,(0,y)) if y+8<=256 else None
n=L[3].copy(); q=n.load()
# via le palme: al loro posto la sabbia della stessa riga, sotto la cresta della duna
SAND={(0xed,0xbf,0x73),(0xf5,0xd9,0x9a),(0xf1,0xc8,0x7f),(0xeb,0xb4,0x71)}
src=L[3].load()
for x0,x1 in ((34,96),(388,452)):
    crest=lambda x:next(y for y in range(140,216) if src[x,y][3] and src[x,y][:3] in SAND)
    a,b=crest(x0-1),crest(x1)
    # il tronco copre poche colonne: la cresta si prende dalle colonne libere
    line={}
    for x in range(x0,x1):
        y=crest(x); want=a+(b-a)*(x-x0)/(x1-x0)
        line[x]=y if abs(y-want)<=5 and all(not(src[x,k][3] and src[x,k][:3] not in SAND) for k in range(y-2,y)) else None
    known=[x for x in line if line[x] is not None]
    for x in line:
        if line[x] is None:
            l=max((k for k in known if k<x),default=known[0]); r=min((k for k in known if k>x),default=known[-1])
            line[x]=round(line[l]+(line[r]-line[l])*((x-l)/(r-l) if r!=l else 0))
    for x in range(x0,x1):
        for y in range(216):
            if y<line[x]: q[x,y]=(0,0,0,0); continue
            if src[x,y][:3] in SAND: continue
            if y>=194 and (x in range(68,82) or x in range(392,405)): continue
            for d in range(1,80):
                hit=next((src[k,y] for k in (x-d,x+d) if 0<=k<W and src[k,y][3] and src[k,y][:3] in SAND),None)
                if hit: q[x,y]=hit; break
# Dalla cima delle dune in giù il mare scorre con loro, così la cresta non si spezza: lì si
# tolgono i riflessi a cavallo delle due fasce. Quando lo schermo sale le dune scendono più del mare e
# ne scoprono altre righe, `MORE`, che restano anche nel piano del mare (ADR 0054).
CREST,MORE=157+DY,16
from collections import Counter
sp=sea.load()
for y in range(CREST-3,CREST+7):
    base=Counter(sp[x,y] for x in range(W)).most_common(1)[0][0]
    for x in range(W): sp[x,y]=base
dunes=new(); dunes.paste(sea.crop((0,CREST,W,256)),(0,CREST))
sea.paste((0,0,0,0),(0,CREST+MORE,W,256))
lay(dunes,n,140,216,DY)
dunes.paste((0xed,0xbf,0x73,255),(0,216+DY,W,256))
# Un filo di contrasto dove un piano finisce sull'altro (ADR 0069): i piani si staccano senza toccare
# il resto. I colori nuovi sono due, il bordo della collina vicina e il mare accanto alla riva; per
# restare in 15 per fascia le due creme delle conchiglie diventano una.
NEAR,EDGE,FAR,LIT=(0x9b,0xb5,0xb6),(0x86,0xa5,0xab),{(0xae,0xcc,0xc6),(0xaf,0xcd,0xc6)},(0xca,0xdd,0xd1)
RED=(0xdf,0x76,0x77)
i=islands.load(); before=islands.copy().load()
at=lambda x,y: before[x,y][:3] if before[x,y][3] else None
for y in range(118,153):
    for x in range(W):
        here,above,under=at(x,y),at(x,y-1),at(x,y+1)
        if here==NEAR and above not in (NEAR,RED): i[x,y]=EDGE+(255,)
        elif here in FAR and (above is None or under==NEAR): i[x,y]=LIT+(255,)
FOAM,SHORE,WATER=(0xf4,0xeb,0xd8),(0x45,0xa3,0xb1),(0x5a,0xb7,0xc1)
BEACH={(0xed,0xbf,0x73),(0xf5,0xd9,0x9a),(0xf1,0xc8,0x7f)}
d=dunes.load()
for x in range(W):
    for y in range(CREST,256):
        if d[x,y][:3]==(0xe3,0xde,0xca): d[x,y]=FOAM+(255,)
    y=next((y for y in range(CREST+1,256) if d[x,y][:3] in BEACH),None)
    if y is None or d[x,y-1][:3] in BEACH: continue
    d[x,y]=FOAM+(255,)
    for k in (1,2):
        if y-k>=CREST and d[x,y-k][:3]==WATER: d[x,y-k]=SHORE+(255,)
for name,im in (('clouds',clouds),('islands',islands),('sea',sea),('dunes',dunes)): im.save(D+name+'.png')

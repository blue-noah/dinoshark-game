"""Ricompone gli strati di PixelLab nei quattro piani dello sfondo dell'Amiga (ADR 0050).

`python3 planes.py`, da questa cartella, con Pillow: legge `original-layer-*.png` e le isole `original-{volcano,hills,meadow}.png` (ADR 0091), e scrive
`clouds.png`, `islands.png`, `islands-msx.png`, `sea.png` e `dunes.png`, grandi 512 x 256.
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
# Le isole stanno davanti al cielo e dietro al nuvolone, con la riva sull'orizzonte: il punto a sinistra di
# ognuna, e se va specchiata. Nella fascia ci stanno 13 colori, e sei sono del nuvolone: ogni punto prende il
# più vicino di questi, e la riva, la cascata e il faro usano le creme della nuvola (ADR 0091).
SHORE=155
ISLES=(('meadow',15),('volcano',168),('hills',350))
CREAM,LIT,ROSE=(0xf7,0xee,0xd9),(0xff,0xff,0xf6),(0xd0,0x7c,0x7e)
# dove finisce il faro del prato, da sinistra e dall'alto
MAST=(23,21)
LAND=((0x45,0x72,0x56),(0x6a,0x96,0x5b),(0x91,0xb4,0x69),(0xc0,0xd7,0x7b),(0xe4,0xa2,0xa2),ROSE,(0x84,0x66,0x50),(0xe9,0xc9,0x8f),CREAM,LIT)
# le rocce sotto il faro restano di terra, il suo rosso e quello del vulcano sono lo stesso
ROCK,PAINT,DUST,TOWER=(0xb8,0x8d,0x6c),(0xa4,0x4b,0x47),(0xe0,0xda,0xce),(112,122)
def lab(c):
    r,g,b=(pow(v/255,2.2) for v in c)
    l,m,t=(pow(k,1/3) for k in (.4122*r+.5363*g+.0515*b,.2119*r+.6807*g+.1074*b,.0883*r+.2817*g+.6300*b))
    return (.2105*l+.7936*m-.0041*t,1.978*l-2.4286*m+.4506*t,.0259*l+.7828*m-.8087*t)
def tone(c):
    a=lab(c); return min(LAND,key=lambda k:sum((x-y)**2 for x,y in zip(a,lab(k))))
def isle(name,mast=False):
    im=Image.open(D+f'original-{name}.png').convert('RGBA'); im=im.crop(im.getbbox()); k=im.load()
    for y in range(im.height):
        for x in range(im.width):
            r,g,b,a=k[x,y]
            # un faro solo in tutto il fondale: dove ce n'è già uno, quello del prato si toglie
            if name=='meadow' and not mast and x<MAST[0] and y<MAST[1]: a=0
            # puntini chiari rimasti sul bordo delle colline
            if (r,g,b)==DUST and not TOWER[0]<=x<TOWER[1]: a=0
            if (r,g,b)==ROCK: r,g,b=LAND[7]
            if (r,g,b)==PAINT: r,g,b=ROSE
            if name=='hills' and y<16 and tone((r,g,b)) in (CREAM,LIT): r,g,b=LAND[3]
            k[x,y]=tone((r,g,b))+(255,) if a>127 else (0,0,0,0)
    return im
islands=new()
for name,left in ISLES:
    im=isle(name); islands.alpha_composite(im,(left,SHORE-im.height))
# Sull'MSX lo sfondo si ripete ogni 256 punti, contati da `START` di msx/artgen/src/cells.rs: lì ci stanno il
# prato, specchiato e con il suo faro, e il vulcano, che continua dall'altra parte.
SPAN,START=256,491
turn=Image.new('RGBA',(SPAN,256))
for im,left in ((isle('meadow',True).transpose(Image.Transpose.FLIP_LEFT_RIGHT),78),(isle('volcano'),205)):
    for x in (left,left-SPAN):
        whole=Image.new('RGBA',(SPAN,256)); whole.paste(im,(x,SHORE-im.height)); turn.alpha_composite(whole)
small=new()
for x in range(W): small.paste(turn.crop(((x-START)%SPAN,0,(x-START)%SPAN+1,256)),(x,0))
# il nuvolone, con due toni d'ombra invece di tre
cloud=new(); lay(cloud,L[2],60,133,DY); c=cloud.load()
for y in range(256):
    for x in range(W):
        r,g,b,a=c[x,y]
        if not a or not 40<=x<177 or y>=142 or r<0xcd or r<=g: c[x,y]=(0,0,0,0)
        elif (r,g,b)==(0xcd,0xbd,0xc7): c[x,y]=(0xd3,0xcc,0xd6,255)
islands.alpha_composite(cloud); small.alpha_composite(cloud)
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
# Per restare in 15 colori per fascia le due creme delle conchiglie diventano una.
FOAM,WATER=(0xf4,0xeb,0xd8),(0x5a,0xb7,0xc1)
BEACH={(0xed,0xbf,0x73),(0xf5,0xd9,0x9a),(0xf1,0xc8,0x7f)}
d=dunes.load()
for x in range(W):
    for y in range(CREST,256):
        if d[x,y][:3]==(0xe3,0xde,0xca): d[x,y]=FOAM+(255,)
# La riva non è un contorno ma un passaggio (ADR 0082): la cresta si liscia, e ogni punto prende un tono
# secondo quanto dista dalla linea vera, che cade in mezzo ai punti. Così i gradini non si vedono.
top=[next(y for y in range(CREST+1,256) if d[x,y][:3] in BEACH) for x in range(W)]
REACH=14
weight=[2.718281828**(-(k/6)**2/2) for k in range(-REACH,REACH+1)]
line=[sum(w*top[(x+k)%W] for k,w in zip(range(-REACH,REACH+1),weight))/sum(weight)+1 for x in range(W)]
# Dall'acqua alla sabbia: a che distanza dalla linea finisce ogni tono.
RAMP=((-3.0,WATER),(-2.0,(0x74,0xc3,0xc8)),(-1.2,(0x97,0xd2,0xcd)),(-0.5,(0xc4,0xe2,0xd3)),(0.3,(0xe9,0xe8,0xd2)),(0.9,(0xf2,0xe0,0xb4)))
for x in range(W):
    under=max(top[x],int(line[x])+2)
    sand=d[x,under]
    for y in range(CREST,under+1):
        far=y+0.5-line[x]
        tone=next((t for end,t in RAMP if far<end),None)
        if tone is None: d[x,y]=sand
        elif tone!=WATER or d[x,y][:3] in BEACH: d[x,y]=tone+(255,)
for name,im in (('clouds',clouds),('islands',islands),('islands-msx',small),('sea',sea),('dunes',dunes)): im.save(D+name+'.png')

#!/usr/bin/env python3
"""Redibuja limpio el fregadero de dos senos (4A-FR-03) de la Biblioteca 2D.

La lámina original tenía líneas grises que se perdían al trazarla: los senos
salían cortados. Este script deja el grifo como se trazó y pone el contorno,
los dos senos (línea doble) y los desagües dibujados a medida. Se pasa una
vez después de `biblioteca_2d.py construir`:

    python3 scripts/biblioteca_2d_fregadero.py crates/archisim-symbols/data/biblioteca_2d.txt
"""
import sys, math
path=sys.argv[1]
def pts(t):
    out=[];x=y=0
    for i,p in enumerate(t.split(';')):
        if ',' not in p: continue
        a,b=map(int,p.split(','))
        if i==0:x,y=a,b
        else:x+=a;y+=b
        out.append((x,y))
    return out
def enc(P):
    P=[(round(x*10000),round(y*10000)) for x,y in P]
    s=[f"{P[0][0]},{P[0][1]}"]
    for (a,b),(c,d) in zip(P,P[1:]): s.append(f"{c-a},{d-b}")
    return ';'.join(s)
def rrect(x0,x1,y0,y1,r,n=6):
    P=[]
    for cx,cy,a0 in ((x1-r,y0+r,-90),(x1-r,y1-r,0),(x0+r,y1-r,90),(x0+r,y0+r,180)):
        for k in range(n+1):
            a=math.radians(a0+90*k/n); P.append((cx+r*math.cos(a),cy+r*math.sin(a)))
    return P
def circle(cx,cy,r,n=32):
    return [(cx+r*math.cos(2*math.pi*k/n),cy+r*math.sin(2*math.pi*k/n)) for k in range(n)]
lines=open(path).read().split('\n')
out=[];cur=None;buf=[]
def flush():
    global buf
    if cur=='4A-FR-03' and buf:
        keep=[]
        big=max(buf,key=lambda b:(max(p[0] for p in pts(b[2]))-min(p[0] for p in pts(b[2]))))
        for k,c,p in buf:
            P=[(x/10000,y/10000) for x,y in pts(p)]
            if all(-0.095<=x<=0.035 and -0.285<=y<=-0.04 for x,y in P):
                keep.append(f"{k}|{c}|{p}")
        keep.append("C|1|"+enc(rrect(-0.4495,0.4495,-0.2915,0.2915,0.015)))
        for s in (-1,1):
            xo=sorted((s*0.024,s*0.405)); xi=sorted((s*0.05,s*0.375))
            keep.append("C|1|"+enc(rrect(xo[0],xo[1],-0.19,0.25,0.03)))
            keep.append("D|1|"+enc(rrect(xi[0],xi[1],-0.16,0.22,0.02)))
            keep.append("D|1|"+enc(circle(s*0.209,-0.053,0.059)))
            keep.append("D|1|"+enc(circle(s*0.209,-0.053,0.04)))
        out.extend(keep)
    else:
        out.extend(f"{k}|{c}|{p}" for k,c,p in buf)
    buf=[]
for l in lines:
    f=l.split('|')
    if f[0] in ('C','D') and len(f)>=3:
        buf.append((f[0],f[1],f[2])); continue
    flush()
    if f[0]=='S': cur=f[1]
    out.append(l)
flush()
open(path,'w').write('\n'.join(out))

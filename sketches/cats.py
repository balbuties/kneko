# The cats a person can choose for the window and the taskbar, from the cat of cat.py in other coats.
#   python sketches/cats.py <sheet.png> [preview.png]
# One row of 64 px per cat (the order of `AppIcon` in src/config.rs), one picture for each of SIZES.
import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import cat
from PIL import Image
SIZES=(16,24,32,48,64)
BASE=dict(cat.COL); GRID,SMALL=cat.grid,cat.SMALL
DARK="#3b2a36"
def coat(k,s,y,t,T,e="#ffb3c6",p=DARK,n="#e8718f",c="#ffffff",o=DARK,b=None,**x): return dict(k=k,s=s,y=y,t=t,T=T,e=e,p=p,n=n,c=c,o=o,b=b or k,**x)
CATS=[("black",None),
 ("white",coat("#fffaf5","#e6d9d6","#5aa9e6","#ec3f63","#a32449",c="#ffd3dd")),
 ("ginger",coat("#f6a04d","#d9782b","#7ed957","#3f7fd0","#27549a",b="#ffe3c2")),
 ("calico",coat("#fffaf5","#e6d9d6","#7ed957","#ec3f63","#a32449",c="#ffd3dd",g="#f29a4a",d="#4a3a40")),
 ("sakura",coat("#ffb7cf","#ef8fb0","#fff7a8","#d63a72","#9c2350",e="#ff86ac",b="#ffe4ed")),
 ("matcha",coat("#a9dba0","#7dbb78","#fff3a0","#e8718f","#b2476a",e="#ffc2cf",b="#e6f6df")),
 ("ramune",coat("#9fd2f7","#6eaee0","#fff3a0","#2f6fc4","#1f4b8d",e="#ffc2cf",b="#e2f3ff")),
 ("lavender",coat("#cbb6f7","#a48ade","#fff3a0","#6b46c9","#472c92",e="#ffc2dd",b="#efe7ff"))]
PUPILS=[(9,9),(9,10),(15,9),(15,10)]
EARS=[(5,1),(5,2),(6,2),(19,1),(19,2),(18,2)]
SHADE=[(6,3),(18,3),(8,16),(16,16),(8,17),(16,17),(7,19),(7,20),(17,19),(17,20),(8,21),(9,22),(12,21),(12,22),(16,21),(1,16),(2,16),(0,17),(3,17),(3,20),(4,21),(5,21)]
BELLY=[(10,16),(14,16),(9,17),(10,17),(14,17),(15,17),(9,18),(10,18),(14,18),(15,18),(9,19),(10,19),(14,19),(15,19),(10,20),(11,20),(13,20),(14,20)]
PATCH=dict(g=[(4,0),(5,0),(6,0),(4,1),(6,1),(7,1),(8,1),(4,2),(7,2),(8,2),(9,2),(5,3),(6,3),(7,3),(8,3),(9,3),(5,4),(6,4),(7,4),(8,4),(9,4),(6,5),(7,5),(8,5),(6,6),(7,6),(15,18),(16,18),(16,19),(17,19),(16,20),(17,20)],
           d=[(18,0),(19,0),(20,0),(16,1),(17,1),(18,1),(20,1),(15,2),(16,2),(17,2),(20,2),(16,3),(17,3),(18,3),(19,3),(16,4),(17,4),(18,4),(17,5),(18,5),(0,17),(1,16),(2,16),(1,17),(2,17),(0,18),(3,17)])
STRIPES=[(11,2),(13,2),(12,3),(12,4),(5,8),(19,8),(7,18),(17,18),(8,19),(16,19),(8,20),(16,20)]
def dress(name,c):
    def g18(v):
        g=GRID(v)
        if not c: return g
        def put(l,ch):
            for x,y in l:
                if g[y][x]=="k": g[y][x]=ch
        put(PUPILS,"p"); 
        if name=="calico": put(PATCH["g"],"g"); put(PATCH["d"],"d")
        for x,y in EARS:
            if g[y][x]!=".": g[y][x]="e"
        if name=="ginger": put(STRIPES,"s")
        put(BELLY,"b"); put(SHADE,"s"); return g
    small=[list(r) for r in SMALL]
    if c:
        for x,y in((5,6),(5,7),(10,6),(10,7)): small[y][x]="p"
        for x,y in((3,2),(12,2)): small[y][x]="e"
        for x,y in((4,14),(4,13),(11,13),(11,14),(5,15),(10,15)): small[y][x]="b"
        if name=="calico":
            for x,y in((3,1),(2,1),(2,2),(4,2),(5,2),(2,3),(3,3),(4,3),(5,3),(2,4),(3,4),(4,4)): small[y][x]="g"
            for x,y in((13,1),(12,1),(13,2),(11,2),(10,2),(13,3),(12,3),(11,3),(10,3),(13,4),(12,4)): small[y][x]="d"
    cat.COL.clear(); cat.COL.update(BASE); cat.COL.update(c or {}); cat.grid=g18; cat.SMALL=small
sheet=Image.new("RGBA",(sum(SIZES),64*len(CATS)))
for i,(name,c) in enumerate(CATS):
    dress(name,c); x=0
    for n in SIZES: im=cat.icon(n); sheet.paste(im,(x,64*i)); x+=n
if __name__=="__main__":
    colours=sorted({p for _,p in sheet.getcolors(9999)},key=lambda p:p[3]) # the clear one first
    q=Image.new("P",sheet.size); q.putpalette([v for p in colours for v in p[:3]]); q.putdata([colours.index(p) for p in sheet.getdata()])
    q.save(sys.argv[1],optimize=True,transparency=0)
    assert Image.open(sys.argv[1]).convert("RGBA").tobytes()==sheet.tobytes(),"colours changed"
    if len(sys.argv)>2:
        o=Image.new("RGB",(8*190+10,2*250),"#1c1c1f"); o.paste("#f3f3f3",(0,250,o.width,500))
        for i,(name,c) in enumerate(CATS):
            dress(name,c)
            for y in(0,250):
                z=cat.icon(48); z=z.resize((144,144),0); o.paste(z,(10+i*190,y+10),z); x=10+i*190
                for n in(32,24,16): z=cat.icon(n); o.paste(z,(x,y+190),z); x+=n+12
        o.save(sys.argv[2])
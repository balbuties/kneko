# The four colour sets, each with a night and a day version:  python sketches/sets.py css|rust|preview
# Every text keeps 4.5:1 on every surface. The day version starts from the light theme.
import colorsys,sys
# hue by day and by night, how strong the colour is by day and by night, accent
SETS=dict(sakura=(340,326,1,1.2,"#f27aa5"),matcha=(105,145,.6,.75,"#6fbf73"),ramune=(207,216,1,1.35,"#58aee8"),lavender=(262,262,1,1.25,"#a98bf0"))
def hsl(h,s,l): return "#%02x%02x%02x"%tuple(round(v*255) for v in colorsys.hls_to_rgb(h/360,l/100,s/100))
def lum(c): return sum(w*(v/12.92 if v<=.03928 else ((v+.055)/1.055)**2.4) for w,v in zip((.2126,.7152,.0722),(int(c[i:i+2],16)/255 for i in(1,3,5))))
def ratio(a,b): a,b=sorted((lum(a),lum(b)),reverse=True); return (a+.05)/(b+.05)
NAMES="chrome page sidebar surface input card-inset elevated hover active".split()
NIGHT=[(20,10.5),(20,9),(20,11.5),(19,15),(19,13),(19,12),(19,18.5),(20,20),(21,25)]
DAY=[(72,92.5),(78,96.5),(74,94),(0,100),(0,100),(75,95.5),(0,100),(62,89.5),(58,84.5)]
def make(h,day,k=1):
    v={n:hsl(h,s*k,l) for n,(s,l) in zip(NAMES,DAY if day else NIGHT)}
    v["text-primary"]=hsl(h,38,15) if day else hsl(h,45,94)
    def text(l,step,sat,need):
        while min(ratio(hsl(h,sat,l),v[n]) for n in NAMES[:-1])<need: l+=step
        return hsl(h,sat,l)
    v["text-secondary"]=text(33,-1,24,6.5) if day else text(68,1,18,6.5)
    v["text-tertiary"]=text(48,-1,18,4.6) if day else text(50,1,13,4.6)
    return v
def rgb(c): return ", ".join(str(int(c[i:i+2],16)) for i in(1,3,5))
if __name__=="__main__":
    for name,(hd,hn,kd,kn,accent) in SETS.items():
        for day in(False,True):
            h=hd if day else hn; v=make(h,day,kd if day else kn); id=name+("-light" if day else "")
            assert all(ratio(v["text-primary"],v[n])>=7 for n in NAMES),id
            if sys.argv[1]=="css":
                print(f':root[data-theme="{id}"] {{'); 
                if not day: print("  color-scheme: dark;")
                for n in NAMES: print(f"  --bg-{n}: {v[n]};")
                b=rgb(hsl(h,40,20) if day else hsl(h,60,88))
                print(f"  --border-rgb: {b};\n  --border-subtle: rgba({b}, {'0.10' if day else '0.09'});\n  --border-strong: rgba({b}, {'0.20' if day else '0.17'});")
                for n in("primary","secondary","tertiary"): print(f"  --text-{n}: {v['text-'+n]};")
                print("}\n")
                if day: # her page on the New Tab, which has a day and a night of its own
                    print(f':root:is([data-theme="{name}"], [data-theme="{name}-light"]) {{')
                    for w,h,v in(("day",hd,make(hd,True,kd)),("night",hn,make(hn,False,kn))):
                        d=w=="day"
                        for n,c in(("",v["page"]),("-text",v["text-primary"]),("-soft",v["text-secondary"]),("-surface","#fffdfb" if d else v["elevated"]),("-hover",v["hover"]),("-line",hsl(h,45*kd,86) if d else hsl(h,20,30)),("-line-strong",hsl(h,40*kd,72) if d else hsl(h,22,44)),("-accent",hsl(h,55,46) if d else accent)): print(f"  --scene-{w}{n}: {c};")
                    print("}\n")
            elif sys.argv[1]=="rust":
                x=lambda c:"("+", ".join("0x"+c[i:i+2] for i in(1,3,5))+")"
                print(f"            Self::{name.title()}{'Light' if day else ''} => ({x(v['chrome'])}, {x(v['text-primary'])}, {str(not day).lower()}),")
            else:
                sel=f'.theme-preview[data-theme-preview="{name}"]'
                print((f':root[data-polarity="light"] {sel}' if day else sel)+f" {{\n  --tp-bg: {v['chrome']};\n  --tp-tab: {v['elevated']};\n  --tp-omni: {v['input']};\n  --tp-border: rgba({rgb(hsl(h,40,20) if day else hsl(h,60,88))}, 0.14);\n  --tp-ink: {v['text-primary']};\n  --tp-accent: {accent};\n}}\n")
#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (56, 189, 248)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Fermented Drinks Lab'
SUB = 'Kombucha, kefir and tepache — timing, sugar and fizz, with honest safety notes.'
STATS = [('Sugar total (g)', 140), ('Starter (ml)', 200), ('Ready from (days)', 5), ('Progress (%)', 98.5)]
MOTIF = 'bottle'
N = 1971

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    if MOTIF == "terraces":
        cols=[ACC,(45,212,191),(250,204,21),(217,119,6),(132,204,22)]
        for i in range(5):
            w=(300-i*44)*s; y=cy+(-70+i*34)*s
            d.rounded_rectangle([cx-w/2,y,cx+w/2,y+26*s],radius=8*s,fill=PANEL,outline=cols[i],width=3)
            for j in range(6-i):
                x=cx-w/2+(j+0.7)*(w/(6-i))
                d.ellipse([x-9*s,y+5*s,x+9*s,y+21*s],fill=cols[i])
    elif MOTIF == "bottle":
        d.rounded_rectangle([cx-34*s,cy-118*s,cx+34*s,cy-88*s],radius=8*s,fill=ACC)
        d.polygon([(cx-34*s,cy-88*s),(cx+34*s,cy-88*s),(cx+62*s,cy-30*s),(cx+62*s,cy+96*s),(cx-62*s,cy+96*s),(cx-62*s,cy-30*s)],fill=PANEL,outline=LINE,width=3)
        d.rectangle([cx-62*s,cy-6*s,cx+62*s,cy+96*s],fill=(14,42,64))
        for i in range(16):
            x=cx+(-44+(i*37)%88)*s; y=cy+(84-((i*29+int(phase*22))%82))*s; r=(4+(i%4)*2.4)*s
            d.ellipse([x-r,y-r,x+r,y+r],outline=ACC,width=max(2,int(2.4*s)))
    elif MOTIF == "crock":
        d.rounded_rectangle([cx-96*s,cy-92*s,cx+96*s,cy-70*s],radius=10*s,fill=ACC)
        d.polygon([(cx-82*s,cy-70*s),(cx+82*s,cy-70*s),(cx+70*s,cy+88*s),(cx-70*s,cy+88*s)],fill=PANEL,outline=LINE,width=3)
        d.ellipse([cx-58*s,cy-46*s,cx+58*s,cy-22*s],fill=ACC)
        d.rounded_rectangle([cx-16*s,cy+34*s,cx+16*s,cy+58*s],radius=6*s,fill=ACC)
        drip=(phase*14)%22
        d.ellipse([cx-5*s,cy+(62+drip)*s,cx+5*s,cy+(76+drip)*s],fill=ACC)
        for dx in (-48,0,48):
            d.line([cx+dx*s,cy-8*s,cx+dx*s,cy+22*s],fill=ACC,width=max(2,int(4*s)))
    elif MOTIF == "branch":
        pts=[(cx+(-130+i*16)*s,cy+(60-i*9+8*math.sin(i/2+phase))*s) for i in range(17)]
        d.line(pts,fill=(101,163,13),width=max(3,int(6*s)))
        for i in range(8):
            x=cx+(-104+i*30)*s; y=cy+(46-i*15)*s
            d.ellipse([x-16*s,y-30*s,x+16*s,y+2*s],fill=(132,204,22))
            d.ellipse([x+8*s,y+4*s,x+30*s,y+34*s],fill=(63,98,18))
        for i,dx in enumerate((-70,-8,56)):
            y=cy+(58+((phase*10+i*7)%16))*s
            d.polygon([(cx+dx*s,y-16*s),(cx+(dx-9)*s,y+8*s),(cx+(dx+9)*s,y+8*s)],fill=ACC)
            d.ellipse([cx+(dx-9)*s,y-2*s,cx+(dx+9)*s,y+16*s],fill=ACC)
    elif MOTIF == "honeycomb":
        amber=(245,158,11)
        for r in range(3):
            for c in range(5):
                x=cx+(-116+c*58+(29 if r%2 else 0))*s; y=cy+(-72+r*52)*s; rad=30*s
                pts=[(x+rad*math.cos(math.radians(60*k+30)),y+rad*math.sin(math.radians(60*k+30))) for k in range(6)]
                fill=amber if (r*5+c)%4==0 else PANEL
                d.polygon(pts,fill=fill,outline=ACC,width=3)
        drip=(phase*12)%20
        d.ellipse([cx-6*s,cy+(86+drip)*s,cx+6*s,cy+(104+drip)*s],fill=amber)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44 if full else 34, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:74], font=font(21), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()

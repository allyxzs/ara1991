#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (56, 189, 248)
BG, PANEL, LINE, TXT, MUT = (10,14,22), (22,32,47), (43,58,85), (234,240,250), (159,176,199)
TITLE = 'Campfire Cooking Notebook'
SUB = 'Campfire meals, coals and cast iron — a notebook that respects the fire.'
STATS = [('Servings', 4), ('Coals needed (kg)', 1.9), ('Cook (min)', '12-20'), ('Wind (km/h)', 8)]
MOTIF = 'skillet'
N = 1991

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    if MOTIF == "blanket":
        for r in range(4):
            for c in range(8):
                x, y = cx+(-240+c*60)*s, cy+(-70+r*36)*s
                col = ACC if (r+c) % 2 == 0 else (240,240,235)
                d.rectangle([x, y, x+60*s, y+36*s], fill=tuple(int(v*0.55) for v in col))
        bx, by = cx-70*s+6*s*math.sin(phase*1.3), cy-120*s+4*s*math.cos(phase)
        d.arc([bx, by, bx+140*s, by+90*s], 180, 360, fill=ACC, width=max(3,int(8*s)))
        d.polygon([(bx-14*s,by+44*s),(bx+154*s,by+44*s),(bx+132*s,by+120*s),(bx+8*s,by+120*s)], fill=PANEL, outline=ACC, width=4)
        for i in range(5):
            d.line([bx+(6+i*30)*s, by+52*s, bx+(2+i*30)*s, by+114*s], fill=LINE, width=3)
        sx=cx+(150+14*math.sin(phase))*s; d.ellipse([sx, cy-96*s, sx+46*s, cy-50*s], fill=(250,204,21))
    elif MOTIF == "skillet":
        d.ellipse([cx-150*s, cy-150*s, cx+150*s, cy+150*s], fill=(16,22,34), outline=ACC, width=6)
        d.ellipse([cx-112*s, cy-112*s, cx+112*s, cy+112*s], outline=LINE, width=3)
        d.rounded_rectangle([cx+138*s, cy-16*s, cx+300*s, cy+16*s], radius=14*s, fill=PANEL, outline=ACC, width=4)
        for i, dx in enumerate((-70,-24,24,70)):
            h = (86+26*math.sin(phase+i*1.7))*s
            d.polygon([(cx+(dx-20)*s,cy+58*s),(cx+(dx+20)*s,cy+58*s),(cx+dx*s,cy+58*s-h)], fill=ACC if i%2 else (249,115,22))
        for i in range(9):
            a = phase + i*0.9; x, y = cx+88*s*math.cos(a), cy+88*s*math.sin(a)
            d.ellipse([x-6*s,y-6*s,x+6*s,y+6*s], fill=(125,211,252))
    elif MOTIF == "gauge":
        d.pieslice([cx-170*s, cy-170*s, cx+170*s, cy+170*s], 180, 360, fill=PANEL, outline=ACC, width=6)
        for i in range(9):
            a = math.radians(180+i*22.5)
            d.line([cx+132*s*math.cos(a), cy+132*s*math.sin(a), cx+152*s*math.cos(a), cy+152*s*math.sin(a)], fill=MUT, width=4)
        a = math.radians(180+140+18*math.sin(phase))
        d.line([cx, cy, cx+128*s*math.cos(a), cy+128*s*math.sin(a)], fill=ACC, width=max(4,int(8*s)))
        d.ellipse([cx-16*s, cy-16*s, cx+16*s, cy+16*s], fill=ACC)
        d.rounded_rectangle([cx-150*s, cy+6*s, cx+150*s, cy+96*s], radius=16*s, fill=(16,26,42), outline=LINE, width=4)
        for i, dx in enumerate((-90,-30,30,90)):
            for j in range(3):
                yy = cy-(196+j*36+10*math.sin(phase+i+j))*s; x = cx+(dx+8*math.sin(phase+j+i))*s
                d.ellipse([x-9*s, yy-9*s, x+9*s, yy+9*s], outline=ACC, width=3)
    elif MOTIF == "basket":
        d.rounded_rectangle([cx-150*s, cy-150*s, cx+150*s, cy+130*s], radius=34*s, fill=(16,22,34), outline=ACC, width=6)
        d.rounded_rectangle([cx-104*s, cy-196*s, cx+104*s, cy-138*s], radius=20*s, fill=PANEL, outline=LINE, width=4)
        for r in range(5):
            for c in range(7):
                x, y = cx+(-108+c*36)*s, cy+(-96+r*42)*s
                d.ellipse([x-8*s, y-8*s, x+8*s, y+8*s], fill=ACC if (r*7+c+int(phase)) % 5 == 0 else LINE)
        for i in range(6):
            x = cx+(-120+i*48)*s
            d.line([x, cy+150*s, x+16*s*math.sin(phase+i), cy+196*s], fill=ACC, width=4)
    elif MOTIF == "bath":
        d.rounded_rectangle([cx-190*s, cy-130*s, cx+190*s, cy+150*s], radius=22*s, fill=(16,26,42), outline=LINE, width=5)
        wl = cy-30*s+6*s*math.sin(phase)
        d.rounded_rectangle([cx-182*s, wl, cx+182*s, cy+142*s], radius=16*s, fill=tuple(int(v*0.4) for v in ACC))
        d.rounded_rectangle([cx+96*s, cy-210*s, cx+168*s, cy+110*s], radius=18*s, fill=PANEL, outline=ACC, width=5)
        d.ellipse([cx+112*s, cy-188*s, cx+152*s, cy-148*s], outline=ACC, width=4)
        for i in range(14):
            x = cx+(-150+(i*53)%290)*s; y = cy+(120-((i*37+int(phase*30))%150))*s
            d.ellipse([x-6*s, y-6*s, x+6*s, y+6*s], outline=(224,242,254), width=2)
        d.rounded_rectangle([cx-130*s, cy+16*s, cx+40*s, cy+96*s], radius=14*s, outline=(224,242,254), width=3)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(42 if full else 32, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:76], font=font(20), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.54), 1.25 if full else 0.95, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(36, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(15, True), fill=MUT)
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

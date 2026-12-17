#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#fb923c"; ACCENT2="#facc15"; HERO="split"; TITLE="ARA 1159 · Kids Gradual Plans"; CARDS=[('FINAL SESSION', '25 min'), ('TOTAL PRACTICE', '497.7 min'), ('MILESTONES', '2')]
def font(size,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),(10,12,20)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=(10+8*y//H,12+10*y//H,20+16*y//H))
    d.ellipse([-200,-240,430,330],fill=hx(ACCENT)+(60,))
    d.ellipse([830,430,1370,910],fill=hx(ACCENT2)+(48,))
    d.rounded_rectangle([48,36,620,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),TITLE,font=font(26,True),fill=(245,248,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72
        d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(16,19,28) if i==0 else (225,235,245))
    d.rounded_rectangle([48,150,700,690],32,fill=(255,255,255,16),outline=(255,255,255,50),width=2)
    if HERO=="split":
        d.line([(374,180),(374,660)],fill=(255,255,255,70),width=3)
        for i in range(6):
            h=60+i*52*(0.85+0.15*t); x=90+i*44
            d.rounded_rectangle([x,620-h,x+32,620],8,fill=hx(ACCENT) if i%2==0 else hx(ACCENT2))
        d.text((410,250),"25",font=font(110,True),fill=hx(ACCENT))
        d.text((415,380),"min / session",font=font(28,True),fill=(240,245,255))
        d.text((415,440),"8 weeks - gentle ramp",font=font(24),fill=(200,212,228))
    elif HERO=="orbits":
        cx,cy=374,420
        for r in (80,140,205):
            d.ellipse([cx-r,cy-r,cx+r,cy+r],outline=hx(ACCENT)+(200,),width=3)
        for i,r in enumerate((80,140,205)):
            a=t*6.28+i*2.1; x=cx+r*math.cos(a); y=cy+r*math.sin(a)
            d.ellipse([x-16,y-16,x+16,y+16],fill=hx(ACCENT2),outline=(255,255,255),width=3)
        d.text((cx-58,cy-48),"88",font=font(84,True),fill=(255,255,255))
        d.text((cx-52,cy+44),"/ 100",font=font(26,True),fill=hx(ACCENT))
    elif HERO=="hex":
        for row in range(3):
            for col in range(4):
                cx=150+col*150+(75 if row%2 else 0); cy=270+row*140
                pts=[(cx+62*math.cos(math.radians(60*k+30)),cy+62*math.sin(math.radians(60*k+30))) for k in range(6)]
                d.polygon(pts,fill=hx(ACCENT)+(190,) if (row+col)%3==0 else (255,255,255,26),outline=hx(ACCENT),width=3)
        d.text((120,610),"plain words, no jargon",font=font(30,True),fill=(240,248,255))
    else:  # petals
        cx,cy=374,420
        for i in range(8):
            a=math.radians(i*45+t*18); x=cx+130*math.cos(a); y=cy+130*math.sin(a)
            d.ellipse([x-62,y-38,x+62,y+38],fill=hx(ACCENT)+(150,),outline=hx(ACCENT2),width=3)
        d.ellipse([cx-78,cy-78,cx+78,cy+78],fill=(255,255,255,235))
        d.text((cx-46,cy-34),"4.2",font=font(56,True),fill=(90,20,50))
    for i,(lab,val) in enumerate(CARDS):
        y=150+i*182
        d.rounded_rectangle([732,y,1152,y+158],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+24),lab,font=font(19,True),fill=hx(ACCENT))
        d.text((762,y+62),val,font=font(40,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()

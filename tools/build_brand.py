from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
import os, sys
# Usage : python3 tools/build_brand.py chemin/vers/Geist-Medium.ttf
# (Geist : https://github.com/vercel/geist-font, licence OFL)
OUT="brand/svg"; os.makedirs(OUT,exist_ok=True)
INK,OFF,AMB,AMB_D="#141415","#EDEDED","#F2B547","#E6A02A"
# ---- symbole : 7 cellules sur une grille 3x3 (cellule 60, gouttière 12, marge 26) ----
S,G,M,RX=60,12,26,9
CELLS=[(0,0),(0,1),(0,2),(2,0),(2,1),(2,2)]; CENTER=(1,1)
def cells(fill,center,inset=0):
    r=[]
    for c,rw in CELLS+[CENTER]:
        x=M+c*(S+G)+inset; y=M+rw*(S+G)+inset; s=S-2*inset
        f=center if (c,rw)==CENTER else fill
        r.append(f'<rect x="{x}" y="{y}" width="{s}" height="{s}" rx="{RX-inset}" fill="{f}"/>')
    return "".join(r)
def svg(vb,body,title="Hyperion"):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}" role="img" aria-label="{title}"><title>{title}</title>{body}</svg>\n'
def w(name,txt): open(f"{OUT}/{name}","w").write(txt)
w("symbole-couleur-clair.svg",svg("0 0 256 256",cells(INK,AMB_D)))
w("symbole-couleur-sombre.svg",svg("0 0 256 256",cells(OFF,AMB,inset=1)))   # version inversée affinée de 1 unité
w("symbole-noir.svg",svg("0 0 256 256",cells("#000000","#000000")))
w("symbole-blanc.svg",svg("0 0 256 256",cells("#FFFFFF","#FFFFFF",inset=1)))
# ---- coupe petite taille : dessinée au pixel sur 16x16 (cellules 4 px, gouttières 2 px) ----
def px(fill,center,bg=None):
    b=f'<rect width="16" height="16" fill="{bg}"/>' if bg else ""
    r="".join(f'<rect x="{c*6}" y="{rw*6}" width="4" height="4" fill="{center if (c,rw)==CENTER else fill}"/>' for c,rw in CELLS+[CENTER])
    return b+r
w("symbole-16px.svg",svg("0 0 16 16",px(INK,AMB_D)))
w("favicon.svg",svg("-2 -2 20 20",f'<rect x="-2" y="-2" width="20" height="20" rx="4" fill="{INK}"/>'+px(OFF,AMB)))
# ---- mot-symbole : Geist Medium vectorisé, approche resserrée ----
font=TTFont(sys.argv[1] if len(sys.argv) > 1 else "Geist-Medium.ttf")
gs=font.getGlyphSet(); cmap=font.getBestCmap(); upm=font["head"].unitsPerEm
cap=font["OS/2"].sCapHeight
def word(text,track=-0.02):
    x=0; paths=[]
    for ch in text:
        g=cmap[ord(ch)]; pen=SVGPathPen(gs)
        gs[g].draw(TransformPen(pen,(1,0,0,-1,x,0)))
        paths.append(pen.getCommands()); x+=gs[g].width+track*upm
    return " ".join(paths), x-track*upm
wp,ww=word("Hyperion")
# hauteur de capitale du mot = 0,62 × hauteur visible du symbole (204)
VIS=3*S+2*G
def wordmark_group(fill,cap_target,x0,base):
    k=cap_target/cap
    return f'<path transform="translate({x0:.2f} {base:.2f}) scale({k:.5f})" d="{wp}" fill="{fill}"/>', ww*k
def lockups(fill,center,inset,suffix):
    sym=cells(fill,center,inset)
    capT=VIS*0.4
    # horizontal : symbole, espace = une cellule, mot aligné sur l'axe optique
    g,wlen=wordmark_group(fill,capT,M+VIS+S,M+VIS/2+capT/2)
    W=M+VIS+S+wlen+M
    w(f"logo-horizontal-{suffix}.svg",svg(f"0 0 {W:.0f} 256",sym+g))
    # empilé : mot centré sous le symbole, espace = une cellule
    capS=VIS*0.25; k=capS/cap; wl=ww*k
    Wst=max(256,wl+2*M); dx=(Wst-256)/2
    base=M+VIS+S*0.9+capS
    g2=f'<path transform="translate({(Wst-wl)/2:.2f} {base:.2f}) scale({k:.5f})" d="{wp}" fill="{fill}"/>'
    w(f"logo-empile-{suffix}.svg",svg(f"0 0 {Wst:.0f} {base+M:.0f}",f'<g transform="translate({dx:.2f} 0)">{sym}</g>'+g2))
    # mot seul
    g3,wl3=wordmark_group(fill,100,0,100)
    w(f"mot-symbole-{suffix}.svg",svg(f"-4 -4 {wl3+8:.0f} {100*1.36+8:.0f}",g3))
lockups(INK,AMB_D,0,"clair"); lockups(OFF,AMB,1,"sombre"); lockups("#000000","#000000",0,"noir")
# icône d'application (tuile sombre)
w("icone-app.svg",svg("0 0 512 512",f'<rect width="512" height="512" rx="112" fill="{INK}"/><g transform="translate(96 96) scale(1.25)">{cells(OFF,AMB,1)}</g>'))
print("brand/svg régénéré")

"""Myanglish Translator logo builder.

Usage: python build_logo.py <out-dir> <path/to/Nunito[wght].ttf>
Needs: skia-pathops, fonttools

Geometry: two cards. Back card (Teal) carries a plain Latin m (knocked out);
front card (Mint) carries the Myanglish Keyboard looped-m mark (Teal).
All glyphs use the keyboard system: 30-unit stroke, round caps, radii 15/18/48/41.
"""
import os, sys
import pathops
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.basePen import BasePen

OUT = sys.argv[1]; FONT = sys.argv[2]
os.makedirs(OUT, exist_ok=True)
TEAL, MINT, INK, WHITE = "#006A60", "#9CF2E4", "#00201C", "#FFFFFF"
K = 0.5522847498  # circle bezier constant

# ---------------------------------------------------------------- primitives (pathops)
def P(): return pathops.Path()
def circle(cx, cy, r):
    p = P(); k = K * r
    p.moveTo(cx + r, cy)
    p.cubicTo(cx + r, cy + k, cx + k, cy + r, cx, cy + r)
    p.cubicTo(cx - k, cy + r, cx - r, cy + k, cx - r, cy)
    p.cubicTo(cx - r, cy - k, cx - k, cy - r, cx, cy - r)
    p.cubicTo(cx + k, cy - r, cx + r, cy - k, cx + r, cy)
    p.close(); return p
def rect(x0, y0, x1, y1):
    p = P(); p.moveTo(x0, y0); p.lineTo(x1, y0); p.lineTo(x1, y1); p.lineTo(x0, y1); p.close(); return p
def halfdisc(cx, cy, r):  # upper half disc
    p = P(); k = K * r
    p.moveTo(cx - r, cy)
    p.cubicTo(cx - r, cy - k, cx - k, cy - r, cx, cy - r)
    p.cubicTo(cx + k, cy - r, cx + r, cy - k, cx + r, cy)
    p.close(); return p
def op(a, b, o): return pathops.op(a, b, o)
def union(*ps):
    acc = P()
    for p in ps: acc = op(acc, p, pathops.PathOp.UNION)
    return acc
def diff(a, b): return op(a, b, pathops.PathOp.DIFFERENCE)
def arch(cx, cy, R, r): return diff(halfdisc(cx, cy, R), halfdisc(cx, cy, r))
def ring(cx, cy, R, r): return diff(circle(cx, cy, R), circle(cx, cy, r))
def card(x0, y0, x1, y1, r, sharp):
    parts = [rect(x0 + r, y0, x1 - r, y1), rect(x0, y0 + r, x1, y1 - r)]
    corners = {"tl": (x0, y0), "tr": (x1 - 2 * r, y0), "bl": (x0, y1 - 2 * r), "br": (x1 - 2 * r, y1 - 2 * r)}
    for k, (cx, cy) in corners.items():
        parts.append(rect(cx, cy, cx + 2 * r, cy + 2 * r) if k == sharp else circle(cx + r, cy + r, r))
    return union(*parts)
def transform(path, sc, tx, ty):
    out = P(); pen = TransformPen(out.getPen(), (sc, 0, 0, sc, tx, ty)); path.draw(pen); return out
def place(path, bb, cx, cy, size):
    w, h = bb[2] - bb[0], bb[3] - bb[1]; sc = size / max(w, h)
    return transform(path, sc, cx - (bb[0] + w / 2) * sc, cy - (bb[1] + h / 2) * sc)

# ---------------------------------------------------------------- glyphs (keyboard units)
LATIN_M = union(circle(50, 196, 15), rect(35, 122, 65, 196), arch(83, 122, 48, 18), rect(101, 122, 131, 196),
                circle(116, 196, 15), arch(149, 122, 48, 18), rect(167, 122, 197, 196), circle(182, 196, 15))
LATIN_M_BB = (35, 74, 197, 211)
def looped_m(small=False):
    body = union(circle(50, 196, 15), rect(35, 122, 65, 196), arch(83, 122, 48, 18), rect(101, 122, 131, 196),
                 circle(116, 196, 15), arch(149, 122, 48, 18), rect(167, 122, 197, 176), circle(156, 176, 41))
    return body if small else diff(body, circle(156, 176, 11))
LOOPED_BB = (35, 74, 197, 217)

# ---------------------------------------------------------------- symbol (256 canvas)
GAP = 8
BACK = (20, 20, 156, 156); FRONT = (100, 100, 236, 236); R = 30
def symbol(small=False):
    back = card(*BACK, R, "bl"); front = card(*FRONT, R, "br")
    back = diff(back, card(FRONT[0] - GAP, FRONT[1] - GAP, FRONT[2] + GAP, FRONT[3] + GAP, R + GAP, "br"))
    if not small:
        back = diff(back, place(LATIN_M, LATIN_M_BB, 88, 86, 80))
    mark = place(looped_m(small), LOOPED_BB, 168, 167, 96 if small else 84)
    return back, front, mark

def d(path):  # SVG path data
    pen_cmds = []
    class Pen(BasePen):
        def _moveTo(self, p): pen_cmds.append(f"M{p[0]:.2f},{p[1]:.2f}")
        def _lineTo(self, p): pen_cmds.append(f"L{p[0]:.2f},{p[1]:.2f}")
        def _curveToOne(self, a, b, c): pen_cmds.append(f"C{a[0]:.2f},{a[1]:.2f} {b[0]:.2f},{b[1]:.2f} {c[0]:.2f},{c[1]:.2f}")
        def _qCurveToOne(self, a, b): pen_cmds.append(f"Q{a[0]:.2f},{a[1]:.2f} {b[0]:.2f},{b[1]:.2f}")
        def _closePath(self): pen_cmds.append("Z")
    path.draw(Pen(None)); return "".join(pen_cmds)
def svg(vw, vh, body, title="Myanglish Translator logo"):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vw:.0f} {vh:.0f}" width="{vw:.0f}" height="{vh:.0f}">'
            f'<title>{title}</title>{body}</svg>\n')
def pth(path, fill): return f'<path fill="{fill}" d="{d(path)}"/>'
def write(name, text): open(os.path.join(OUT, name), "w").write(text)

def colour_body(sym, back=TEAL, front=MINT, mark=TEAL):
    b, f, m = sym; return pth(b, back) + pth(f, front) + pth(m, mark)
def one_colour(sym):
    b, f, m = sym; return union(b, diff(f, m))

full, small = symbol(), symbol(True)
write("translator-symbol.svg", svg(256, 256, colour_body(full)))
write("translator-symbol-small.svg", svg(256, 256, colour_body(small)))
for tag, c in [("black", "#000000"), ("white", WHITE), ("teal", TEAL)]:
    write(f"translator-symbol-{tag}.svg", svg(256, 256, pth(one_colour(full), c)))
    write(f"translator-symbol-small-{tag}.svg", svg(256, 256, pth(one_colour(small), c)))

# ---------------------------------------------------------------- wordmark (Nunito, outlined)
font = TTFont(FONT)
def instance(wght):
    return instantiateVariableFont(TTFont(FONT), {"wght": wght})
F800, F600 = instance(800), instance(600)
def word(f, text, size, x0, base, track=-0.01):
    gs, cmap, upm, hm = f.getGlyphSet(), f.getBestCmap(), f["head"].unitsPerEm, f["hmtx"]
    s = size / upm; x = 0; out = P()
    for ch in text:
        g = cmap[ord(ch)]
        if ch != " ":
            tmp = P(); gs[g].draw(TransformPen(tmp.getPen(), (s, 0, 0, -s, x0 + x, base))); out = union(out, tmp)
        x += hm[g][0] * s + track * size
    return out, x
XH = F800["OS/2"].sxHeight; UPM = F800["head"].unitsPerEm
INK_H = 216  # symbol ink height (20..236)
def lockup(sym_fill, word1, word2, stack=False):
    size = 0.30 * INK_H * UPM / XH
    if not stack:
        gap = 0.22 * INK_H; x = 236 + gap; base = 128 + 0.5 * size * XH / UPM
        w1, a = word(F800, "myanglish", size, x, base)
        w2, b = word(F600, "translator", size, x + a + 0.24 * size, base)
        vw = x + a + 0.24 * size + b + 20
        return svg(vw, 256, sym_fill + pth(w1, word1) + pth(w2, word2))
    size2 = size * 0.70
    _, a = word(F800, "myanglish", size2, 0, 0); _, b = word(F600, "translator", size2, 0, 0)
    vw = max(256, max(a, b) + 40); sx = (vw - 256) / 2
    line = size2 * 1.05
    base = 252 + size2 * 0.74
    w1, _ = word(F800, "myanglish", size2, (vw - a) / 2, base)
    w2, _ = word(F600, "translator", size2, (vw - b) / 2, base + line)
    vh = base + line + size2 * 0.28 + 20
    body = f'<g transform="translate({sx:.2f} 0)">{sym_fill}</g>' + pth(w1, word1) + pth(w2, word2)
    return svg(vw, vh, body)
oc = one_colour(full)
variants = [("", colour_body(full), INK, TEAL), ("-black", pth(oc, "#000000"), "#000000", "#000000"),
            ("-white", pth(oc, WHITE), WHITE, WHITE)]
for tag, sym_body, c1, c2 in variants:
    write(f"translator-horizontal{tag}.svg", lockup(sym_body, c1, c2))
    write(f"translator-stacked{tag}.svg", lockup(sym_body, c1, c2, True))

# ---------------------------------------------------------------- Android adaptive icon (108 dp)
def android(paths):
    body = "".join(f'    <path android:fillColor="{c}" android:pathData="{d(p)}" />\n' for p, c in paths)
    return ('<?xml version="1.0" encoding="utf-8"?>\n<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
            '    android:width="108dp" android:height="108dp"\n    android:viewportWidth="108" android:viewportHeight="108">\n'
            + body + '</vector>\n')
SZ = 50  # mark side; sharp corner sits at r≈35.4 dp, inside the 36 dp visible circle mask
def to108(p): return place(p, (20, 20, 236, 236), 54, 53.5, SZ)
ad = os.path.join(OUT, "android"); os.makedirs(ad, exist_ok=True)
b, f, m = full
open(os.path.join(ad, "ic_launcher_foreground.xml"), "w").write(android([(to108(b), TEAL), (to108(f), MINT), (to108(m), TEAL)]))
open(os.path.join(ad, "ic_launcher_monochrome.xml"), "w").write(android([(to108(one_colour(small)), "#FFFFFF")]))
open(os.path.join(ad, "ic_launcher_background.xml"), "w").write(android([(rect(0, 0, 108, 108), "#FFFFFF")]))
print("ok")

# ---------------------------------------------------------------- in-app vectors (256 viewport, used in Compose)
def android256(paths):
    body = "".join(f'    <path android:fillColor="{c}" android:pathData="{d(p)}" />\n' for p, c in paths)
    return ('<?xml version="1.0" encoding="utf-8"?>\n<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
            '    android:width="48dp" android:height="48dp"\n    android:viewportWidth="256" android:viewportHeight="256">\n'
            + body + '</vector>\n')
b, f, m = full
open(os.path.join(ad, "ic_logo_symbol.xml"), "w").write(android256([(b, TEAL), (f, MINT), (m, TEAL)]))
open(os.path.join(ad, "ic_logo_symbol_white.xml"), "w").write(android256([(one_colour(full), "#FFFFFF")]))

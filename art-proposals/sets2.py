"""More themes: a richer stained glass, Art nouveau, Kupka, Klimt, azulejos, pixels."""
from sets import *
import math
F = lambda v: f'{v:.2f}'.rstrip('0').rstrip('.')
def P(d, fill='none', stroke='', w=0, extra=''):
    return f'<path d="{d}" fill="{fill}"' + (f' stroke="{stroke}" stroke-width="{w}" stroke-linejoin="round" stroke-linecap="round"' if stroke else '') + (f' {extra}' if extra else '') + '/>'
def C(x, y, r, fill='none', stroke='', w=0, extra=''):
    return f'<circle cx="{F(x)}" cy="{F(y)}" r="{F(r)}" fill="{fill}"' + (f' stroke="{stroke}" stroke-width="{w}"' if stroke else '') + (f' {extra}' if extra else '') + '/>'
def at(x, y, body, k=1, rot=0): return f'<g transform="translate({F(x)} {F(y)})' + (f' rotate({rot})' if rot else '') + (f' scale({k})' if k != 1 else '') + f'">{body}</g>'
def sector(cx, cy, r0, r1, a0, a1):
    p = lambda r, a: f'{F(cx + r * math.sin(math.radians(a)))} {F(cy - r * math.cos(math.radians(a)))}'
    big = 1 if a1 - a0 > 180 else 0
    if r0 == 0: return f'M{F(cx)} {F(cy)} L{p(r1, a0)} A{r1} {r1} 0 {big} 1 {p(r1, a1)}Z'
    return f'M{p(r0, a0)} L{p(r1, a0)} A{r1} {r1} 0 {big} 1 {p(r1, a1)} L{p(r0, a1)} A{r0} {r0} 0 {big} 0 {p(r0, a0)}Z'
def spiral(cx, cy, r, turns, start=0, flip=1):
    n = int(turns * 10); pts = [(cx + flip * r * (1 - i / n) * math.cos(start + i * 2 * math.pi / 10), cy + r * (1 - i / n) * math.sin(start + i * 2 * math.pi / 10)) for i in range(n)]
    d = f'M{F(pts[0][0])} {F(pts[0][1])}'
    for i in range(1, len(pts) - 1): d += f' Q{F(pts[i][0])} {F(pts[i][1])} {F((pts[i][0] + pts[i+1][0]) / 2)} {F((pts[i][1] + pts[i+1][1]) / 2)}'
    return d
def rimmed(shapes, rim, w=2.6):
    """Shapes (path, fill) with one outline round them all."""
    return f'<g fill="{rim}" stroke="{rim}" stroke-width="{w}" stroke-linejoin="round">' + ''.join(f'<path d="{d}"/>' for d, _ in shapes) + '</g>'

# ---------------------------------------------------------------- Stained glass, with painted detail
LD = '#14100e'
G2 = {'fire': dict(a='#ffd76a', b='#f6a91f', c='#fff0b8', m='#e23a1c', d='#9c1414', l='#ff7d45', bead=('#c22318', '#ffb62e')),
      'ice': dict(a='#dff4ff', b='#9fd4f3', c='#ffffff', m='#2c78dc', d='#123c90', l='#6fb4f7', bead=('#1a4fae', '#cfeeff'))}
SHINE = '<defs><radialGradient id="s" cx=".3" cy=".22" r=".95"><stop offset="0" stop-color="#fff" stop-opacity=".34"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".22"/></radialGradient></defs>'
for s in SIDES:
    g = G2[s]
    ring = ''.join(P(sector(32, 32, 22, 28.4, i * 22.5, i * 22.5 + 22.5), g['bead'][i % 2], LD, 1) for i in range(16))
    rays = ''.join(P(sector(32, 32, 0, 22, i * 45, i * 45 + 45), g['a'] if i % 2 else g['b'], LD, .9) for i in range(8))
    halo = SHINE + C(32, 32, 28.6, g['a'], LD, 2.4) + ring + rays
    end = C(32, 32, 28.4, 'url(#s)')
    L = lambda d, f, w=1.5: P(d, f, LD, w)
    fine = lambda d, w=.8, c=LD: P(d, 'none', c, w)
    robe = L('M9.6 47.6 C12 40 20 37.6 26 36.6 L38 36.6 C44 37.6 52 40 54.4 47.6 C49 55 41.4 60.4 32 60.4 C22.6 60.4 15 55 9.6 47.6Z', g['m'])
    folds = L('M26 36.6 L32 44 L38 36.6 L41 38 L36 60 L28 60 L23 38Z', g['d'], 1.2) + fine('M17 43 C19 48 19.6 52 19 55.6 M47 43 C45 48 44.4 52 45 55.6 M13.6 45 L15.4 52') + fine('M29.6 48 h4.8 M29.2 52 h5.6 M29 56 h6', 1, g['b'])
    face = L('M25.4 22 C25.4 16.4 38.6 16.4 38.6 22 L38 31 C36.6 36 34 38 32 38 C30 38 27.4 36 26 31Z', '#ffe6c2', 1.3) + P('M28 26.6 h2.6 M33.4 26.6 h2.6', 'none', LD, 1.3) + fine('M32 27.4 L31.2 31 h1.6 M30 33.6 C31.4 34.6 32.6 34.6 34 33.6')
    # 1: a footman, a wide-brimmed helmet and a spear
    one = L('M49 14 h2.6 V58 h-2.6Z', '#e9c37a', 1.1) + L('M50.3 3.6 L54.4 14.6 H46.2Z', '#f3f6f7', 1.2) + robe + folds + face + L('M22.4 22.6 C24 11.6 40 11.6 41.6 22.6Z', '#c9d2d8') + L('M17.4 23.6 C22 19.4 42 19.4 46.6 23.6 C42 26 22 26 17.4 23.6Z', '#eef2f4') + fine('M32 14.4 V20.6')
    put('pieces', 'glass', f'unit-{s}-1', halo + one + end)
    # 2: a knight, a closed helm, a cross and a shield
    helm = L('M22 18.6 C22 11 42 11 42 18.6 V33 C42 37 37 39.6 32 39.6 C27 39.6 22 37 22 33Z', '#d5dde2') + L('M22 22 H42 V26.4 H22Z', g['b'], 1.1) + P('M24 24.2 h6 M34 24.2 h6', 'none', LD, 2) + fine('M32 12.6 V39 M25.6 30 v5 M28.6 30 v6 M35.4 30 v6 M38.4 30 v5', 1)
    shield = L('M8.6 36.6 H29 V47 C29 53.6 23 57.6 18.8 59.6 C14.6 57.6 8.6 53.6 8.6 47Z', g['c']) + L('M16.6 36.6 h4.4 V43.6 H29 V48 H21 V58.6 L18.8 59.6 L16.6 58.6 V48 H8.6 V43.6 h8Z', g['m'], 1.1)
    put('pieces', 'glass', f'unit-{s}-2', halo + L('M47 9 h3.4 V34 H47Z', '#eef3f5', 1.1) + L('M42.6 33 h12.2 v3 H42.6Z', '#ffc93a', 1.1) + robe + folds + helm + shield + end)
    # 3: a crowned king, an ermine collar and a banner
    crown = L('M21.6 21 L19.6 8.6 L26.4 14.4 L32 5.6 L37.6 14.4 L44.4 8.6 L42.4 21 C38 18.8 26 18.8 21.6 21Z', '#ffc93a') + C(32, 16.4, 1.9, g['m'], LD, .9) + C(25.4, 17.4, 1.4, g['c'], LD, .8) + C(38.6, 17.4, 1.4, g['c'], LD, .8)
    beard = L('M25.8 29 C27.4 32 36.6 32 38.2 29 L37 36.6 L32 42.6 L27 36.6Z', '#a86b32', 1.1) + fine('M30 34 L31 39 M34 34 L33 39')
    ermine = L('M14 42.6 C20 38 26 37 27 36.4 L32 43.4 L37 36.4 C38 37 44 38 50 42.6 L46 48 C40 45.6 36 46.6 32 50.6 C28 46.6 24 45.6 18 48Z', '#fffdf5', 1.2) + P('M21 42 v2.6 M26.4 41.4 v2.8 M37.6 41.4 v2.8 M43 42 v2.6 M32 46 v2', 'none', LD, 1.3)
    flag = L('M48.4 6 h2.4 V56 h-2.4Z', '#e9c37a', 1) + L('M50.8 7 L61.4 11 L57 15.6 L60.4 21.6 L50.8 21.6Z', g['m'], 1.2) + fine('M52.4 14 h4.6', 1.2, g['b'])
    put('pieces', 'glass', f'unit-{s}-3', halo + flag + robe + folds + face + beard + crown + ermine + end)
    stones = ''.join(fine(f'M{22 + (j % 2) * 3} {y} H{42 - (j % 2) * 2} M{27 + (j % 2) * 5} {y} v5.4 M{36 - (j % 2) * 5} {y} v5.4', .8) for j, y in enumerate((29, 34.4, 39.8, 45.2)))
    put('pieces', 'glass', f'tower-{s}', halo + L('M46 8 V3 L54 5.6 L46 8.4', g['d'], 0.9).replace('M46 8 V3 L54 5.6 L46 8.4', 'M32 5 V.8 L39 2.6 L32 4.6') + L('M21.4 28 H42.6 L44 59 C36 61.6 28 61.6 20 59Z', g['m']) + stones + L('M17.6 17.6 h5.4 v4 h6 v-4 h6 v4 h6 v-4 h5.4 V29 H17.6Z', g['l']) + fine('M17.6 24.8 H46.4') + L('M20.4 17.6 L32 4.6 L43.6 17.6Z', g['d']) + fine('M26 17.6 L32 4.6 L38 17.6') + L('M28 60.4 V51 C28 46 36 46 36 51 V60.4Z', g['a'], 1.2) + L('M30.2 32 h3.6 v8 h-3.6Z', g['a'], 1.1) + end)
    rose = C(32, 29.6, 8, g['c'], LD, 1.4) + ''.join(P(sector(32, 29.6, 2.6, 7.4, i * 45, i * 45 + 45), g['m'] if i % 2 else g['b'], LD, .8) for i in range(8)) + C(32, 29.6, 2.4, g['a'], LD, .9)
    lancet = lambda x, y, w, h, f: L(f'M{x} {y+h} V{y+w} C{x} {y+w*.35} {x+w*.3} {y+.4} {x+w/2} {y} C{x+w*.7} {y+.4} {x+w} {y+w*.35} {x+w} {y+w} V{y+h}Z', f, 1)
    church = L('M5 60 V24 L11.6 4 L18.2 24 V60Z', g['m']) + L('M45.8 60 V24 L52.4 4 L59 24 V60Z', g['m']) + L('M5 24 L11.6 4 L18.2 24Z', g['d']) + L('M45.8 24 L52.4 4 L59 24Z', g['d']) + L('M18.2 60 V25 L32 12 L45.8 25 V60Z', g['l']) + L('M18.2 25 L32 12 L45.8 25 L32 19.4Z', g['d'], 1.2)
    put('pieces', 'glass', f'hq-{s}', SHINE + church + rose + lancet(8.6, 29, 6, 12, g['a']) + lancet(49.4, 29, 6, 12, g['a']) + lancet(8.6, 45, 6, 11, g['b']) + lancet(49.4, 45, 6, 11, g['b']) + lancet(25, 42, 14, 18, g['c']) + lancet(27.6, 46, 8.8, 14, g['d']) + fine('M32 46 V60 M5 42.6 H18.2 M45.8 42.6 H59') + P('M5 60 V24 L11.6 4 L18.2 24 L32 12 L45.8 24 L52.4 4 L59 24 V60Z', 'url(#s)'))
    picks = P('M14 50 L46 16 M50 50 L18 16', 'none', LD, 4.4) + P('M14 50 L46 16 M50 50 L18 16', 'none', '#d9a860', 2.2) + L('M10 24 C12 15 18 10.6 27 10.4 C21 13 17 17 14.6 23.4Z', '#e6edf0', 1.2) + L('M54 24 C52 15 46 10.6 37 10.4 C43 13 47 17 49.4 23.4Z', '#e6edf0', 1.2)
    gem = L('M17 31 L24.6 21 H39.4 L47 31 L32 52Z', '#ffc93a') + L('M24.6 21 L28 31 H17Z', '#fff0b8', 1) + L('M39.4 21 L36 31 H47Z', '#f09a12', 1) + L('M24.6 21 H39.4 L36 31 H28Z', '#ffdf7a', 1) + L('M28 31 H36 L32 52Z', '#ffe9a0', 1) + L('M36 31 H47 L32 52Z', '#f6ae22', 1)
    put('pieces', 'glass', f'mine-{s}', halo.replace(f'fill="{g["a"]}" stroke="{LD}" stroke-width="0.9"', f'fill="{g["d"]}" stroke="{LD}" stroke-width="0.9"').replace(f'fill="{g["b"]}" stroke="{LD}" stroke-width="0.9"', f'fill="{g["m"]}" stroke="{LD}" stroke-width="0.9"') + picks + gem + end)
FR = f'<rect width="64" height="64" fill="none" stroke="{LD}" stroke-width="3.8"/><path d="M1.9 1.9 H62.1 V62.1 H1.9Z" fill="none" stroke="#6d655e" stroke-width=".5" opacity=".8"/>'
def flames(name, cols, extra=''):
    a, b, c, d, e = cols
    put('boards', 'glass', name, SHINE + rect(a) + P('M0 64 V30 C5 24 6 14 2 0 H22 C14 14 26 20 24 34 C22 46 12 50 12 64Z', b, LD, 1.2) + P('M12 64 C12 50 22 46 24 34 C32 40 30 50 34 64Z', d, LD, 1.2) + P('M34 64 C30 48 38 42 40 28 C41 20 36 10 42 0 H56 C50 12 62 18 58 34 C55 46 50 50 52 64Z', c, LD, 1.2) + P('M40 64 C39 54 45 50 46 40 C50 48 48 54 47 64Z', e, LD, 1) + P('M28 10 C24 6 26 2 28 0 M60 50 C58 56 60 60 62 64 M8 40 C9 46 6 52 5 58', 'none', LD, .8, 'opacity=".6"') + '<rect width="64" height="64" fill="url(#s)"/>' + FR + extra)
def crystals(name, cols, extra=''):
    a, b, c, d, e = cols
    put('boards', 'glass', name, SHINE + rect(a) + P('M0 0 H20 L28 20 L10 34 L0 24Z', b, LD, 1.2) + P('M20 0 H46 L40 24 L28 20Z', c, LD, 1.2) + P('M10 34 L28 20 L40 24 L38 46 L18 52Z', d, LD, 1.2) + P('M40 24 L46 0 H64 V30Z', a, LD, 1.2) + P('M40 24 L64 30 V52 L38 46Z', b, LD, 1.2) + P('M18 52 L38 46 L46 64 H14Z', e, LD, 1.2) + P('M28 20 L24 48 M40 24 L20 40 M52 6 L48 22 M46 34 L56 46 M6 8 L14 24', 'none', '#fff', .8, 'opacity=".34"') + '<rect width="64" height="64" fill="url(#s)"/>' + FR + extra)
def quarry(name, extra=''):
    leaf = lambda x, y: P(f'M{x} {y-6} C{x+3} {y-3} {x+3} {y-1} {x} {y} C{x-3} {y-1} {x-3} {y-3} {x} {y-6} M{x} {y+6} C{x+3} {y+3} {x+3} {y+1} {x} {y} C{x-3} {y+1} {x-3} {y+3} {x} {y+6} M{x-6} {y} C{x-3} {y-3} {x-1} {y-3} {x} {y} C{x-1} {y+3} {x-3} {y+3} {x-6} {y} M{x+6} {y} C{x+3} {y-3} {x+1} {y-3} {x} {y} C{x+1} {y+3} {x+3} {y+3} {x+6} {y}', '#aab391', '', 0, 'opacity=".75"')
    put('boards', 'glass', name, SHINE + rect('#dfe3cf') + P('M0 0 H32 L0 32Z', '#d2dac4', LD, 1) + P('M64 0 H32 L64 32Z', '#e9ebd9', LD, 1) + P('M0 64 H32 L0 32Z', '#e6e8d5', LD, 1) + P('M64 64 H32 L64 32Z', '#cbd5c0', LD, 1) + P('M32 16 L48 32 L32 48 L16 32Z', '#eceedd', LD, 1) + leaf(32, 32) + ''.join(C(x, y, 1.6, '#aab391', '', 0, 'opacity=".75"') for x, y in ((11, 11), (53, 11), (11, 53), (53, 53))) + '<rect width="64" height="64" fill="url(#s)"/>' + FR + extra)
flames('ground-fire', ('#a81618', '#c42419', '#cf3519', '#dd5a1e', '#ee8a2a')); flames('ground-fire-cut-off', ('#ad7a73', '#bd8d84', '#c4968b', '#cda396', '#d8b4a4'))
crystals('ground-ice', ('#174a9e', '#2460b8', '#3a80d0', '#2c6cc4', '#1c54aa')); crystals('ground-ice-cut-off', ('#7a90ac', '#8ba1ba', '#9db2c8', '#93a8c0', '#8198b2'))
quarry('ground-neutral'); quarry('ground-mine-spot', P('M32 16 L48 32 L32 48 L16 32Z', '#ffc93a', LD, 1.6) + P('M16 32 H48 M32 16 V48', 'none', LD, 1.1) + P('M32 16 L16 32 H32Z', '#ffe9a0', LD, 1) + P('M32 48 L48 32 H32Z', '#f09a12', LD, 1))
put('boards', 'glass', 'ground-void', rect('#2a2623') + '<path d="M0 0 H22 V20 H0Z M24 0 H64 V20 H24Z M0 22 H47 V42 H0Z M49 22 H64 V42 H49Z M0 44 H13 V64 H0Z M15 44 H64 V64 H15Z" fill="#332f2b"/><path d="M4 5 l5 3 M30 12 l8 -3 M20 30 l7 4 M54 34 l5 -3 M26 52 l9 3" stroke="#3f3a35" stroke-width="1.4"/>')

# ---------------------------------------------------------------- Art nouveau
INKN = '#2f3a2a'; GOLD = '#d8a336'; CREAM = '#fdf4de'
NV = {'fire': dict(m='#d8452b', d='#93260f', l='#f79c74', g='#f8d9c2'), 'ice': dict(m='#3d78c4', d='#1c4482', l='#a6cff2', g='#d9e8f4')}
def bloom(s):
    n = NV[s]; o = lambda d, f, w=1.1: P(d, f, INKN, w)
    if s == 'fire':   # a poppy seen from the side
        return o('M0 9 C-13 10 -18 1 -15 -9 C-9 -8 -3 -1 0 9Z', n['d']) + o('M0 9 C13 10 18 1 15 -9 C9 -8 3 -1 0 9Z', n['d']) + o('M0 10 C-11 5 -10 -8 -5 -14 C-2 -11 2 -11 5 -14 C10 -8 11 5 0 10Z', n['m']) + P('M-4 -8 C-5 -2 -3 4 0 8 M4 -8 C5 -2 3 4 0 8', 'none', n['l'], 1.1)
    return o('M0 3 C-7 -3 -16 -1 -17 11 C-10 13 -3 11 0 3Z', n['l']) + o('M0 3 C7 -3 16 -1 17 11 C10 13 3 11 0 3Z', n['l']) + P('M-4 4 C-9 3 -12 6 -14 9 M4 4 C9 3 12 6 14 9', 'none', n['d'], .9) + o('M0 7 C-10 3 -10 -9 0 -15 C10 -9 10 3 0 7Z', n['m']) + P('M0 -10 V3 M-3.6 -5 C-3.6 0 -2 3 0 5 M3.6 -5 C3.6 0 2 3 0 5', 'none', n['l'], 1)
STEM = lambda d, w=2.4: P(d, 'none', INKN, w + 1.8) + P(d, 'none', '#7f9b55', w)
LEAF = lambda d: P(d, '#8fae62', INKN, 1)
for s in SIDES:
    n = NV[s]
    med = C(33, 34.4, 27.6, '#000', '', 0, 'opacity=".24"') + C(32, 32, 27.6, CREAM, INKN, 1.4) + C(32, 32, 25, n['g'], GOLD, 2.6) + C(32, 32, 23.4, 'none', INKN, .7) + ''.join(C(32 + 26.2 * math.cos(a * math.pi / 6), 32 + 26.2 * math.sin(a * math.pi / 6), 1.1, INKN) for a in range(12))
    foot = LEAF('M32 57 C20 56 12 48 13 38 C20 42 28 48 32 57Z') + LEAF('M32 57 C44 56 52 48 51 38 C44 42 36 48 32 57Z')
    put('pieces', 'nouveau', f'unit-{s}-1', med + foot + STEM('M32 57 C36 48 28 42 32 31') + at(32, 23, bloom(s), 1.12))
    put('pieces', 'nouveau', f'unit-{s}-2', med + foot + STEM('M32 57 C31 48 18 46 19.6 33') + STEM('M32 57 C33 46 46 44 44.6 28') + at(20, 28, bloom(s), .78, -8) + at(44, 22.6, bloom(s), .78, 8))
    put('pieces', 'nouveau', f'unit-{s}-3', med + foot + STEM('M32 57 C31 50 16 50 15.6 38', 2) + STEM('M32 57 C33 50 48 50 48.4 38', 2) + STEM('M32 57 C35 46 29 36 32 24', 2) + at(15.6, 34, bloom(s), .68, -14) + at(48.4, 34, bloom(s), .68, 14) + at(32, 17.4, bloom(s), .82))
    iron = [('M32 60 H20 C25 57 28 50 28.6 40 C29 33 25 30 24.6 23 L39.4 23 C39 30 35 33 35.4 40 C36 50 39 57 44 60Z', '#5e7a49'), ('M28.4 46 C20 46 14 41 13.4 32 C20 34 26 38 28.8 42Z', '#7f9b55'), ('M35.6 46 C44 46 50 41 50.6 32 C44 34 38 38 35.2 42Z', '#7f9b55'), ('M32 3 C40 7 44 15 41 23 C38 27 26 27 23 23 C20 15 24 7 32 3Z', n['m'])]
    put('pieces', 'nouveau', f'tower-{s}', '<ellipse cx="33" cy="60" rx="16" ry="2.6" fill="#000" opacity=".28"/>' + rimmed(iron, CREAM, 4.6) + ''.join(P(d, f, INKN, 1.2) for d, f in iron) + P('M32 5 C28 11 28 18 30 24 M32 5 C36 11 36 18 34 24', 'none', n['l'], 1.2) + P('M23 23 C27 19.6 37 19.6 41 23', 'none', GOLD, 2.2) + P('M32 28 V58 M15.6 34 C20 37 25 40 28 43 M48.4 34 C44 37 39 40 36 43', 'none', INKN, .9))
    house = [('M10 26 H54 V60 H10Z', CREAM), ('M2.6 28 C12 22 14 14 24 10 C28 8 30 5 32 2.4 C34 5 36 8 40 10 C50 14 52 22 61.4 28 C52 25.4 42 24.6 32 24.6 C22 24.6 12 25.4 2.6 28Z', n['m'])]
    fan = P('M17 60 V44 C17 24 47 24 47 44 V60Z', n['l'], INKN, 1.4) + P('M22 60 V45 C22 32 42 32 42 45 V60Z', n['g'], INKN, 1) + ''.join(P(f'M32 46 L{F(32 + 14.6 * math.cos(a))} {F(43.6 - 13.6 * math.sin(a))}', 'none', INKN, .9) for a in (.35, .85, 1.57, 2.29, 2.79)) + P('M27.4 60 V49 C27.4 44 36.6 44 36.6 49 V60Z', n['d'], INKN, 1.1) + C(34.6, 54, .9, GOLD)
    put('pieces', 'nouveau', f'hq-{s}', '<ellipse cx="33" cy="60.4" rx="25" ry="2.6" fill="#000" opacity=".28"/>' + rimmed(house, CREAM, 4.4) + ''.join(P(d, f, INKN, 1.3) for d, f in house) + fan + P('M8 25.4 C18 20 22 14.6 32 8 C42 14.6 46 20 56 25.4', 'none', GOLD, 1.5) + P(spiral(24.4, 17.6, 3.4, 1.6), 'none', n['l'], 1) + P(spiral(39.6, 17.6, 3.4, 1.6, 0, -1), 'none', n['l'], 1))
    scroll = ''.join(P(d, 'none', GOLD, 2.2) for d in (spiral(18.6, 38, 7.4, 1.8, -1), spiral(45.4, 38, 7.4, 1.8, -1, -1))) + P('M20 30 C23 20 29 14 32 9 C35 14 41 20 44 30', 'none', GOLD, 2.2)
    put('pieces', 'nouveau', f'mine-{s}', C(33, 34.4, 27.6, '#000', '', 0, 'opacity=".24"') + C(32, 32, 27.6, n['m'], INKN, 1.4) + C(32, 32, 25, 'none', CREAM, 1.2) + scroll + P('M32 16 C39 24 42 30 42 37 C42 44 37.4 48.4 32 48.4 C26.6 48.4 22 44 22 37 C22 30 25 24 32 16Z', '#ffcf57', INKN, 1.3) + P('M32 21 C36 28 38 32 37.6 38 C36 32 33 30 32 21Z M27 38 C27 42 29 44.6 32 45', '#fff0bd', '#fff0bd', .8) + LEAF('M32 57.4 C27 55 25 52 25 48.6 C29 49 31 52 32 57.4Z') + LEAF('M32 57.4 C37 55 39 52 39 48.6 C35 49 33 52 32 57.4Z'))
def whip(name, base, line, leaf, op=.5, extra=''):
    put('boards', 'nouveau', name, rect(base) + f'<g opacity="{op}">' + P('M0 46 C14 48 12 20 27 17 C40 15 42 33 31 34 C24 34.6 23 27 29 26 M27 17 C46 8 50 44 64 46', 'none', line, 2) + P('M13 32 C6 30 3 22 5 14 C12 17 15 24 13 32Z M50 30 C50 22 55 15 62 13 C62 22 58 29 50 30Z M38 58 C44 52 52 52 58 56 C52 61 44 62 38 58Z', leaf) + '</g>' + P('M0 .5 H64 M.5 0 V64', 'none', '#fff', 1, 'opacity=".35"') + P('M0 63.4 H64 M63.4 0 V64', 'none', line, 1.1, 'opacity=".5"') + extra)
whip('ground-neutral', '#f1e8cf', '#b9a86f', '#cfcb9b'); whip('ground-fire', '#e2967a', '#a14a30', '#c96f50', .6); whip('ground-ice', '#93bccb', '#3f7188', '#6fa0b4', .6)
whip('ground-fire-cut-off', '#ecccbb', '#b98a76', '#dcb29f', .5); whip('ground-ice-cut-off', '#cadadd', '#84a3ad', '#b1c8cf', .5)
whip('ground-mine-spot', '#f1e8cf', '#b9a86f', '#cfcb9b', .5, C(32, 32, 12.4, '#f1e8cf', INKN, 1) + C(32, 32, 10.4, '#ffcf57', GOLD, 2) + P(spiral(32, 32, 7, 2), 'none', '#8a5d10', 1.4))
whip('ground-void', '#2c3a34', '#43564c', '#38493f', 1)

# ---------------------------------------------------------------- Kupka: discs and arcs of colour, after his paintings of 1911 to 1913
KU = {'fire': ('#e0301e', '#ff7a2f', '#ffc22e', '#a3121c', '#ffe9c9', '#f2545b'), 'ice': ('#1f5fc4', '#3fa0e6', '#8fd8ee', '#122f86', '#e9f6ff', '#5b6fe0')}
def newton(cx, cy, r, c, turn=0):
    """A disc of colours: rings cut in sectors, each ring turned."""
    b = C(cx, cy, r, c[3])
    pat = ((r, r * .68, 6, (0, 1, 2, 3, 4, 5)), (r * .68, r * .36, 5, (4, 0, 2, 1, 3)), (r * .36, 0, 3, (2, 4, 1)))
    for k, (r1, r0, n, order) in enumerate(pat):
        for i in range(n): b += P(sector(cx, cy, round(r0, 2), round(r1, 2), turn + k * 25 + i * 360 / n, turn + k * 25 + (i + 1) * 360 / n + .6), c[order[i % len(order)]])
    return b + C(cx, cy, r, 'none', '#0e0d10', 1.5)
for s in SIDES:
    c = KU[s]
    base = C(33, 34.4, 28, '#000', '', 0, 'opacity=".3"') + C(32, 32, 28, '#111013', '#fff', 1.6)
    sweep = lambda a: P(sector(32, 32, 23.4, 26.4, a, a + 110), c[0]) + P(sector(32, 32, 23.4, 26.4, a + 180, a + 270), c[4])
    put('pieces', 'kupka', f'unit-{s}-1', base + sweep(20) + newton(32, 32, 20, c, 10))
    put('pieces', 'kupka', f'unit-{s}-2', base + sweep(80) + newton(22.4, 24, 12.6, c, 0) + newton(41.6, 40, 12.6, c, 60))
    put('pieces', 'kupka', f'unit-{s}-3', base + sweep(140) + newton(32, 19.6, 10.8, c, 0) + newton(20.6, 39.4, 10.8, c, 50) + newton(43.4, 39.4, 10.8, c, 100))
    bars = ((14, 22, 7, 0), (21, 8, 6, 4), (27, 15, 6, 1), (33, 3.6, 8, 0), (41, 12, 5, 2), (46, 26, 6, 3))
    put('pieces', 'kupka', f'tower-{s}', '<path d="M14 28 H56 V61.4 H14Z" fill="#000" opacity=".28"/>' + ''.join(f'<path d="M{x} {y} h{w} V59.4 h-{w}Z" fill="#fff" stroke="#fff" stroke-width="4"/>' for x, y, w, _ in bars) + ''.join(f'<path d="M{x} {y} h{w} V59.4 h-{w}Z" fill="{c[k]}" stroke="#0e0d10" stroke-width="1.5"/>' for x, y, w, k in bars) + P('M14 40 L33 33 M27 30 L46 40 M33 22 L41 26 M21 48 L52 42', 'none', '#0e0d10', 1.1, 'opacity=".55"'))
    cath = 'M32 2 L58 24 L52 60 H12 L6 24Z'
    panes = (('M32 2 L42 10.5 L36 30 L24 26Z', 4), ('M32 2 L24 26 L6 24Z', 1), ('M42 10.5 L58 24 L36 30Z', 0), ('M6 24 L24 26 L20 44 L9.6 43Z', 0), ('M24 26 L36 30 L34 46 L20 44Z', 2), ('M36 30 L58 24 L54.6 44 L34 46Z', 5), ('M9.6 43 L20 44 L22 60 H12Z', 3), ('M20 44 L34 46 L33 60 H22Z', 0), ('M34 46 L54.6 44 L52 60 H33Z', 1))
    put('pieces', 'kupka', f'hq-{s}', '<path d="M34 5 L60 27 L54 63 H14 L8 27Z" fill="#000" opacity=".28"/>' + P(cath, '#fff', '#fff', 4) + ''.join(P(d, c[k], '#0e0d10', 1.4) for d, k in panes) + newton(32, 35.6, 9.4, c, 30))
    gold = ('#ffc22e', '#ffe38a', '#e08a12', '#fff3c4', '#b8640a', '#ffd35c')
    put('pieces', 'kupka', f'mine-{s}', base.replace('#111013', c[0]) + P(sector(32, 32, 21, 28, 0, 90), c[3]) + P(sector(32, 32, 21, 28, 180, 270), c[1]) + newton(32, 32, 18, gold, 20))
def arcs(name, cols, line, op=.35, extra=''):
    b = rect(cols[0])
    for i, r in enumerate((78, 64, 51, 39, 27, 15)): b += C(0, 64, r, cols[(i + 1) % len(cols)])
    put('boards', 'kupka', name, b + P('M0 14 C24 18 44 36 50 64 M20 0 C40 10 56 30 64 52', 'none', line, 1, f'opacity="{op}"') + f'<rect x=".5" y=".5" width="63" height="63" fill="none" stroke="{line}" stroke-width="1.1" opacity=".5"/>' + extra)
arcs('ground-neutral', ('#f3efe6', '#e6e1d6', '#f8f5ee', '#dcd6ca'), '#6b675f'); arcs('ground-fire', ('#e8836a', '#db6750', '#f09c80', '#cf5844'), '#5e1210'); arcs('ground-ice', ('#7fa9dc', '#6592cd', '#98bfe8', '#557fbf'), '#0f2657')
arcs('ground-fire-cut-off', ('#e6c4ba', '#dcb5a9', '#ecd0c7', '#d4aa9e'), '#7a4a40'); arcs('ground-ice-cut-off', ('#c3d0e0', '#b3c2d5', '#d0dbe8', '#a8b8cd'), '#465a78')
arcs('ground-mine-spot', ('#f3efe6', '#e6e1d6', '#f8f5ee', '#dcd6ca'), '#6b675f', .35, newton(32, 32, 11, ('#ffc22e', '#ffe38a', '#e08a12', '#fff3c4', '#b8640a', '#ffd35c'), 20))
arcs('ground-void', ('#151418', '#1d1c21', '#121115', '#232228'), '#3a3840', .6)

# ---------------------------------------------------------------- Klimt: gold leaf, spirals and small rectangles
KB = '#1c1511'
KL = {'fire': dict(m='#c23322', d='#7a1713', l='#f08a4b', p=('#f4d27a', '#1c1511', '#fff6dc', '#e0672f', '#d9a531')), 'ice': dict(m='#27699b', d='#123c63', l='#7fc4d8', p=('#f4d27a', '#1c1511', '#fff6dc', '#4fa3c7', '#8c7fc0'))}
def flecks(seed, n, x0, y0, x1, y1, cols, op=1, big=1):
    r = seed; b = ''
    def rnd():
        nonlocal r; r = (r * 1103515245 + 12345) % 2147483648; return r / 2147483648
    for _ in range(n):
        w, h = (1.6 + 2.6 * rnd()) * big, (2 + 4.6 * rnd()) * big; x, y = x0 + (x1 - x0 - w) * rnd(), y0 + (y1 - y0 - h) * rnd()
        b += f'<rect x="{F(x)}" y="{F(y)}" width="{F(w)}" height="{F(h)}" fill="{cols[int(rnd() * len(cols))]}"/>'
    return f'<g opacity="{op}">{b}</g>'
def face_k(x, y, k=1, hair='#3a1c10', lean=0):
    return at(x, y, P('M-7.4 -1 C-8.6 -11 8.6 -11 7.4 -1 C8.4 3 6 6 4 7 L-4 7 C-6 6 -8.4 3 -7.4 -1Z', hair, KB, 1.1) + P('M-4.4 -2.6 C-2 -4.6 2 -4.6 4.4 -2.6 C5 2.6 2.6 7.4 0 7.4 C-2.6 7.4 -5 2.6 -4.4 -2.6Z', '#f8e0bf', KB, .8) + P('M-3 .6 h2 M1 .6 h2 M-1.2 4.6 h2.4', 'none', KB, .8) + ''.join(C(q, w, 1, '#ffd35c') for q, w in ((-5.4, -5), (0, -7.4), (5.4, -5))), k, lean)
for s in SIDES:
    k = KL[s]
    def robe_k(d, seed, n, body, rim='#ffe6a0'):
        return f'<defs><clipPath id="r"><path d="{d}"/></clipPath></defs>' + P(d, rim, rim, 4.6) + P(d, k['m']) + f'<g clip-path="url(#r)">{body}{flecks(seed, n, 14, 24, 50, 60, k["p"])}</g>' + P(d, 'none', KB, 1.4)
    sp = lambda x, y, r, c='#f4c64f', f=1: P(spiral(x, y, r, 2.2, 0, f), 'none', c, 1.4)
    shade = lambda w: f'<ellipse cx="33" cy="60.6" rx="{w}" ry="2.6" fill="#000" opacity=".3"/>'
    put('pieces', 'klimt', f'unit-{s}-1', shade(15) + robe_k('M18 60 C17 44 21 30 32 27 C43 30 47 44 46 60Z', 7, 9, sp(26, 42, 5.4) + sp(38, 50, 5.4, '#f4c64f', -1)) + face_k(32, 20, 1.15))
    halo2 = C(32, 20, 16.4, '#e9b83f', KB, 1.3) + C(32, 20, 13.4, '#ffe08a', KB, .8) + ''.join(C(32 + 14.9 * math.cos(a * math.pi / 8), 20 + 14.9 * math.sin(a * math.pi / 8), 1.05, KB) for a in range(16))
    put('pieces', 'klimt', f'unit-{s}-2', shade(18) + C(32, 20, 17, '#ffe6a0', '#ffe6a0', 2) + halo2 + robe_k('M14 60 C13 46 18 31 32 27.6 C46 31 51 46 50 60Z', 23, 26, sp(24, 50, 6) + sp(40, 50, 6, '#f4c64f', -1)) + face_k(32, 20, 1.15))
    rays = ''.join(P(sector(32, 23, 14, 21, i * 20 + 1, i * 20 + 19), ('#e9b83f', '#fff0b8', k['l'])[i % 3], KB, .8) for i in range(18))
    put('pieces', 'klimt', f'unit-{s}-3', shade(23) + C(32, 23, 21.4, '#ffe6a0', '#ffe6a0', 2.4) + rays + C(32, 23, 14, '#e9b83f', KB, 1) + robe_k('M6 60 C6 48 12 33 32 28 C52 33 58 48 58 60Z', 5, 20, P('M6 60 C6 48 12 33 32 28 L32 60Z', k['d']) + sp(18, 47, 6.4) + sp(46, 47, 6.4, '#f4c64f', -1) + sp(32, 54, 5)) + face_k(26.4, 22.4, 1.02, '#3a1c10', 8) + face_k(38, 21.4, 1.02, '#7a3a14', -8))
    obel = 'M23 14 H41 L45 60 H19Z'
    put('pieces', 'klimt', f'tower-{s}', shade(15) + f'<defs><clipPath id="r"><path d="{obel}"/></clipPath></defs>' + P(obel + ' M20 6 H44 V15 H20Z', '#ffe6a0', '#ffe6a0', 4.6) + P(obel, k['m']) + f'<g clip-path="url(#r)">' + ''.join(f'<rect x="18" y="{y}" width="28" height="2.6" fill="#f4c64f"/>' for y in (21, 33, 46)) + sp(27, 28.4, 3.6) + sp(37, 28.4, 3.6, '#f4c64f', -1) + flecks(11, 9, 20, 36, 44, 45, k['p'], 1, .9) + flecks(31, 11, 20, 49, 44, 60, k['p'], 1, .9) + '</g>' + P(obel, 'none', KB, 1.4) + P('M20 6 H44 V15 H20Z', '#e9b83f', KB, 1.3) + ''.join(P(f'M{x} 8.4 h3.4 v4.2 h-3.4Z', KB) for x in (22.4, 30.3, 38.2)))
    leaves = ''.join(P(f'M{F(x)} {F(y)} l1.7 -2.6 l1.7 2.6 l-1.7 2.6Z', '#b87f14' if i % 2 else '#fff0b8') for i, (x, y) in enumerate((32 - 1.7 + 9.6 * math.cos(a) * q, 15.6 + 9.6 * math.sin(a) * q) for q in (1, .52) for a in [j * math.pi / (5 if q == 1 else 3) for j in range(10 if q == 1 else 6)]))
    put('pieces', 'klimt', f'hq-{s}', shade(25) + P('M5 30 H22 V24 H42 V30 H59 V60 H5Z', '#ffe6a0', '#ffe6a0', 4.4) + C(32, 15.6, 13.6, '#ffe6a0') + C(32, 15.6, 12.4, '#e9b83f', KB, 1.4) + leaves + P('M5 30 H22 V60 H5Z M42 30 H59 V60 H42Z', '#fff6dc', KB, 1.4) + P('M22 24 H42 V60 H22Z', k['m'], KB, 1.4) + P('M27 60 V40 H37 V60Z', KB) + P('M8.4 34 h10.2 v5 H8.4Z M45.4 34 h10.2 v5 H45.4Z', k['m'], KB, .9) + sp(13.5, 49, 4.4, '#d9a531') + sp(50.5, 49, 4.4, '#d9a531', -1) + P('M24.6 28 h14.8 M24.6 32 h14.8 M24.6 36 h14.8', 'none', '#f4c64f', 1.6))
    put('pieces', 'klimt', f'mine-{s}', '<rect x="8" y="10" width="51" height="51" rx="3" fill="#000" opacity=".28"/><rect x="6" y="6" width="52" height="52" rx="3" fill="' + k['m'] + f'" stroke="{KB}" stroke-width="1.6"/><rect x="9.4" y="9.4" width="45.2" height="45.2" fill="none" stroke="#f4c64f" stroke-width="2"/>' + C(32, 32, 17.6, '#e9b83f', KB, 1.4) + P(spiral(32, 32, 14.6, 3.2), 'none', KB, 2.2) + ''.join(P(f'M{x} {y} h4.4 v4.4 h-4.4Z', c) for (x, y), c in zip(((12, 12), (47.6, 12), (12, 47.6), (47.6, 47.6)), k['p'])))
def leafgold(name, base, cols, seed, op, curl='', extra=''):
    put('boards', 'klimt', name, rect(base) + flecks(seed, 24, 1, 1, 63, 63, cols, op) + (f'<g opacity=".55">' + P(spiral(20, 24, 12, 2.4), 'none', curl, 1.8) + P(spiral(46, 44, 11, 2.4, 0, -1), 'none', curl, 1.8) + P('M32 24 C40 24 34 44 35 44 M0 56 C10 56 14 48 24 36 M57 44 C62 40 60 30 64 26', 'none', curl, 1.6) + '</g>' if curl else '') + P('M0 .5 H64 M.5 0 V64', 'none', '#fff4cc', 1, 'opacity=".45"') + P('M0 63.4 H64 M63.4 0 V64', 'none', KB, 1.1, 'opacity=".4"') + extra)
leafgold('ground-neutral', '#eedda8', ('#e2cb86', '#f8efcc', '#d8bd70', '#e8d499'), 3, .9); leafgold('ground-fire', '#cf6242', ('#b94d31', '#de7a55', '#c4583b'), 9, .8, '#f2b64a'); leafgold('ground-ice', '#5f9ab4', ('#4c88a4', '#77afc6', '#568fa9'), 9, .8, '#ecd687')
leafgold('ground-fire-cut-off', '#dcb09c', ('#d09f8a', '#e6c0ae'), 9, .8, '#e6cf9a'); leafgold('ground-ice-cut-off', '#b4c8cf', ('#a4bac3', '#c4d5da'), 9, .8, '#e2d9ae')
leafgold('ground-mine-spot', '#eedda8', ('#e2cb86', '#f8efcc', '#d8bd70', '#e8d499'), 3, .9, '', C(32, 32, 12.4, '#e9b83f', KB, 1.3) + P(spiral(32, 32, 10, 2.6), 'none', KB, 1.8))
leafgold('ground-void', '#231a14', ('#33261b', '#3d2d1c', '#2b2018', '#5a4319'), 17, .9)

# ---------------------------------------------------------------- Azulejos: glazed and painted tiles
AZ = {'fire': ('#b5321c', '#7c1d0e', '#e88163', '#fbe3d8'), 'ice': ('#1f56a8', '#123872', '#7ba9e0', '#e2ecf8')}
WH = '#fcfbf5'
for s in SIDES:
    m, d, l, t = AZ[s]
    plate = C(33, 34.4, 28.4, '#000', '', 0, 'opacity=".26"') + C(32, 32, 28.4, WH, d, 1.4) + C(32, 32, 24, t, m, 1.3) + ''.join(at(32, 32, P('M0 -27.4 C2.6 -26.4 2.6 -25 0 -24.2 C-2.6 -25 -2.6 -26.4 0 -27.4Z', m), 1, a * 22.5) for a in range(16))
    sea = P('M11.6 48 q3.4 -3 6.8 0 t6.8 0 t6.8 0 t6.8 0 t6.8 0 t6.8 0 M17 52.4 q3 -2.6 6 0 t6 0 t6 0 t6 0 t6 0', 'none', l, 1.5)
    hull = P('M13 38 L19 40.6 H45 L52 36 C51 43 47 47.6 41 47.6 H23 C17.6 47.6 14 44 13 38Z', m, d, 1.2) + P('M18 43.4 H48', 'none', WH, 1.1)
    def sail(x, y, w, h):
        cross = P(f'M{F(x+w*.55)} {F(y+h*.2)} V{F(y+h*.8)} M{F(x+w*.27)} {F(y+h*.48)} H{F(x+w*.83)}', 'none', m, max(1.4, w * .1))
        return P(f'M{x} {y} H{x+w} C{F(x+w*1.24)} {F(y+h*.35)} {F(x+w*1.24)} {F(y+h*.65)} {x+w} {y+h} H{x} C{F(x+w*.2)} {F(y+h*.65)} {F(x+w*.2)} {F(y+h*.35)} {x} {y}Z', WH, d, 1.3) + cross
    mast = lambda x, y: P(f'M{x} {y} V41', 'none', d, 1.7) + P(f'M{x} {y} l7 2 l-7 2Z', m)
    put('pieces', 'azulejo', f'unit-{s}-1', plate + sea + mast(31, 9.4) + hull + sail(21, 15, 18, 21))
    put('pieces', 'azulejo', f'unit-{s}-2', plate + sea + mast(24.6, 13) + mast(40, 10) + hull + sail(16.6, 18.4, 13, 18) + sail(33, 15.4, 13, 20))
    put('pieces', 'azulejo', f'unit-{s}-3', plate + sea + mast(19.4, 17) + mast(31.6, 8) + mast(44.4, 15) + hull + sail(13.6, 22.4, 8.6, 14) + sail(25.4, 13.4, 11, 22) + sail(39.6, 20.4, 8.6, 15))
    belem = [('M12 60 V44 h4 v-3 h3 v3 h4 v-3 h3 v3 h0 V60Z M38 60 V44 h3 v-3 h3 v3 h3 v-3 h3 v3 h2 V60Z', m), ('M21 60 V17 H43 V60Z', m), ('M18.4 10 h4.8 v3.6 h4.4 V10 h8.8 v3.6 h4.4 V10 h4.8 V20 H18.4Z', d)]
    put('pieces', 'azulejo', f'tower-{s}', '<ellipse cx="33" cy="60.4" rx="21" ry="2.6" fill="#000" opacity=".28"/>' + rimmed(belem, WH, 4.8) + ''.join(P(q, f, d, 1.1) for q, f in belem) + P('M19 10 C19 5 23.4 5 23.4 10Z M40.6 10 C40.6 5 45 5 45 10Z', l, d, .9) + P('M24.4 25 h15.2 v6.4 H24.4Z', WH, d, .9) + P('M28.2 25 v6.4 M32 25 v6.4 M35.8 25 v6.4', 'none', m, 1.3) + P('M32 35 V45 M27.6 39 H36.4', 'none', WH, 2) + P('M28.4 60 V53 C28.4 48.6 35.6 48.6 35.6 53 V60Z', WH, d, .9) + P('M15 49 h5 M44 49 h5 M15 54 h5 M44 54 h5', 'none', WH, 1.3))
    pal = [('M4 60 V30 H60 V60Z', WH), ('M4 30 V25 h4 v3 h4 v-3 h4 v3 h4 v-3 h4 v3 h4 v-3 h8 v3 h4 v-3 h4 v3 h4 v-3 h4 v3 h4 v-3 h4 V30Z', m), ('M9 25 C9 15 21 15 21 25Z M43 25 C43 15 55 15 55 25Z', m), ('M21.6 28 V18 C21.6 6 42.4 6 42.4 18 V28Z', m)]
    arches = ''.join(P(f'M{x} 60 V44 C{x} 37 {x+9} 37 {x+9} 44 V60Z', m if x != 27.5 else d, d, 1) for x in (7.4, 27.5, 47.6)) + ''.join(P(f'M{x} 51 V45 C{x} 41 {x+5} 41 {x+5} 45 V51Z', l, d, .9) for x in (19.4, 39.6))
    put('pieces', 'azulejo', f'hq-{s}', '<ellipse cx="33" cy="60.6" rx="28" ry="2.4" fill="#000" opacity=".28"/>' + rimmed(pal, WH, 4.2) + ''.join(P(q, f, d, 1.2) for q, f in pal) + P('M32 9 V3 M29.6 5 h4.8 M15 17.6 V13.4 M49 17.6 V13.4', 'none', d, 1.5) + P('M5 34.4 H59', 'none', l, 2.2) + arches + P('M26 24 C26 14 38 14 38 24', 'none', WH, 1.5) + C(32, 21, 2.2, WH))
    sun = ''.join(at(32, 32, P('M-3 -11.6 L0 -20.4 L3 -11.6Z' if a % 2 == 0 else 'M-2 -11.6 C-4 -15 1.6 -16 0 -19 C4.6 -16.6 3.4 -13.6 2 -11.6Z', '#f0a81e', '#8a5608', .9), 1, a * 22.5) for a in range(16))
    put('pieces', 'azulejo', f'mine-{s}', plate + sun + C(32, 32, 11.8, '#ffcf4a', '#8a5608', 1.3) + P('M27 30 h3 M34 30 h3 M32 30.6 L31 34 h2 M28 36.4 C30 38.8 34 38.8 36 36.4', 'none', '#8a5608', 1.3))
def tile(name, base, a, b, op=1, extra=''):
    corner = ''.join(at(x, y, C(0, 0, 15, 'none', a, 2.2) + C(0, 0, 10.6, b) + P('M0 0 C5 -2 8 -7 7.4 -12 M0 0 C-5 -2 -8 -7 -7.4 -12 M0 0 C2 5 7 8 12 7.4 M0 0 C-2 5 -7 8 -12 7.4', 'none', a, 1.3)) for x, y in ((0, 0), (64, 0), (0, 64), (64, 64)))
    petals = ''.join(at(32, 32, P('M0 -3 C5 -7 5 -13 0 -17.4 C-5 -13 -5 -7 0 -3Z', b, a, 1.2) + P('M0 -20 V-24', 'none', a, 1.4) + C(0, -26.4, 1.5, a), 1, q) for q in (0, 90, 180, 270)) + ''.join(at(32, 32, P('M0 -4 C2.4 -7 2.4 -10 0 -12.6 C-2.4 -10 -2.4 -7 0 -4Z', a), 1, q) for q in (45, 135, 225, 315)) + C(32, 32, 3, a)
    put('boards', 'azulejo', name, rect(base) + f'<g opacity="{op}">{corner}{petals}</g>' + '<rect x="1.2" y="1.2" width="61.6" height="61.6" fill="none" stroke="#fff" stroke-width="1.2" opacity=".6"/><rect width="64" height="64" fill="none" stroke="#5d6470" stroke-width="1.3" opacity=".75"/>' + extra)
tile('ground-neutral', '#f5f3ea', '#c4c9c4', '#e9e8df', .8); tile('ground-fire', '#f2b9a3', '#cc6a4d', '#f7cdbc', .62); tile('ground-ice', '#afcbea', '#4f80bd', '#c6dbf2', .62)
tile('ground-fire-cut-off', '#f0dbd2', '#d5aa9b', '#f5e6df', .6); tile('ground-ice-cut-off', '#d6e0e9', '#a3b6c9', '#e2eaf1', .6)
tile('ground-mine-spot', '#f5f3ea', '#c4c9c4', '#e9e8df', .8, C(32, 32, 13, '#f5f3ea', '#8a5608', 1.2) + ''.join(at(32, 32, P('M-2 -6 L0 -11 L2 -6Z', '#f0a81e'), 1, a * 45) for a in range(8)) + C(32, 32, 6.4, '#ffcf4a', '#8a5608', 1.2))
put('boards', 'azulejo', 'ground-void', rect('#4a4f58') + '<path d="M0 0 H64 V64 H0Z" fill="none" stroke="#3a3f47" stroke-width="2"/><path d="M8 12 L20 20 L14 30 M40 8 L48 20 L60 18 M20 46 L34 40 L40 54 M50 40 L58 50" stroke="#3a3f47" stroke-width="1.8" fill="none"/>')

# ---------------------------------------------------------------- Pixels
PX = {'fire': dict(m='#d8342a', d='#8e1620', l='#ff8a5c'), 'ice': dict(m='#2f73d6', d='#173c86', l='#7cc4ff')}
COMMON = dict(k='#1b1420', s='#f6c89a', g='#ffcb3d', o='#c9861a', w='#eef2f6', e='#9aa6b4', b='#7a4a2a', c='#5b3520', y='#fff0a8', t='#6f6a78', u='#4a4654')
SPR = {
'unit-1': '''................
.....kkkk...kk..
....kmmmmk.kwwk.
...kmlmmmdkkwwk.
...kkkkkkkk.kk..
...kskssksk.bk..
...kssssssk.bk..
....kssssk..bk..
...kkmmmmkk.bk..
..kmkmlmmkmkbk..
..kmkmlmmkmmsk..
..kskggggkkkbk..
...kkmddmk..bk..
....kbkkbk..bk..
....kbkkbk..kk..
...kkkkkkkk.....''',
'unit-2': '''.............kk.
.....kkkk...kwk.
....kweeek..kwk.
...kweeeeek.kwk.
...kekkkkek.kwk.
...kesssseK.kwk.
...kweeeeekkkwkk
....kkkkkk.kgggk
.kkkkkmmmkkmkbk.
kmmgmmkmmmmmkk..
kmmgmmkmmmkk....
kggggGkmmmk.....
kmmgmmkdddk.....
kmmgmmkkkbk.....
.kmgmk.kkbk.....
..kkk..kkkkk....''',
'unit-3': '''...k..kk..k.....
..kgkkggkkgk....
..kggggggggk.kkk
..kgmggwgmgkkmmk
..kkkkkkkkkkkmmk
..kskssssksk.kmk
..kssssssssk.kbk
..kwswwwwswk.kbk
.kkwwwwwwwwkkkbk
kdmkwwwwwwkmdkbk
kdmmkwwwwkmmmssk
kdmmgkwwkgmmdkbk
kdmmgmkkmgmmdkbk
kdmmmmmmmmmmdkbk
kddmmmmmmmmddkkk
.kkkkkkkkkkkk...''',
'tower': '''.......kk.......
.......kmmk.....
.......kmmmk....
.kkkk.kkkkkkkkk.
.kewk.kewk.kewk.
.kewkkkewkkkewk.
.keweeeweeeeeek.
.kkeeeeeeeeeekk.
..kttttttttttk..
..keeewkkeeeek..
..keeekmmkeeek..
..kttekmmkettk..
..keeekkkkeeek..
..keewekkeweek..
..ketekbbkette..
..kkkkkbbkkkkk..''',
'mine': '''......kkkk......
....kkttttkk....
...kttettttukk..
..kttettttttuuk.
.kttkkkkkkkkttk.
.ktkbbbbbbbbktuk
.ktkbuuuuuubktuk
ktukbukkkkubkttk
ktukbkkkkkkbktuk
kttkbkkkgkkbkttk
ktukbkkgygkbktuk
ktukbkgyggobkutk
ktukbggoggogktuk
kttkbkgoggokkttk
kukkkookookkkkuk
kkkkkkkkkkkkkkkk''',
'hq': '''...kk......kk...
...kmmk....kmmk.
...kmmmk...kmmmk
.kkkkkk..kkkkkk.
.kwekwek.kwekwek
.keeeeekkkeeeeek
.kettteekeettek.
.keeeekmmkeeeek.
.kekkekmmkekkek.
.keeeeeeeeeeeek.
.kteetteetteetk.
.keeeekkkkeeeek.
.keeekbbbbkeeek.
.kteekbcbbkeetk.
.keeekbbcbkeeek.
.kkkkkkkkkkkkkk.''',
}
def sprite(text, pal):
    rows = [r.ljust(16, '.')[:16] for r in text.split('\n')]; assert len(rows) == 16, len(rows)
    by = {}
    for y, r in enumerate(rows):
        x = 0
        while x < 16:
            ch = r[x].lower(); n = 1
            while x + n < 16 and r[x + n].lower() == ch: n += 1
            if ch != '.': by.setdefault(pal[ch], []).append(f'M{x*4} {y*4}h{n*4}v4h-{n*4}z')
            x += n
    return '<g shape-rendering="crispEdges">' + ''.join(f'<path d="{"".join(v)}" fill="{c}"/>' for c, v in by.items()) + '</g>'
for s in SIDES:
    pal = {**COMMON, **PX[s]}
    for n, t in SPR.items():
        b = sprite(t, pal)
        if n in ('hq', 'tower'): b = sprite(t, {**pal, 'e': {'fire': '#e0a08a', 'ice': '#a9c4e6'}[s], 't': {'fire': '#b86a54', 'ice': '#6f92c4'}[s], 'w': '#fff4ec' if s == 'fire' else '#f2f8ff'})
        put('pieces', 'pixel', n.replace('unit-', f'unit-{s}-') if n.startswith('unit') else f'{n}-{s}', '<path d="M8 60h48v4H8z" fill="#000" opacity=".22"/>' + b)
def grain(name, base, cols, seed, n, edge, extra=''):
    r = seed; by = {}
    def rnd():
        nonlocal r; r = (r * 1103515245 + 12345) % 2147483648; return r / 2147483648
    for _ in range(n):
        x, y, w = int(rnd() * 15), int(rnd() * 16), 1 + int(rnd() * 2)
        by.setdefault(cols[int(rnd() * len(cols))], []).append(f'M{x*4} {y*4}h{w*4}v4h-{w*4}z')
    put('boards', 'pixel', name, '<g shape-rendering="crispEdges">' + rect(base) + ''.join(f'<path d="{"".join(v)}" fill="{c}"/>' for c, v in by.items()) + f'<path d="M0 0h64v1H0z M0 0h1v64H0z" fill="{edge}" opacity=".55"/><path d="M0 63h64v1H0z M63 0h1v64H63z" fill="#000" opacity=".22"/>{extra}</g>')
grain('ground-neutral', '#8cb866', ('#7dab58', '#9cc677', '#749f50'), 5, 22, '#b4d68f'); grain('ground-fire', '#d98a62', ('#cb7850', '#e59c75', '#c06c46'), 8, 22, '#f0b592'); grain('ground-ice', '#a5cfe9', ('#93c0de', '#bbdff3', '#d6effb'), 11, 22, '#d9f0fb')
grain('ground-fire-cut-off', '#c9ab8c', ('#bd9e7f', '#d5b99c'), 8, 20, '#e0cbb3'); grain('ground-ice-cut-off', '#b9c8bf', ('#abbcb2', '#c8d5cd'), 11, 20, '#d8e2dc')
gem = '''................
................
................
......kkkk......
.....kyggyk.....
....kyggggok....
...kygyggggok...
...kggggggook...
...kgyggggook...
...kogggggook...
....kogggook....
.....kooook.....
......kkkk......
................
................
................'''
grain('ground-mine-spot', '#8cb866', ('#7dab58', '#9cc677', '#749f50'), 5, 22, '#b4d68f', at(8, 8, sprite(gem, COMMON), .75))
grain('ground-void', '#2b4a6b', ('#26425f', '#335779', '#3d6488'), 19, 18, '#335779')

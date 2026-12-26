"""Second drawings of four themes, after the owner's remarks: a calmer Stained glass, finer flowers for Art nouveau, a painted Kupka, Azulejos with dark pieces on pale tiles."""
import sys, io, contextlib
with contextlib.redirect_stdout(io.StringIO()):
    from sets2 import *
def grad(i, stops, kind='radial', pos='cx=".5" cy=".4" r=".7"'):
    return f'<{kind}Gradient id="{i}" {pos}>' + ''.join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in stops) + f'</{kind}Gradient>'
SH = lambda r=28.4, y=34.2: C(32.8, y, r, '#000', '', 0, 'opacity=".26"')

# ---------------------------------------------------------------- Stained glass: pale panes, few leads, deep pieces
LD = '#1a1512'
G3 = {'fire': dict(m='#b8281c', d='#7c140f', f='#ffedbd', l='#e8694a'), 'ice': dict(m='#1f55a8', d='#12316e', f='#eaf5fc', l='#5c9adf')}
L = lambda d, f, w=1.8: P(d, f, LD, w)
for s in SIDES:
    g = G3[s]
    ring = lambda field=g['f'], rim=g['m']: SH() + C(32, 32, 28.2, rim, LD, 2.2) + P('M32 3.8 V10 M32 54 V60.2 M3.8 32 H10 M54 32 H60.2', 'none', LD, 1.8) + C(32, 32, 22.4, field, LD, 2)
    robe = L('M12.6 43.4 C16 38.4 22 36.6 26 36 H38 C42 36.6 48 38.4 51.4 43.4 C47 50.4 40 54.4 32 54.4 C24 54.4 17 50.4 12.6 43.4Z', g['m'])
    face = L('M25.6 22 C25.6 17 38.4 17 38.4 22 L37.6 31 C36 35.6 34 37.4 32 37.4 C30 37.4 28 35.6 26.4 31Z', '#ffdfb4', 1.6)
    eyes = P('M28 27 h2.6 M33.4 27 h2.6', 'none', LD, 1.6)
    put('pieces', 'glass', f'unit-{s}-1', ring() + L('M46 20 h2.6 V47 L46 49.4Z', '#c98f3d', 1.2) + L('M47.3 10.6 L51 20.6 H43.6Z', '#eef3f5', 1.4) + robe + face + eyes + L('M17.4 23.4 C23 20 24 12.6 32 12.6 C40 12.6 41 20 46.6 23.4 C41 25.8 23 25.8 17.4 23.4Z', '#b9c4cc'))
    put('pieces', 'glass', f'unit-{s}-2', ring() + robe + L('M21.6 19 C21.6 10.6 42.4 10.6 42.4 19 V32 C42.4 36.6 37 39.4 32 39.4 C27 39.4 21.6 36.6 21.6 32Z', '#c3ced5') + L('M21.6 21.6 H42.4 V27 H21.6Z', LD, 1.4) + P('M32 12.6 V21 M32 27.6 V38.6', 'none', LD, 1.6) + L('M9.6 36 H28.4 V45.4 C28.4 51.6 23 55.4 19 57.4 C15 55.4 9.6 51.6 9.6 45.4Z', '#fff7df') + P('M19 37 V56 M10.6 44.4 H27.4', 'none', g['m'], 4))
    put('pieces', 'glass', f'unit-{s}-3', ring() + robe + face + eyes + L('M25.8 30 C28 33 36 33 38.2 30 L37 37.6 L32 43.4 L27 37.6Z', '#8c5a2b', 1.5) + L('M21.4 22 L19 9.4 L26.2 14.8 L32 6.4 L37.8 14.8 L45 9.4 L42.6 22Z', '#ffc233') + L('M13.6 42.6 C19 39 24 38.6 26.4 37.6 L32 44.4 L37.6 37.6 C40 38.6 45 39 50.4 42.6 L47 48 C41 45.6 36 47 32 51 C28 47 23 45.6 17 48Z', '#fffdf3', 1.5))
    put('pieces', 'glass', f'tower-{s}', ring() + L('M22.4 27 H41.6 L43.6 51 C40 54 36 54.4 32 54.4 C28 54.4 24 54 20.4 51Z', g['m']) + L('M18.6 15 h6 v4.4 h4.6 V15 h5.6 v4.4 h4.6 V15 h6 V28 H18.6Z', g['l']) + L('M28 54.2 V44 C28 39 36 39 36 44 V54.2Z', g['f'], 1.5))
    put('pieces', 'glass', f'mine-{s}', ring(g['d'], '#e0a12c') + L('M15.6 30 L24 19 H40 L48.4 30 L32 49.6Z', '#ffc233') + L('M24 19 L27 30 H15.6Z', '#fff0b0', 1.4) + L('M27 30 H37 L32 49.6Z', '#ffe07a', 1.4) + P('M40 19 L37 30 H48.4', 'none', LD, 1.4))
    church = 'M5.4 60 V25 L12 5 L18.6 25 L32 12.4 L45.4 25 L52 5 L58.6 25 V60Z'
    put('pieces', 'glass', f'hq-{s}', '<ellipse cx="33" cy="60.6" rx="28" ry="2.6" fill="#000" opacity=".3"/>' + P(church, g['f'], g['f'], 4.6) + L('M5.4 60 V25 H18.6 V60Z M45.4 60 V25 H58.6 V60Z', g['m']) + L('M5.4 25 L12 5 L18.6 25Z M45.4 25 L52 5 L58.6 25Z', g['d']) + L('M18.6 60 V25 L32 12.4 L45.4 25 V60Z', g['l']) + C(32, 30, 6.4, '#ffc233', LD, 1.7) + P('M32 23.6 V36.4 M25.6 30 H38.4', 'none', LD, 1.3) + L('M25.6 60 V48.6 C25.6 40.4 38.4 40.4 38.4 48.6 V60Z', g['d'], 1.7) + L('M9.4 46 V36 C9.4 32.4 14.6 32.4 14.6 36 V46Z M49.4 46 V36 C49.4 32.4 54.6 32.4 54.6 36 V46Z', g['f'], 1.3))
def pane(name, a, b, line, extra=''):
    put('boards', 'glass', name, rect(a) + P('M0 40 C16 30 26 44 40 34 C50 27 56 30 64 24 V64 H0Z', b) + P('M0 40 C16 30 26 44 40 34 C50 27 56 30 64 24', 'none', line, 1.3, 'opacity=".55"') + '<path d="M0 0 H64 V64 H0Z" fill="none" stroke="#3b322c" stroke-width="2.6"/>' + extra)
pane('ground-neutral', '#efecdf', '#e9e5d5', '#a39c88'); pane('ground-fire', '#e6b3a3', '#e0a797', '#9a5a4b'); pane('ground-ice', '#b2cbdf', '#a6c1d8', '#54779a')
pane('ground-fire-cut-off', '#ecd6cd', '#e7cec4', '#b08f84'); pane('ground-ice-cut-off', '#d6e0e8', '#cdd9e3', '#8ea1b2')
pane('ground-mine-spot', '#efecdf', '#e9e5d5', '#a39c88', P('M32 21 L43 32 L32 43 L21 32Z', '#ffc233', LD, 1.6) + P('M21 32 H43', 'none', LD, 1.2))
put('boards', 'glass', 'ground-void', rect('#2b2623') + '<path d="M0 0 H64 V64 H0Z" fill="none" stroke="#1e1a17" stroke-width="2.6"/>')

# ---------------------------------------------------------------- Art nouveau: enamel and gold, poppies and irises
EN = {'fire': dict(a='#8d2a37', b='#4b1220', c='#2c0a13', p=('#fbb287', '#e2583a', '#8f1c1c')), 'ice': dict(a='#256079', b='#123c56', c='#081f30', p=('#e6effb', '#86a9e0', '#34509e'))}
NG = '#e3bd6a'
def ndefs(s):
    e = EN[s]
    return '<defs>' + grad('e', ((0, e['a']), (.6, e['b']), (1, e['c']))) + grad('o', ((0, '#fbeab4'), (.45, '#d9aa4c'), (1, '#8d6220')), 'linear', 'x1="0" y1="0" x2="1" y2="1"') + grad('p', ((0, e['p'][2]), (.42, e['p'][1]), (1, e['p'][0])), 'radial', 'gradientUnits="userSpaceOnUse" cx="0" cy="0" r="12.5"') + grad('q', ((0, e['p'][2]), (.7, e['p'][1]), (1, e['p'][1])), 'radial', 'gradientUnits="userSpaceOnUse" cx="0" cy="0" r="12.5"') + grad('v', ((0, '#b8c48a'), (1, '#55704a')), 'linear', 'x1="0" y1="0" x2="0" y2="1"') + grad('w', ((0, '#fff6cf'), (.5, '#f6c25a'), (1, '#c97a1e'))) + '</defs>'
PET = 'M0 1.4 C-4.6 .6 -10 -3 -10 -7.4 C-9.8 -11 -6 -11.6 -4 -11.2 C-2.4 -12.8 1 -12.6 2.4 -11.6 C5.4 -12.4 9.6 -11 9.8 -7.2 C10 -3 5 .6 0 1.4Z'
def flower(s):
    e = EN[s]; ink = e['c']
    if s == 'fire':
        back = ''.join(at(0, 0, P(PET, 'url(#q)', ink, .55) + P('M-3 -2 C-4.6 -5 -5.4 -7.6 -5 -10 M3 -2 C4.6 -5 5.4 -7.6 5 -10', 'none', ink, .4, 'opacity=".5"'), 1, a) for a in (90, 270))
        front = ''.join(at(0, 0, P(PET, 'url(#p)', ink, .55) + P('M0 -2 V-10.6 M-2.6 -2 C-4.4 -5 -5.6 -7.6 -6 -10.4 M2.6 -2 C4.4 -5 5.6 -7.6 6 -10.4', 'none', e['p'][2], .45, 'opacity=".6"'), 1, a) for a in (0, 180))
        return back + front + C(0, 0, 3.5, '#1d0a10') + ''.join(C(3.7 * math.cos(a * math.pi / 5), 3.7 * math.sin(a * math.pi / 5), .6, '#f4cf74') for a in range(10)) + C(0, 0, 1.5, '#9db06a')
    m = lambda d, f, extra='': P(d, f, ink, .55) + extra
    fall = m('M-.4 1.6 C-5 -2.6 -12.4 -2.4 -14.4 3.4 C-15.8 8 -12.4 13.6 -8.4 13 C-5 12 -6 6.4 -.4 1.6Z', 'url(#q)', P('M-2 2 C-6 1.4 -9.6 3.6 -10.4 8.4', 'none', '#f4cf74', 1))
    std = m('M-.4 2.4 C-7 -1.4 -9.6 -8.6 -6 -14.6 C-2.6 -11.6 -.2 -6 -.4 2.4Z', 'url(#p)', P('M-1.4 0 C-4 -4 -5.4 -8 -5.4 -12', 'none', e['p'][2], .4, 'opacity=".55"'))
    flip = lambda b: f'<g transform="scale(-1 1)">{b}</g>'
    return fall + flip(fall) + std + flip(std) + m('M0 3 C-4.4 -2.4 -4.6 -11 0 -16.6 C4.6 -11 4.4 -2.4 0 3Z', 'url(#p)', P('M0 0 V-13 M-1.6 -1 C-2.6 -5 -2.4 -8.6 -1.2 -12 M1.6 -1 C2.6 -5 2.4 -8.6 1.2 -12', 'none', e['p'][2], .4, 'opacity=".5"')) + m('M0 1.4 C-4.6 4.6 -5 11.4 0 16.4 C5 11.4 4.6 4.6 0 1.4Z', 'url(#q)', P('M0 3 V9.6', 'none', '#f4cf74', 1.5))
STM = lambda d: P(d, 'none', '#1a2418', 2.6, 'opacity=".55"') + P(d, 'none', 'url(#v)', 1.5) if False else P(d, 'none', '#93a66c', 1.6)
BLADE = lambda d: P(d, 'url(#v)', '#16241a', .6)
for s in SIDES:
    e = EN[s]
    med = ndefs(s) + SH() + C(32, 32, 28.4, 'url(#o)', '#3d2a10', .9) + C(32, 32, 25.8, 'url(#e)', '#3d2a10', .8)
    whips = P('M9.6 40 C14 50 22 55.4 32 56 C42 55.4 50 50 54.4 40', 'none', NG, .8) + P('M12.4 44 C17 45 18.6 40.6 15.8 39 C13.6 38.4 12.8 40.8 14.4 41.4 M51.6 44 C47 45 45.4 40.6 48.2 39 C50.4 38.4 51.2 40.8 49.6 41.4', 'none', NG, .8)
    blades = BLADE('M31 56 C20 52 13.6 42 13.4 28 C20 35 28 44 31.6 56Z') + BLADE('M33 56 C44 52 50.4 42 50.6 28 C44 35 36 44 32.4 56Z')
    small = BLADE('M31.4 56 C24 53 18 48 16 41 C22 43.6 28.6 49 31.8 56Z') + BLADE('M32.6 56 C40 53 46 48 48 41 C42 43.6 35.4 49 32.2 56Z')
    f = flower(s); up = 2 if s == 'ice' else 0
    put('pieces', 'nouveau', f'unit-{s}-1', med + blades + STM('M32 56 C28 48 36 42 32 30') + at(32, 25 - up / 2, f, 1.22 if s == 'fire' else 1.04))
    put('pieces', 'nouveau', f'unit-{s}-2', med + whips + small + STM('M32 56 C33 46 19 46 21 32') + STM('M32 56 C30 44 46 42 43 26') + at(20.8, 31.4 - up, f, .84 if s == 'fire' else .74, -10) + at(43, 23.4, f, .84 if s == 'fire' else .74, 10))
    put('pieces', 'nouveau', f'unit-{s}-3', med + whips + small + STM('M32 56 C33 48 17 48 17.6 37') + STM('M32 56 C31 48 47 48 46.4 37') + STM('M32 56 C35 44 29 34 32 22') + at(17.8, 34.6 - up / 2, f, .7 if s == 'fire' else .6, -14) + at(46.2, 34.6 - up / 2, f, .7 if s == 'fire' else .6, 14) + at(32, 18.4, f, .82 if s == 'fire' else .72))
    leaf = P('M0 9 C-.8 4 -4.6 1.6 -9.4 .4 C-10.4 -5 -5.6 -10 -.8 -9 L0 -5.4 L.8 -9 C5.6 -10 10.4 -5 9.4 .4 C4.6 1.6 .8 4 0 9Z', 'url(#o)', '#3d2a10', .7) + P('M0 8 C-1 2 -4 -3 -7.4 -5.6 M0 8 C-.4 2 -2 -4 -3.6 -7.6 M0 8 C1 2 4 -3 7.4 -5.6 M0 8 C.4 2 2 -4 3.6 -7.6', 'none', '#7a5518', .5) + P('M0 9 C.4 12 -.6 14 -1.6 16', 'none', '#d9aa4c', 1.3)
    put('pieces', 'nouveau', f'mine-{s}', med + at(32, 20.6, leaf, 1.06) + at(20.6, 37, leaf, 1.0, -34) + at(43.4, 37, leaf, 1.0, 34))
    gold = lambda d, w=1: P(d, 'none', NG, w)
    amber = lambda d: P(d, 'url(#w)', '#2c1a08', .9)
    tw = 'M20.6 60 C23.4 48 23.6 38 22.6 28.4 C18.8 27 18 21.6 21.4 17.4 C25 13.4 29.6 10.4 32 2.6 C34.4 10.4 39 13.4 42.6 17.4 C46 21.6 45.2 27 41.4 28.4 C40.4 38 40.6 48 43.4 60Z'
    put('pieces', 'nouveau', f'tower-{s}', ndefs(s) + '<ellipse cx="33.4" cy="60.6" rx="15" ry="2.4" fill="#000" opacity=".3"/>' + P(tw, 'url(#o)', '#3d2a10', 3.6) + P(tw, 'url(#e)', 'url(#o)', 1.8) + gold('M22.6 28.4 C27 25.6 37 25.6 41.4 28.4', 1.6) + gold('M32 9 C28.4 14 25 17 24.4 22 M32 9 C35.6 14 39 17 39.6 22', .9) + amber('M28 45 V37.6 C28 31 36 31 36 37.6 V45Z') + P('M32 32.8 V45 M28 39 H36', 'none', '#2c1a08', .8) + gold('M24.6 58 C27.4 53 27 50 32 48.6 C37 50 36.6 53 39.4 58', 1) + C(32, 19.6, 2.6, 'url(#w)', '#2c1a08', .7))
    hq = 'M5.6 60 V34 C5.6 25 13 22.6 19 19 C26 14.6 30 10 32 2.6 C34 10 38 14.6 45 19 C51 22.6 58.4 25 58.4 34 V60Z'
    fan = ''.join(P(f'M32 46.6 L{F(32 + 13 * math.cos(a))} {F(43 - 13.6 * math.sin(a))}', 'none', '#2c1a08', .8) for a in (.3, .8, 1.57, 2.34, 2.84))
    put('pieces', 'nouveau', f'hq-{s}', ndefs(s) + '<ellipse cx="33.4" cy="60.6" rx="28" ry="2.6" fill="#000" opacity=".3"/>' + P(hq, 'url(#o)', '#3d2a10', 3.6) + P(hq, 'url(#e)', 'url(#o)', 1.8) + amber('M18.6 60 V45 C18.6 33.6 25 28.6 32 28.6 C39 28.6 45.4 33.6 45.4 45 V60Z') + fan + P('M26 60 V50 C26 44.6 38 44.6 38 50 V60Z', e['c'], '#2c1a08', .9) + amber('M9.6 50 V42 C9.6 37.4 15 37.4 15 42 V50Z') + amber('M49 50 V42 C49 37.4 54.4 37.4 54.4 42 V50Z') + gold('M15.6 60 V44.6 C15.6 32 23 25.4 32 25.4 C41 25.4 48.4 32 48.4 44.6 V60', 1.3) + gold('M32 12 C29 18 23 21.4 17.6 24.4 C12 27.6 8.8 30 9.4 34 C10.4 37 14 36 13.4 33.4 C12.8 31.8 11 32.4 11.6 33.8 M32 12 C35 18 41 21.4 46.4 24.4 C52 27.6 55.2 30 54.6 34 C53.6 37 50 36 50.6 33.4 C51.2 31.8 53 32.4 52.4 33.8', .9) + C(32, 20, 2.2, 'url(#w)', '#2c1a08', .7))
def paper(name, base, line, op, extra=''):
    d = 'M0 50 C13 51 14 25 28 21 C40 18 43 34 33 36 C27 36.6 26 30.4 30.6 29.6 M28 21 C47 14 51 48 64 50'
    put('boards', 'nouveau', name, rect(base) + f'<g opacity="{op}">' + P(d, 'none', line, 1.3) + f'<g transform="translate(0 3)">' + P('M0 50 C13 51 14 25 28 21 M36 21 C49 22 52 48 64 50', 'none', line, .6) + '</g></g>' + P('M0 63.5 H64 M63.5 0 V64', 'none', line, 1, 'opacity=".45"') + P('M0 .5 H64 M.5 0 V64', 'none', '#fff', 1, 'opacity=".3"') + extra)
paper('ground-neutral', '#efe6d1', '#a8966a', .42); paper('ground-fire', '#dfae99', '#8f4735', .36); paper('ground-ice', '#a9c2ca', '#3d6474', .36)
paper('ground-fire-cut-off', '#ead0c3', '#a97f70', .34); paper('ground-ice-cut-off', '#cfdbdd', '#7e979f', .34)
gink = P('M0 9 C-.8 4 -4.6 1.6 -9.4 .4 C-10.4 -5 -5.6 -10 -.8 -9 L0 -5.4 L.8 -9 C5.6 -10 10.4 -5 9.4 .4 C4.6 1.6 .8 4 0 9Z', '#d9aa4c', '#5c4014', .9) + P('M0 8 C-1 2 -4 -3 -7.4 -5.6 M0 8 C1 2 4 -3 7.4 -5.6 M0 9 C.4 12 -.6 14 -1.6 16', 'none', '#5c4014', .8)
paper('ground-mine-spot', '#efe6d1', '#a8966a', .42, at(32, 30, gink, 1.1))
paper('ground-void', '#26332f', '#4b5f57', .5)

# ---------------------------------------------------------------- Kupka: painted, in dabs of a brush
class Rnd:
    def __init__(self, n): self.r = n * 7919 + 13
    def __call__(self, a=0., b=1.): self.r = (self.r * 1103515245 + 12345) % 2147483648; return a + (b - a) * ((self.r >> 8) / 8388608)
rgb = lambda h: [int(h[i:i+2], 16) for i in (1, 3, 5)]
def lerp(a, b, t): return [x + (y - x) * t for x, y in zip(a, b)]
def tone(cols, t, rnd, jit=16):
    n = len(cols); t = (t % 1) * n; i = int(t) % n; u = t - int(t); u = u * u * (3 - 2 * u); c = lerp(rgb(cols[i]), rgb(cols[(i + 1) % n]), u); j = rnd(-jit, jit)
    return '#' + ''.join(f'{max(0, min(255, round(v + j + rnd(-jit / 3, jit / 3)))):02x}' for v in c)
def dab(cx, cy, r, a0, a1, w, c, op=.9):
    p = lambda a: f'{F(cx + r * math.cos(a))} {F(cy + r * math.sin(a))}'
    return f'<path d="M{p(a0)}A{F(r)} {F(r)} 0 0 1 {p(a1)}" stroke="{c}" stroke-width="{F(w)}" opacity="{F(op)}"/>'
def disc(cx, cy, r, cols, seed, turn=0, gap=2.5, contrast=1):
    """A disc painted ring by ring; the colours run round it, and each ring starts elsewhere."""
    rnd = Rnd(seed); b = C(cx, cy, r, cols[0]); k = 0; q = r - gap * .45
    while q > .6:
        n = max(3, round(2 * math.pi * q / 5.4)); off = turn + (k // 2) * .31 * contrast
        for i in range(n):
            a = 2 * math.pi * (i + rnd(-.2, .2)) / n
            b += dab(cx, cy, q + rnd(-.3, .3), a, a + 2 * math.pi / n * 1.45, gap * rnd(1.05, 1.5), tone(cols, a / (2 * math.pi) + off, rnd), rnd(.78, .98))
        q -= gap; k += 1
    return f'<g fill="none" stroke-linecap="round">{b}</g>'.replace(f'<circle', f'<circle stroke="none"', 1)
def strokes(clip, d, cols, seed, ang, box, w=3, ident='k'):
    """An area painted in strokes along one direction, from the first colour to the last."""
    rnd = Rnd(seed); x0, y0, x1, y1 = box; cx, cy = (x0 + x1) / 2, (y0 + y1) / 2; h = max(x1 - x0, y1 - y0) * .75; b = ''
    n = round(2 * h / (w * .72)); ca, sa = math.cos(ang), math.sin(ang)
    for i in range(n):
        o = -h + i * w * .72; px, py = cx - sa * o, cy + ca * o; a, e = rnd(-1, -.8) * h, rnd(.8, 1) * h; bend = rnd(-1.4, 1.4)
        t = min(.999, max(0, i / max(1, n - 1))) * (len(cols) - 1) / len(cols)
        b += f'<path d="M{F(px+ca*a)} {F(py+sa*a)}Q{F(px-sa*bend)} {F(py+ca*bend)} {F(px+ca*e)} {F(py+sa*e)}" stroke="{tone(cols, t, rnd)}" stroke-width="{F(w*rnd(.95,1.35))}" opacity="{F(rnd(.8,.98))}"/>'
    return f'<defs><clipPath id="{ident}{seed}"><path d="{d}"/></clipPath></defs><g clip-path="url(#{ident}{seed})"><path d="{d}" fill="{cols[0]}"/><g fill="none" stroke-linecap="round">{b}</g></g>'
KP = {'fire': ('#c81f22', '#f0641f', '#ffc441', '#fff1cf', '#f08a5a', '#8d1230', '#d8344a'), 'ice': ('#1a4fb8', '#2f94dc', '#8fdcdf', '#f2fbff', '#7fa4ea', '#1a2a78', '#5a55c8')}
DK = ('#17131d', '#2a2233', '#15121a', '#221a24'); GD = ('#e79a14', '#ffd04a', '#fff3c4', '#ffc02e', '#b8620c', '#f3a51e')
for s in SIDES:
    c = KP[s]
    night = SH(28.6) + C(32, 32, 28.6, '#fbf6ea') + disc(32, 32, 27.2, DK, 5, 0, 3.4)
    put('pieces', 'kupka', f'unit-{s}-1', night + disc(32, 32, 21.4, c, 11, .1, 3))
    put('pieces', 'kupka', f'unit-{s}-2', night + disc(40.6, 41, 13.2, c, 23, .55, 2.6) + disc(23, 23.4, 14, c, 21, .05, 2.6))
    put('pieces', 'kupka', f'unit-{s}-3', night + disc(43.4, 40, 11.2, c, 33, .7, 2.4) + disc(20.6, 40, 11.2, c, 32, .4, 2.4) + disc(32, 19.4, 11.6, c, 31, .05, 2.4))
    bars = ((12.5, 25, 8, (c[5], c[0])), (19.5, 10, 8, (c[1], c[2])), (27, 18, 7, (c[0], c[5])), (33, 3.4, 8.6, (c[2], c[3], c[1])), (41, 14, 7, (c[6], c[0])), (47, 28, 6, (c[5], c[6])))
    sil = ' '.join(f'M{x} {y} h{w} V60 h-{w}Z' for x, y, w, _ in bars)
    put('pieces', 'kupka', f'tower-{s}', '<path d="M14 30 H57 V62.4 H14Z" fill="#000" opacity=".25"/>' + P(sil, '#fbf6ea', '#fbf6ea', 4.4) + P(sil, '#17131d', '#17131d', 1.6) + ''.join(strokes('', f'M{x+.4} {y+.4} h{w-.8} V59.6 h-{w-.8}Z', cc, 40 + i, math.pi / 2, (x, y, x + w, 60), 2.4) for i, (x, y, w, cc) in enumerate(bars)))
    cath = 'M32 2.6 L58 24 L53 60 H11 L6 24Z'
    facets = (('M32 2.6 L41 10 L37 32 L24 27Z', (c[2], c[3]), 1.2, (24, 2, 41, 32)), ('M32 2.6 L24 27 L6 24Z', (c[1], c[0]), 2.4, (6, 2, 32, 27)), ('M41 10 L58 24 L37 32Z', (c[0], c[5]), .8, (37, 10, 58, 32)), ('M6 24 L24 27 L21 45 L8.6 43Z', (c[5], c[0]), .2, (6, 24, 24, 45)), ('M24 27 L37 32 L34 47 L21 45Z', (c[3], c[2], c[1]), 1.7, (21, 27, 37, 47)), ('M37 32 L58 24 L55.6 44 L34 47Z', (c[6], c[4]), 2.7, (34, 24, 58, 47)), ('M8.6 43 L21 45 L23 60 H11Z', (c[1], c[2]), 1.4, (8, 43, 23, 60)), ('M21 45 L34 47 L33 60 H23Z', (c[5], '#17131d'), 1.57, (21, 45, 34, 60)), ('M34 47 L55.6 44 L53 60 H33Z', (c[0], c[1]), .4, (33, 44, 56, 60)))
    put('pieces', 'kupka', f'hq-{s}', '<path d="M34 5 L60 27 L55 63 H13 L8 27Z" fill="#000" opacity=".25"/>' + P(cath, '#fbf6ea', '#fbf6ea', 4.4) + P(cath, '#17131d', '#17131d', 1.4) + ''.join(strokes('', d, cc, 60 + i, a, bx, 3) for i, (d, cc, a, bx) in enumerate(facets)) + P('M24 27 L37 32 L58 24 M6 24 L24 27 L21 45 L34 47 L55.6 44 M37 32 L34 47 L33 60 M32 2.6 L24 27 M41 10 L37 32 M8.6 43 L21 45 L23 60', 'none', '#17131d', .9, 'opacity=".75"'))
    put('pieces', 'kupka', f'mine-{s}', SH(28.6) + C(32, 32, 28.6, '#fbf6ea') + disc(32, 32, 27.2, (c[5], c[0], c[5], c[6]), 7, 0, 3.4) + disc(32, 32, 18.6, GD, 9, .1, 2.8))
def swirl(name, cols, seed, extra='', jit=5):
    """A ground of wide arcs round a corner, close in colour."""
    rnd = Rnd(seed); b = ''; k = 0; q = 90.
    while q > 0:
        n = max(2, round(q * 1.571 / 15))
        for i in range(n):
            a = -math.pi / 2 + (i + rnd(-.25, .25)) * (math.pi / 2) / n
            b += dab(0, 64, q + rnd(-.8, .8), a - .05, a + math.pi / 2 / n * 1.35, 7.4 * rnd(.95, 1.35), tone(cols, k * .13 + i * .06, rnd, jit), rnd(.7, .95))
        q -= 5.4; k += 1
    put('boards', 'kupka', name, rect(cols[0]) + f'<g fill="none" stroke-linecap="round">{b}</g>' + '<rect x=".5" y=".5" width="63" height="63" fill="none" stroke="#2a2233" stroke-width="1" opacity=".22"/>' + extra)
swirl('ground-neutral', ('#f1ece0', '#e9e3d5', '#f6f2e8', '#ece5d8'), 3); swirl('ground-fire', ('#e9ae98', '#e59f88', '#efbca4', '#e2a28f', '#edb596'), 4); swirl('ground-ice', ('#a9c4e4', '#9bb9de', '#b8d1ea', '#a5bbe0', '#a8cfe2'), 5)
swirl('ground-fire-cut-off', ('#ecd3c9', '#e8cac0', '#f0dbd2'), 4); swirl('ground-ice-cut-off', ('#d3deea', '#cad6e5', '#dce5ee'), 5)
swirl('ground-mine-spot', ('#f1ece0', '#e9e3d5', '#f6f2e8', '#ece5d8'), 3, C(32, 32, 11.6, '#17131d') + disc(32, 32, 10.6, GD, 9, .1, 2.6))
swirl('ground-void', ('#1d1923', '#26202e', '#18151d'), 6)

# ---------------------------------------------------------------- Azulejos: dark glazed pieces on pale tiles
A2 = {'fire': ('#a3240f', '#5f1206', '#f3b6a0'), 'ice': ('#174a9c', '#0b2657', '#a9caf0')}
WH = '#fffdf6'
for s in SIDES:
    m, d, l = A2[s]
    plate = SH() + C(32, 32, 28.4, WH, d, 1.4) + C(32, 32, 25.6, m, d, 1)
    sea = P('M11 46.6 q3.5 -3.2 7 0 t7 0 t7 0 t7 0 t7 0 t7 0', 'none', l, 2) + P('M17 51.6 q3 -2.6 6 0 t6 0 t6 0 t6 0 t6 0', 'none', l, 1.6)
    hull = P('M12.6 36 L18.4 39 H45.6 L52.4 34.4 C51.6 41.6 47.6 45.8 41 45.8 H23 C17.4 45.8 13.4 42.2 12.6 36Z', WH, d, 1.2)
    def sail(x, y, w, h, x2=.16): return P(f'M{x} {y} H{x+w} C{F(x+w*1.26)} {F(y+h*.35)} {F(x+w*1.26)} {F(y+h*.65)} {x+w} {y+h} H{x} C{F(x+w*.22)} {F(y+h*.65)} {F(x+w*.22)} {F(y+h*.35)} {x} {y}Z', WH, d, 1.1)
    cross = lambda x, y, k=1: P(f'M{x} {y-4*k} V{y+4*k} M{x-3.4*k} {y} H{x+3.4*k}', 'none', m, 2.2)
    mast = lambda x, y: P(f'M{x} {y} V38', 'none', WH, 2)
    put('pieces', 'azulejo', f'unit-{s}-1', plate + sea + mast(31.4, 9.6) + hull + sail(21, 13.6, 18, 21) + cross(32, 24, 1.3))
    put('pieces', 'azulejo', f'unit-{s}-2', plate + sea + mast(22.8, 14) + mast(40.4, 10.6) + hull + sail(15, 18, 12.6, 17) + sail(32.6, 15, 13, 20) + cross(41, 25, 1))
    put('pieces', 'azulejo', f'unit-{s}-3', plate + sea + mast(18.6, 18) + mast(31.6, 8.6) + mast(45.2, 17) + hull + sail(13.2, 22, 8.4, 13.4) + sail(25.2, 13, 11.6, 22) + sail(40.6, 21, 7.8, 13.4) + cross(32.4, 24, 1))
    belem = [('M12 60 V44 h4 v-3 h3 v3 h4 v-3 h3 v3 h0 V60Z M38 60 V44 h3 v-3 h3 v3 h3 v-3 h3 v3 h2 V60Z', m), ('M21 60 V17 H43 V60Z', m), ('M18.4 9 h5.6 v4.4 h5 V9 h6 v4.4 h5 V9 h5.6 V21 H18.4Z', d)]
    put('pieces', 'azulejo', f'tower-{s}', '<ellipse cx="33" cy="60.6" rx="21" ry="2.6" fill="#000" opacity=".3"/>' + rimmed(belem, WH, 5) + ''.join(P(q, f, d, 1.1) for q, f in belem) + P('M32 26.6 V40 M26 33 H38', 'none', WH, 3) + P('M27.6 60 V52.6 C27.6 47.4 36.4 47.4 36.4 52.6 V60Z', WH))
    pal = [('M4 60 V29 H60 V60Z', m), ('M8.6 29 C8.6 16.6 21.4 16.6 21.4 29Z M42.6 29 C42.6 16.6 55.4 16.6 55.4 29Z', d), ('M21 32 V19 C21 5.6 43 5.6 43 19 V32Z', d)]
    put('pieces', 'azulejo', f'hq-{s}', '<ellipse cx="33" cy="60.8" rx="28" ry="2.4" fill="#000" opacity=".3"/>' + rimmed(pal, WH, 4.6) + ''.join(P(q, f, d, 1) for q, f in pal) + P('M32 8 V2.6', 'none', d, 2) + P('M4.6 34.6 H59.4', 'none', WH, 1.8) + ''.join(P(f'M{x} 60 V46.6 C{x} 39 {x+w} 39 {x+w} 46.6 V60Z', WH) for x, w in ((8.6, 9), (26.6, 10.8), (46.4, 9))) + P('M32 13.6 V25 M27 19 H37', 'none', WH, 2.8))
    sun = ''.join(at(32, 32, P('M-3.4 -11 L0 -21.4 L3.4 -11Z', '#ffc531'), 1, a * 30) for a in range(12))
    put('pieces', 'azulejo', f'mine-{s}', plate + sun + C(32, 32, 11.4, '#ffd75e', d, 1.4) + P('M27.6 30.4 h2.8 M33.6 30.4 h2.8 M28.4 35.6 C30 37.8 34 37.8 35.6 35.6', 'none', d, 1.6))
def glaze(name, base, a, op, extra=''):
    corner = ''.join(P(sector(x, y, 11.4, 13.2, q, q + 90), a) + P(f'M{x} {y} L{x + (9 if x == 0 else -9)} {y + (9 if y == 0 else -9)}', 'none', a, 2.6) for x, y, q in ((0, 0, 90), (64, 0, 180), (64, 64, 270), (0, 64, 0)))
    star = ''.join(at(32, 32, P('M0 -2 C3 -5 3 -9 0 -12.6 C-3 -9 -3 -5 0 -2Z', a), 1, q) for q in (0, 90, 180, 270))
    put('boards', 'azulejo', name, rect(base) + f'<g opacity="{op}">{corner}{star}</g>' + '<rect x="1.4" y="1.4" width="61.2" height="61.2" fill="none" stroke="#fff" stroke-width="1.2" opacity=".55"/><rect width="64" height="64" fill="none" stroke="#5d6470" stroke-width="1.3" opacity=".6"/>' + extra)
glaze('ground-neutral', '#f7f5ec', '#b9bdb6', .32); glaze('ground-fire', '#f3c6b3', '#c4583a', .26); glaze('ground-ice', '#bdd4ee', '#3f72b4', .26)
glaze('ground-fire-cut-off', '#f4e2d9', '#cb8f7c', .24); glaze('ground-ice-cut-off', '#e0e8f0', '#8098b4', .24)
glaze('ground-mine-spot', '#f7f5ec', '#b9bdb6', .32, C(32, 32, 13.4, '#f7f5ec') + ''.join(at(32, 32, P('M-2.2 -6 L0 -12 L2.2 -6Z', '#e9a41c'), 1, a * 45) for a in range(8)) + C(32, 32, 6.6, '#ffcf4a', '#7a4c06', 1.3))
put('boards', 'azulejo', 'ground-void', rect('#3f444d') + '<rect x="1.4" y="1.4" width="61.2" height="61.2" fill="none" stroke="#4b515b" stroke-width="1.4"/>')

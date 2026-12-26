"""Three Art nouveau proposals: Guimard's metro entrances (metro), carved Paris facades (facade), Mucha's posters (affiche)."""
import io, contextlib, re, math
with contextlib.redirect_stdout(io.StringIO()):
    from sets3 import *
def curve(d, n=14):
    """The points of a path of absolute M, C and S commands."""
    t = re.findall(r'[MCS]|-?\d*\.?\d+', d); pts = []; i = 0; cmd = ''; cur = ctl = (0, 0)
    num = lambda k: [(float(t[i + 2 * j]), float(t[i + 2 * j + 1])) for j in range(k)]
    while i < len(t):
        if t[i] in 'MCS': cmd = t[i]; i += 1
        if cmd == 'M': cur, = num(1); i += 2; pts.append(cur); ctl = cur; continue
        if cmd == 'C': a, b, e = num(3); i += 6
        else: (b, e) = num(2); a = (2 * cur[0] - ctl[0], 2 * cur[1] - ctl[1]); i += 4
        for k in range(1, n + 1):
            u = k / n; v = 1 - u
            pts.append(tuple(v**3 * cur[q] + 3 * v * v * u * a[q] + 3 * v * u * u * b[q] + u**3 * e[q] for q in (0, 1)))
        cur, ctl = e, b
    return pts
def whipl(d, w0, w1, wm=None, fill='#000', stroke='', sw=0):
    """A line that swells and thins, as a whiplash of cast iron: widths at its start, end and (if given) middle."""
    p = curve(d); L, R = [], []; n = len(p) - 1
    for i, (x, y) in enumerate(p):
        a, b = p[max(0, i - 1)], p[min(n, i + 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; q = math.hypot(dx, dy) or 1; u = i / n
        w = (w0 + (w1 - w0) * u) if wm is None else (w0 + (wm - w0) * u * 2 if u < .5 else wm + (w1 - wm) * (u * 2 - 1))
        L.append((x - dy / q * w / 2, y + dx / q * w / 2)); R.append((x + dy / q * w / 2, y - dx / q * w / 2))
    pts = L + R[::-1]
    return P('M' + 'L'.join(f'{x:.1f} {y:.1f}' for x, y in pts) + 'Z', fill, stroke, sw)
def flipx(b): return f'<g transform="matrix(-1 0 0 1 64 0)">{b}</g>'
def both(b): return b + flipx(b)

# ================================================================ A: the metro of Hector Guimard
M = {'fire': dict(hi='#c4412c', lo='#7d1c14', ink='#33090a', l0='#fff3b0', l1='#ffb13b', l2='#e2571a'), 'ice': dict(hi='#2e6aa6', lo='#173e70', ink='#081d38', l0='#ffffff', l1='#b5e6f7', l2='#4fa3d6')}
IR, IRH, IRD = '#4f8a6c', '#a9d3b2', '#10261d'
def mdefs(s):
    c = M[s]; return '<defs>' + grad('e', ((0, c['hi']), (1, c['lo'])), 'radial', 'cx=".5" cy=".36" r=".72"') + grad('b', ((0, c['l0']), (.45, c['l1']), (1, c['l2'])), 'radial', 'cx=".45" cy=".5" r=".62"') + grad('i', ((0, '#8dc3a0'), (.5, IR), (1, '#2c5b45')), 'linear', 'x1="0" y1="0" x2="0" y2="1"') + '</defs>'
IRON = lambda d, a, b, m=None: whipl(d, a + 1.7, b + 1.7, None if m is None else m + 1.7, IRD) + whipl(d, a, b, m, 'url(#i)') + whipl(d, a * .28, b * .28, None if m is None else m * .28, IRH)
ESC = 'M32 3.4 C40 3.4 45 6 50.6 5.4 C57.6 5 61 10.6 60.4 18 C59.8 25 58.6 29 58.4 35 C58.2 46 50.6 51.6 43.6 55.4 C39 58 36.4 60.8 32 60.8 C27.6 60.8 25 58 20.4 55.4 C13.4 51.6 5.8 46 5.6 35 C5.4 29 4.2 25 3.6 18 C3 10.6 6.4 5 13.4 5.4 C19 6 24 3.4 32 3.4Z'
def lamp(k=1, rot=0, x=0, y=0):
    """A glass bud under its iron hood; (0, 0) is where the stem holds it."""
    b = P('M0 .4 C5 1.4 8 7 7 13 C6 17.6 2.6 20.4 0 22.6 C-2.6 20.4 -6 17.6 -7 13 C-8 7 -5 1.4 0 .4Z', 'url(#b)', IRD, 1.3) + P('M-2.4 5.6 C-4.6 9 -4.4 13.4 -2.4 16.6', 'none', '#fff', 1.4, 'opacity=".8"')
    b += P('M0 -3.4 C3.4 -3 6.4 -.6 7.8 2.4 C9 5 8.8 7.6 7.6 9.4 C7.4 6 5.6 3.4 2.6 3.2 C1.4 3.4 .6 5 0 7.6 C-.6 5 -1.4 3.4 -2.6 3.2 C-5.6 3.4 -7.4 6 -7.6 9.4 C-8.8 7.6 -9 5 -7.8 2.4 C-6.4 -.6 -3.4 -3 0 -3.4Z', 'url(#i)', IRD, 1.1) + P('M0 -1.8 V3 M-2 -1.4 C-4.6 -.6 -6.4 1.2 -7.2 3.8 M2 -1.4 C4.6 -.6 6.4 1.2 7.2 3.8', 'none', IRH, .7)
    return at(x, y, b, k, rot)
for s in SIDES:
    c = M[s]; esc = '<g transform="translate(1.2 2.2)" opacity=".28">' + P(ESC, '#000') + '</g>'
    frame = mdefs(s) + esc + P(ESC, 'url(#i)', IRD, 1.2) + P(ESC, 'url(#e)', IRD, 1.1, 'transform="translate(3.5 3.5) scale(.89)"') + P(ESC, 'none', IRH, .7, 'transform="translate(1.3 1.3) scale(.96)" opacity=".8"')
    foot = both(IRON('M32 57 C24 57 15.6 52 13 44.6 C12 41 15.4 39.6 16.8 42.2', 2.6, .8))
    # one lamp on a stem that bends like a stalk
    put('pieces', 'metro', f'unit-{s}-1', frame + IRON('M30 57 C36 46 17 38 21 24 C23.4 14.4 35 10.6 38.4 17', 5.2, 2.6) + IRON('M27.4 44 C35 44 44.6 47 46.6 39.4 C47 36.4 43.4 36 43.4 38.6', 2.6, .8) + IRON('M21.4 27 C17 26 12.6 22.4 14.4 17.6 C15.6 15.4 18 17 16.8 18.8', 2, .7) + lamp(1.24, -4, 38.6, 18))
    pair = both(IRON('M30 57 C31 48 12.6 46 12.4 31 C12.4 19 20 11.6 23 17.6', 4.6, 2.3) + IRON('M28.6 50 C31 46 27.4 41.6 24.4 44 C22.8 46 25.4 47.6 26.2 46', 1.8, .7))
    put('pieces', 'metro', f'unit-{s}-2', frame + pair + lamp(1.14, 7, 22.6, 17.8) + lamp(1.14, -7, 41.4, 17.8))
    trio = both(IRON('M30 57 C29 50 11.6 50 11.8 38.4 C12 29.6 17.8 25.4 19.6 29', 3.6, 1.9)) + IRON('M32 57 C29.6 46 35 36 32 13.6', 4.4, 2.2)
    put('pieces', 'metro', f'unit-{s}-3', frame + trio + lamp(.86, 6, 19.2, 28.6) + lamp(.86, -6, 44.8, 28.6) + lamp(1.0, 0, 32, 12.4))
    gold = grad('g', ((0, '#fff6c9'), (.45, '#f6c445'), (1, '#b0741a')), 'radial', 'cx=".38" cy=".32" r=".75"')
    CR = '#f6eed8'
    def nuggets(k=1):
        """Gold: three bars, one on two."""
        bar = lambda x, y: P(f'M{x-7.4} {y} L{x-5.4} {y-6} H{x+5.4} L{x+7.4} {y}Z', 'url(#g)', '#3b2506', 1.2 / k) + P(f'M{x-5.4} {y-6} L{x-4} {y-8.4} H{x+4} L{x+5.4} {y-6}Z', '#fff0b4', '#3b2506', 1.2 / k) + P(f'M{x-4.2} {y-2} H{x-.6}', 'none', '#fffbe0', 1.2 / k)
        return bar(-7.2, 0) + bar(7.2, 0) + bar(0, -7)
    # the mine: the mouth of a tunnel, and a wagon of gold coming out of it
    out = 'M4 60.4 V33 C4 14.6 16 5.4 32 4 C48 5.4 60 14.6 60 33 V60.4Z'; hole = 'M13.6 60.4 V35 C13.6 21.6 21.6 14.8 32 14.8 C42.4 14.8 50.4 21.6 50.4 35 V60.4Z'
    bricks = ''.join(P(f'M{F(32 + 19 * math.cos(a))} {F(34 - 19.6 * math.sin(a))} L{F(32 + 27 * math.cos(a))} {F(34 - 28 * math.sin(a))}', 'none', c['ink'], .9, 'opacity=".6"') for a in [math.pi * k / 10 for k in range(11)]) + ''.join(P(f'M4.8 {y} H13.6 M50.4 {y} H59.2', 'none', c['ink'], .9, 'opacity=".6"') for y in (42, 50))
    put('pieces', 'metro', f'mine-{s}', mdefs(s).replace('</defs>', gold + '</defs>') + '<ellipse cx="33.4" cy="61" rx="29" ry="2.2" fill="#000" opacity=".3"/>' + P(out, CR, CR, 4) + P(out, 'url(#e)', IRD, 1.4) + bricks + P(hole, '#0b1512', IRD, 1.2) + P('M18 60.4 V36 C18 24.6 24 19 32 19 C40 19 46 24.6 46 36 V60.4Z', '#1d2f29') + P('M22.6 60.4 V38 C22.6 28.6 27 24 32 24 C37 24 41.4 28.6 41.4 38 V60.4Z', '#33493f') + both(IRON('M12.6 60 C15.6 50 11.4 42 13 32.6 C15 22 22.6 16 31 15.4', 3.2, 1.8)) + at(32, 15.4, P('M0 -6 C3 -3.6 8 -3 9 1 C6 3.6 2.6 3 0 6.6 C-2.6 3 -6 3.6 -9 1 C-8 -3 -3 -3.6 0 -6Z', 'url(#i)', IRD, 1.2) + P('M0 -3.4 V3.6 M-1.4 .6 C-3.6 -.4 -5.4 -.4 -7 .6 M1.4 .6 C3.6 -.4 5.4 -.4 7 .6', 'none', IRH, .9)) + P('M14 60 H50', 'none', '#8ea79a', 1.6) + at(32, 43.4, nuggets(.98), .98) + P('M16 42.4 C22 44 42 44 48 42.4 C47.4 48 45.6 52.6 43 55 H21 C18.4 52.6 16.6 48 16 42.4Z', 'url(#i)', IRD, 1.4) + P('M19.4 46 C23.6 49 28.4 47.6 32 52 C35.6 47.6 40.4 49 44.6 46', 'none', IRH, 1.1) + ''.join(C(x, 56.6, 3.3, '#24483a', IRD, 1.3) + C(x, 56.6, 1, IRH) for x in (24, 40)))
    # the tower: a trunk of iron that rises from its roots, and a lantern under petals
    trunk = 'M11.6 60.6 C19.6 58.4 22.4 50 22.6 41 C22.8 35 22 31 21 27 H43 C42 31 41.2 35 41.4 41 C41.6 50 44.4 58.4 52.4 60.6Z'
    room = 'M22.4 29 C18.6 22 19.6 14.4 24.4 10.4 H39.6 C44.4 14.4 45.4 22 41.6 29Z'; ring = 'M14.6 26.2 C22 29.6 42 29.6 49.4 26.2 C49.6 28.6 48.8 31 47 32.6 C40 35.2 24 35.2 17 32.6 C15.2 31 14.4 28.6 14.6 26.2Z'
    petals = 'M16.4 15.6 C17.4 9 27 8.4 30 5 C31 3.8 31.6 2.6 32 1.2 C32.4 2.6 33 3.8 34 5 C37 8.4 46.6 9 47.6 15.6 C44.4 12.6 40.4 11.8 37 13 C35 13.8 33.4 14 32 15.2 C30.6 14 29 13.8 27 13 C23.6 11.8 19.6 12.6 16.4 15.6Z'
    put('pieces', 'metro', f'tower-{s}', mdefs(s) + '<ellipse cx="33.4" cy="61" rx="22" ry="2.2" fill="#000" opacity=".3"/>' + ''.join(P(q, CR, CR, 4.4) for q in (trunk, room, ring, petals)) + P(trunk, 'url(#e)', IRD, 1.4) + both(IRON('M12.4 60 C20.6 57.4 24 50 24 41 C24 36 23.4 33 22.6 29', 3.4, 2) + whipl('M31.4 59 C31 50 26.4 46 27.6 38.6 C28.4 35 31.4 35.6 30.6 38.4', 2, .8, None, c['l1'])) + P(room, 'url(#b)', IRD, 1.4) + P('M28 13 C26.4 18 26.6 23.4 28.4 28 M36 13 C37.4 18 37.4 23.4 35.6 28', 'none', IRD, 1.2) + P('M23.6 17 C22.8 20 23 22.6 23.8 25', 'none', '#fff', 1.5, 'opacity=".7"') + P(ring, 'url(#i)', IRD, 1.4) + P('M16 28.4 C23 31.4 41 31.4 48 28.4', 'none', IRH, 1) + P(petals, 'url(#i)', IRD, 1.3) + P('M32 5 V12.6 M29.4 7.8 C27 9.4 25.8 11 25.4 13 M34.6 7.8 C37 9.4 38.2 11 38.6 13', 'none', IRH, .9))
    # the headquarters: a fan of glass, open like a shell, over the stairs
    fan = 'M32 29 C20 28.4 8 22.6 2.4 11.6 C6.6 8.4 11 8 14.6 9.6 C16.4 5.4 21 3.4 25.2 5.2 C27 2.6 29.6 1.6 32 1.6 C34.4 1.6 37 2.6 38.8 5.2 C43 3.4 47.6 5.4 49.4 9.6 C53 8 57.4 8.4 61.6 11.6 C56 22.6 44 28.4 32 29Z'
    ribs = both(P('M31.4 28 C27 22 19 16 14.6 9.6 M31.6 28 C29.6 20 27 13 25.2 5.2 M31 28.6 C22 26.6 10 20 4.4 12.4', 'none', IRD, 1.3) + P('M29 20 C27.4 15 26 11.4 24.4 8.4 M22.4 18 C19 15 16.6 12.8 14 11.6', 'none', '#fff', 1, 'opacity=".6"'))
    wall = 'M6.4 60.4 V33 H57.6 V60.4Z'; panel = 'M8.6 60 V38 C12 34.6 18.6 34.6 21.6 38.4 C22.6 45 22 53 21.6 60Z'
    sign = 'M9.6 28.4 C17 25.8 47 25.8 54.4 28.4 C55.8 31.4 55.8 34.4 54.4 37.4 C47 39.6 17 39.6 9.6 37.4 C8.2 34.4 8.2 31.4 9.6 28.4Z'
    word = 'M15.4 36 V30.2 L18 34 L20.6 30.2 V36 M29 30.2 h-4 V36 h4 M25 33 h3.2 M31.4 30.2 h5.4 M34.1 30.2 V36 M39.4 36 V30.2 h2.2 c2.6 0 2.6 3 0 3 h-2.2 M41.4 33.2 L43.8 36 M48.6 30.1 c-3.4 0 -3.4 6 0 6 c3.4 0 3.4 -6 0 -6'
    steps = P('M22.4 60.4 V47 C22.4 40.6 41.6 40.6 41.6 47 V60.4Z', '#0b1512', IRD, 1.2) + ''.join(P(f'M{32-w} {y} H{32+w}', 'none', col, 2.1) for w, y, col in ((8.6, 59.2, '#c9d8cc'), (7.6, 56, '#9db3a4'), (6.6, 53, '#6f877a'), (5.6, 50.2, '#465b50')))
    put('pieces', 'metro', f'hq-{s}', mdefs(s) + '<ellipse cx="33.4" cy="61" rx="29" ry="2.2" fill="#000" opacity=".3"/>' + P(fan, CR, CR, 4.2) + P(wall, CR, CR, 4) + P(sign, CR, CR, 3) + P(wall, 'url(#i)', IRD, 1.4) + both(P(panel, 'url(#e)', IRD, 1.2) + whipl('M12.4 58 C10 50 19.4 49 17.4 42.6 C16.4 40 13 41 14 43.6', 2, .8, None, c['l1']) + whipl('M15 58 C16.4 54.6 19 54 19 50.6', 1.4, .6, None, c['l1'])) + steps + both(IRON('M23 60.4 C21.4 52 24.4 46 21.4 38', 3, 1.6)) + P(fan, 'url(#b)', IRD, 1.5) + ribs + P(fan, 'none', IRD, 2.8) + P(fan, 'none', '#7fb893', 1.2) + P(sign, '#f8e9b6', IRD, 1.4) + P(word, 'none', '#1f4a37', 1.7) + at(32, 25, P('M0 -8 C2 -5.6 6 -5 7.4 -1 C6 1.6 3 2 0 4.4 C-3 2 -6 1.6 -7.4 -1 C-6 -5 -2 -5.6 0 -8Z', 'url(#i)', IRD, 1.2) + P('M0 -5.4 V2 M-1.2 .4 C-2.6 -1.6 -4 -2 -5.4 -1.6 M1.2 .4 C2.6 -1.6 4 -2 5.4 -1.6', 'none', IRH, .9)))
def iron(name, base, line, op, extra=''):
    """A bevelled tile of the stations, with a curl of the railings at two corners."""
    d = whipl('M4 24 C5 12 12 5 24 4', .6, .6, 2, line) + whipl('M6 30 C6 16 16 6 21 10 C24 13 19 17.6 16.4 14.6', .6, .8, 1.8, line)
    put('boards', 'metro', name, rect(base) + P('M0 0 H64 L57 7 H7Z', '#fff', '', 0, 'opacity=".5"') + P('M0 0 V64 L7 57 V7Z', '#fff', '', 0, 'opacity=".24"') + P('M64 0 V64 L57 57 V7Z', '#1c3027', '', 0, 'opacity=".07"') + P('M0 64 H64 L57 57 H7Z', '#1c3027', '', 0, 'opacity=".14"') + f'<g opacity="{op}">{at(7, 7, d, .8)}{at(57, 57, d, .8, 180)}</g>' + '<rect x=".5" y=".5" width="63" height="63" fill="none" stroke="#1c3027" stroke-width="1" opacity=".28"/>' + extra)
iron('ground-neutral', '#ece8d8', '#7f9c86', .2); iron('ground-fire', '#e6b49d', '#a04a34', .2); iron('ground-ice', '#b3cadb', '#3f6b93', .2)
iron('ground-fire-cut-off', '#ecd5ca', '#b08474', .18); iron('ground-ice-cut-off', '#d6e0e6', '#8199ad', .18)
iron('ground-mine-spot', '#ece8d8', '#7f9c86', .2, '<defs>' + grad('g', ((0, '#fff6c9'), (.45, '#f6c445'), (1, '#b0741a')), 'radial', 'cx=".38" cy=".32" r=".75"') + '</defs>' + at(32, 39.4, nuggets(.86), .86))
put('boards', 'metro', 'ground-void', rect('#20352c') + '<rect x=".5" y=".5" width="63" height="63" fill="none" stroke="#2f4a3e" stroke-width="1"/>')

# ================================================================ B: carved facades of Paris
V = {'fire': dict(w='#b5432e', d='#7a2417', l='#e58a63', ink='#2f0f0a'), 'ice': dict(w='#2f659c', d='#183f6b', l='#86b6dc', ink='#0c1f36')}
ST, STL, STD, STI = '#f3e6c8', '#fff8e6', '#c9ae7e', '#4a3820'
OMG = 'M-7 11 C-6.4 6 -8.2 1 -7.8 -3 C-7.4 -8.6 -4 -11 0 -11 C4 -11 7.4 -8.6 7.8 -3 C8.2 1 6.4 6 7 11Z'
def fdefs(s):
    c = V[s]; return '<defs>' + grad('w', ((0, c['l']), (.25, c['w']), (1, c['d'])), 'linear', 'x1="0" y1="0" x2=".3" y2="1"') + grad('s', ((0, STL), (.6, ST), (1, STD)), 'linear', 'x1="0" y1="0" x2=".5" y2="1"') + grad('y', ((0, '#fff6c4'), (.6, '#ffcf62'), (1, '#e08a2a')), 'radial', 'cx=".5" cy=".6" r=".7"') + grad('z', ((0, '#a9bcc4'), (1, '#5c717b')), 'linear', 'x1="0" y1="0" x2="1" y2="1"') + '</defs>'
def window(x, y, k):
    """A window as wide at the head as an omega, its bars like stems."""
    o = P(OMG, 'url(#s)', STI, 1.1 / k, 'transform="scale(1.32 1.27)"') + P(OMG, 'url(#y)', STI, 1.3 / k)
    return at(x, y, o + P('M-1.1 11 V-1.8 M1.1 11 V-1.8 M-7.6 -1 C-4 -3.4 4 -3.4 7.6 -1 M-2.6 -2.6 C-4.6 -5 -4 -8 -2.6 -10 M2.6 -2.6 C4.6 -5 4 -8 2.6 -10', 'none', STI, 1.05 / k) + P('M-5.6 9 V1.4 M5.4 9 V1.4', 'none', '#fff', 1.1, 'opacity=".55"'), k)
def balcony(x0, x1, y, h=8):
    """A wrought iron balcony that swells in the middle."""
    m = (x0 + x1) / 2; w = x1 - x0; b = P(f'M{x0} {y} C{x0-1.4} {y+h*.5} {x0} {y+h} {x0+2} {y+h} H{x1-2} C{x1} {y+h} {x1+1.4} {y+h*.5} {x1} {y}Z', '#1f1d1b', ST, .9)
    n = max(2, round(w / 7)); g = ''
    for i in range(n):
        u = x0 + w * (i + .5) / n; q = w / n * .42
        g += P(f'M{F(u-q)} {F(y+h-1.4)} C{F(u-q)} {F(y+h*.2)} {F(u+q*.2)} {F(y+h*.1)} {F(u+q*.3)} {F(y+h*.45)} C{F(u+q*.3)} {F(y+h*.75)} {F(u-q*.3)} {F(y+h*.7)} {F(u-q*.1)} {F(y+h*.45)}', 'none', '#e9c877', 1)
    return b + g + P(f'M{x0-.6} {y} H{x1+.6}', 'none', '#e9c877', 1.3)
def carve(d, w0=1, w1=.8, wm=2.2): return whipl(d, w0 + 1, w1 + 1, wm + 1, STI) + whipl(d, w0, w1, wm, STL)
BAY = 'M5.4 60 C6.6 50 4 40 4.6 28 C5 15 13 12.6 20 10 C26 7.6 29 6 32 3 C35 6 38 7.6 44 10 C51 12.6 59 15 59.4 28 C60 40 57.4 50 58.6 60Z'
for s in SIDES:
    c = V[s]
    bay = fdefs(s) + '<ellipse cx="33.4" cy="60.8" rx="28.6" ry="2.4" fill="#000" opacity=".3"/>' + P(BAY, 'url(#s)', STI, 1.4) + P(BAY, 'url(#w)', STI, 1.1, 'transform="translate(4.2 6) scale(.87 .885)"') + both(carve('M9 58 C12 48 6.6 38 8.6 27 C10 19.6 17 18.6 21.4 15 C23.4 12.8 21 10.4 19 12', 1.6, .7, 2.4))
    leafy = at(32, 9.6, P('M0 -4.4 C2.4 -2.6 6.4 -2 7.4 1.4 C5 3.6 2 3 0 6 C-2 3 -5 3.6 -7.4 1.4 C-6.4 -2 -2.4 -2.6 0 -4.4Z', 'url(#s)', STI, 1) + P('M0 -2 V3.4 M-1 .6 L-4.4 .8 M1 .6 L4.4 .8', 'none', STI, .7))
    put('pieces', 'facade', f'unit-{s}-1', bay + window(32, 32.6, 1.36) + balcony(18.6, 45.4, 47.4, 9.4) + leafy)
    put('pieces', 'facade', f'unit-{s}-2', bay + window(21, 33.6, 1.0) + window(43, 33.6, 1.0) + balcony(10.8, 53.2, 46, 9.8) + leafy)
    put('pieces', 'facade', f'unit-{s}-3', bay + window(17, 40, .78) + window(47, 40, .78) + window(32, 26.4, .92) + balcony(9.6, 54.4, 49.6, 8) + leafy)
    # the tower: the turret on the corner of a building, under its zinc dome
    body = 'M15 60.4 V24 H49 V60.4Z'; dm = 'M13 24.6 C12.4 14 24.4 12.8 28.6 8.4 C30.6 6.4 31.4 4.4 32 1.8 C32.6 4.4 33.4 6.4 35.4 8.4 C39.6 12.8 51.6 14 51 24.6Z'
    put('pieces', 'facade', f'tower-{s}', fdefs(s) + '<ellipse cx="33.6" cy="60.8" rx="17" ry="2.4" fill="#000" opacity=".3"/>' + P(body, ST, ST, 4) + P(dm, ST, ST, 4) + P(body, 'url(#w)', STI, 1.4) + both(carve('M18 60 C20 50 16.6 38 18.8 28', 1.4, 1, 2)) + window(32, 40, .9) + balcony(20.6, 43.4, 50, 7) + P(dm, 'url(#z)', STI, 1.4) + P('M32 6 V22 M28 11.6 C23.6 14.6 20.4 18 20 22.4 M36 11.6 C40.4 14.6 43.6 18 44 22.4', 'none', '#dbe6ea', .9) + at(32, 18.6, P(OMG, 'url(#y)', STI, 2.2), .42) + P('M11.6 23.4 H52.4 L50.6 28.2 H13.4Z', 'url(#s)', STI, 1.2))
    # the headquarters: a grand doorway under a curved roof
    wall = 'M3.6 60.4 V24.6 H60.4 V60.4Z'; roof = 'M3 25.4 C4 14 11 11.6 18 11.6 C24.6 11.6 28.4 8.4 32 2.6 C35.6 8.4 39.4 11.6 46 11.6 C53 11.6 60 14 61 25.4Z'
    door = 'M19.6 60.4 V49 C13.6 43 14.6 25.6 32 25.6 C49.4 25.6 50.4 43 44.4 49 V60.4Z'
    put('pieces', 'facade', f'hq-{s}', fdefs(s) + '<ellipse cx="33.4" cy="61" rx="29.6" ry="2.2" fill="#000" opacity=".3"/>' + P(wall, ST, ST, 4) + P(roof, ST, ST, 4) + P(wall, 'url(#w)', STI, 1.4) + P(roof, 'url(#z)', STI, 1.4) + P('M9 23 C10 17.6 14 15.6 19 15.6 M55 23 C54 17.6 50 15.6 45 15.6', 'none', '#dbe6ea', 1) + window(9.9, 41, .5) + window(54.1, 41, .5) + balcony(5, 14.8, 47, 5) + balcony(49.2, 59, 47, 5) + at(32, 17, P(OMG, 'url(#s)', STI, 1.6, 'transform="scale(1.45 1.3)"') + P(OMG, 'url(#y)', STI, 1.9) + P('M0 11 V-10', 'none', STI, 1.6), .56) + P(door, 'url(#s)', STI, 1.4) + P(door, '#1f6f63' if s == 'fire' else '#8a4a1c', STI, 1.2, 'transform="translate(5.8 11.2) scale(.82 .815)"') + P('M30 57 V37 C25.6 36.4 21.4 39 21.6 43 C21.8 46.6 25.4 47 25.4 57Z M34 57 V37 C38.4 36.4 42.6 39 42.4 43 C42.2 46.6 38.6 47 38.6 57Z', 'url(#y)', STI, 1) + P('M32 60 V30.4', 'none', STI, 1.3) + P('M30 47 C27 46.4 25 44 25.4 40.6 M30 53 C28 52.4 26.6 50.6 26.4 48 M34 47 C37 46.4 39 44 38.6 40.6 M34 53 C36 52.4 37.4 50.6 37.6 48', 'none', STI, 1) + both(carve('M17.6 60 C17.6 52 12.4 47 13.4 39 C14.4 31 20 28 25 27.6', 1.4, .8, 2.2)) + at(32, 27, P('M0 -3.6 C2 -2 5.6 -1.6 6.4 1 C4 3 1.6 2.4 0 5 C-1.6 2.4 -4 3 -6.4 1 C-5.6 -1.6 -2 -2 0 -3.6Z', 'url(#s)', STI, 1)))
    # the mine: a ceramic of gold, chestnut leaves round a medal
    lf = P('M0 0 C-4 -3.4 -4.6 -10 0 -14.6 C4.6 -10 4 -3.4 0 0Z', '#e9b43c', '#3b2506', .9) + P('M0 -1 V-12 M0 -4 L-2.4 -6.6 M0 -4 L2.4 -6.6 M0 -7.4 L-2 -9.8 M0 -7.4 L2 -9.8', 'none', '#7a4e10', .7)
    put('pieces', 'facade', f'mine-{s}', fdefs(s) + SH() + C(32, 32, 28.4, 'url(#s)', STI, 1.4) + C(32, 32, 24.6, 'url(#w)', STI, 1.2) + ''.join(at(32, 32, at(0, -8, lf, .98), 1, a) for a in (0, 51.4, 102.8, 154.3, 205.7, 257.1, 308.6)) + C(32, 32, 8.6, 'url(#y)', '#3b2506', 1.3) + P('M32 27.4 C34 30 34 34 32 36.6 C30 34 30 30 32 27.4Z', '#7a4e10'))
def setts(name, base, line, lo, hi, op, extra=''):
    """Paving stones laid in fans, as on the squares of Paris."""
    fan = ''; rnd = Rnd(len(name) * 17)
    for cx, cy in ((0, 32), (64, 32), (32, 64), (0, 96), (64, 96)):
        g = P(f'M{cx-32} {cy} A32 32 0 0 1 {cx+32} {cy}Z', base, line, 1.1)
        for r0 in (6.4, 12.8, 19.2, 25.6): g += P(f'M{F(cx-r0)} {cy} A{r0} {r0} 0 0 1 {F(cx+r0)} {cy}', 'none', line, .8)
        for r0 in (6.4, 12.8, 19.2, 25.6):
            n = round(r0 * 3.14 / 6.6)
            for i in range(1, n):
                a = math.pi * (i + (r0 / 6.4 % 2) * .3) / n; g += P(f'M{F(cx - r0 * math.cos(a))} {F(cy - r0 * math.sin(a))} L{F(cx - (r0 + 6.4) * math.cos(a))} {F(cy - (r0 + 6.4) * math.sin(a))}', 'none', line, .8)
        fan += g
    return put('boards', 'facade', name, rect(base) + f'<clipPath id="k"><path d="M0 0H64V64H0Z"/></clipPath><g clip-path="url(#k)" opacity="{op}">{fan}</g>' + f'<rect x=".5" y=".5" width="63" height="63" fill="none" stroke="{line}" stroke-width="1" opacity=".5"/>' + extra)
setts('ground-neutral', '#ece6d6', '#b9ae95', 0, 0, .55); setts('ground-fire', '#e5b19a', '#b06d54', 0, 0, .5); setts('ground-ice', '#b4c8da', '#6d8cab', 0, 0, .5)
setts('ground-fire-cut-off', '#ecd6cb', '#c4a294', 0, 0, .5); setts('ground-ice-cut-off', '#d8e1e8', '#a0b2c1', 0, 0, .5)
setts('ground-mine-spot', '#ece6d6', '#b9ae95', 0, 0, .55, ''.join(at(32, 32, at(0, -3, P('M0 0 C-3 -2 -3.4 -6 0 -9 C3.4 -6 3 -2 0 0Z', '#e9b43c', '#3b2506', 1), 1), 1, a) for a in (0, 72, 144, 216, 288)) + C(32, 32, 3.6, '#ffcf62', '#3b2506', 1.1))
setts('ground-void', '#3c4448', '#50595e', 0, 0, .5)

# ================================================================ C: the posters of Alphonse Mucha
A = {'fire': dict(h='#c23f22', hd='#8c2413', hl='#f08a54', bg='#f7e3b6', rim='#a8301b', gown='#d9694a'), 'ice': dict(h='#2b5f9e', hd='#163a6b', hl='#7fb2e2', bg='#e9efdf', rim='#1d4a83', gown='#5b8fc4')}
LN = '#33201a'
def ros(x, y, r, c, n=8):
    """A rosette of the frame: a flower seen from the front."""
    return at(x, y, ''.join(at(0, 0, P(f'M0 0 C{F(-r*.5)} {F(-r*.4)} {F(-r*.45)} {F(-r)} 0 {F(-r)} C{F(r*.45)} {F(-r)} {F(r*.5)} {F(-r*.4)} 0 0Z', c, LN, .7), 1, a * 360 / n) for a in range(n)) + C(0, 0, r * .34, '#f3c04a', LN, .7))
FACE = 'M37.4 15.6 C40.4 17 42 19.6 42.2 22.4 C42.3 23.8 41.8 24.6 42.2 25.8 C43 27.8 44.6 29.4 45.4 31 C45.7 31.8 44.8 32.3 43.6 32.4 C43.9 33.2 44.6 33.7 44.4 34.5 C44.2 35 43.4 35 43.3 35.4 C43.5 36 44 36.5 43.5 37.2 C43 37.8 42.5 38 42.6 38.8 C42.9 40.4 42.6 42 40.8 42.5 C38.6 43 36.4 42 34.8 41.4 C34.6 45 35.4 48.4 38.6 51 L44 60 H16 L24 50 C25.6 45 24.6 38 25 33 C24 24 29 14.6 37.4 15.6Z'
HAIR = 'M39.6 17.6 C37 17.6 35 19.6 34.6 22.4 C34 26 35.4 28.6 33.6 31.8 C32 34.8 29.6 36 29.8 40 C30 45 33.4 47.6 31 52 C28.6 56.4 21 57.4 16 53.6 C11 49.8 9.8 44.6 12.6 41.4 C9 41.6 5.8 38.4 6.6 33.8 C7.2 30 10.6 28.4 12.8 29.4 C11.6 24 13.6 19.4 18 17 C19.6 11.6 25.6 8.4 31.6 9.2 C36.4 9.8 40 13 42 18.4 C41.4 18 40.4 17.6 39.6 17.6Z'
STR = ('M40 15.6 C34 12.6 27 13.6 23.6 19 C20.6 24 22.6 29.6 20 33.6 C17.6 37 13 36.6 11.6 34.4 C10.6 32.4 12.4 30.6 14 31.8', 'M37.6 13.4 C31 10.8 24 12.6 20.6 18 C17.6 23 18.4 27.4 16.6 30', 'M36 17.4 C30.6 17 27 20.6 27 26 C27 31.6 24.6 34 23 38 C21 43 24.6 47 21.6 50.4 C19 53 14.8 51.4 14.6 48 C14.6 45.4 17.6 45 18 47', 'M32 21 C30 25 31.4 29 28.8 33 C26.4 36.8 26.4 41 28 45 C29 48.6 27.4 52 24.6 53.6')
for s in SIDES:
    c = A[s]
    d = '<defs>' + grad('h', ((0, c['bg']), (.75, c['bg']), (1, '#e8c987' if s == 'fire' else '#c9dbe6')), 'radial', 'cx=".5" cy=".45" r=".55"') + grad('r', ((0, '#fbe7a6'), (.5, '#e0ab45'), (1, '#9b6a1f')), 'linear', 'x1="0" y1="0" x2="1" y2="1"') + '<clipPath id="k"><path d="M-1 -20 H65 V44 A25.4 25.4 0 0 1 -1 44Z"/></clipPath><clipPath id="o"><circle cx="32" cy="32" r="25"/></clipPath></defs>'
    def halo(level):
        b = d + SH() + C(32, 32, 28.6, c['rim'], LN, 1.2) + ''.join(C(32 + 26.8 * math.cos(a * math.pi / 18), 32 + 26.8 * math.sin(a * math.pi / 18), 1.05, '#f3d07a') for a in range(36)) + C(32, 32, 25, 'url(#h)', LN, 1.1)
        if level > 1: b += ''.join(P(sector(32, 32, 19.4, 23.4, a * 20 + 3, a * 20 + 17), c['hl'], '', 0, 'opacity=".55"') for a in range(18))
        if level > 2: b += ''.join(P(sector(32, 32, 9, 18.2, a * 20 + 6, a * 20 + 14), '#e0ab45', '', 0, 'opacity=".5"') for a in range(18))
        return b
    lady = '<g clip-path="url(#o)">' + P(FACE, '#f8dfc2', LN, 1.3) + P('M22 51.6 C28 55 37 54.6 40 51.4 C47 53 51 57 53 62 H11 C13 57 17 53.4 22 51.6Z', c['gown'], LN, 1.2) + P('M24 54 C27 57 28 60 28 63 M38 53.6 C36.6 57 37 60 37.6 63', 'none', LN, .8) + '</g>' + P(HAIR, c['h'], LN, 1.5) + ''.join(whipl(q, .8, .8, 1.5, c['hl'] if i % 2 == 0 else c['hd']) for i, q in enumerate(STR)) + P('M37 26.4 C38.2 27.6 40 27.8 41.2 27', 'none', LN, 1.1) + P('M36.4 23.6 C37.8 22.2 39.8 22.2 41 23', 'none', LN, .9) + P('M41.6 34.6 C42.4 34.2 43.4 34.2 44.2 34.6 C43.6 35.6 42.4 35.6 41.6 34.6Z', '#c0392b')
    crown = lambda n: ''.join(ros(x, y, r, '#fff6e4') for x, y, r in ((29.4, 12.6, 5.6), (38.4, 14.4, 4.6), (21.6, 18.4, 5.2))[:n])
    band = lambda n: ''.join(at(32 + (i - (n - 1) / 2) * 11.8, 56.2 - abs(i - (n - 1) / 2) ** 2 * 1.9, C(0, 0, 5.4, 'url(#r)', LN, 1) + C(0, 0, 3.3, c['h'], LN, .7) + C(-1, -1.1, 1, '#fff', '', 0, 'opacity=".85"')) for i in range(n))
    put('pieces', 'affiche', f'unit-{s}-1', halo(1) + lady + band(1))
    put('pieces', 'affiche', f'unit-{s}-2', halo(2) + lady + crown(1) + band(2))
    jewel = lambda x, y, r: C(x, y, r, 'url(#r)', LN, .9) + C(x, y, r * .5, c['rim'], LN, .6)
    tiara = P('M19 21.6 C22 9.4 36 6.4 43 17.4 L41.6 20.6 C35 12.6 25.6 14 22.4 24Z', 'url(#r)', LN, 1.1) + ''.join(jewel(x, y, r) for x, y, r in ((24, 12, 2.9), (30.6, 8.4, 3.5), (38, 10, 2.9))) + P('M24.6 31 V38 M27.8 31.4 V40 M31 31 V37', 'none', '#e0ab45', 1.2) + C(24.6, 38.6, 1.3, '#f3d07a', LN, .5) + C(27.8, 40.8, 1.5, '#f3d07a', LN, .5) + C(31, 37.6, 1.3, '#f3d07a', LN, .5) + ros(27.8, 26, 6.6, 'url(#r)', 10)
    put('pieces', 'affiche', f'unit-{s}-3', halo(3) + lady + tiara + band(3))
    # the tower: Eiffel's, as on the posters of 1900
    leg = 'M30.4 7 H33.6 C34.2 18 35.4 26 38 33 C41 41.6 46 50 53 60.4 H41.6 C40 53.6 36.6 50 32 50 C27.4 50 24 53.6 22.4 60.4 H11 C18 50 23 41.6 26 33 C28.6 26 29.8 18 30.4 7Z'
    put('pieces', 'affiche', f'tower-{s}', d + '<ellipse cx="33.4" cy="60.8" rx="22" ry="2.4" fill="#000" opacity=".3"/>' + P(leg + 'M32 7 V1.6', c['bg'], c['bg'], 5) + P('M32 8 V1.8', 'none', LN, 1.8) + P(leg, c['h'], LN, 1.5) + P('M31 15 L33.4 19 M33.2 15 L30.4 19 M30 23 L34.6 29 M34.2 23 L29 29 M21.4 46.6 L17 58.8 M18.6 51 L23.4 52 M42.6 46.6 L47 58.8 M45.4 51 L40.6 52', 'none', c['hl'], 1.1) + P('M23.4 31.6 H40.6 L41.6 36 H22.4Z M19 42.4 H45 L46.4 47 H17.6Z', 'url(#r)', LN, 1.1) + P('M29.4 12 H34.6 V14.4 H29.4Z', 'url(#r)', LN, .9))
    # the mine: a gold medal, a sun flower in its ring
    put('pieces', 'affiche', f'mine-{s}', d + SH() + C(32, 32, 28.6, c['rim'], LN, 1.2) + C(32, 32, 25, 'url(#r)', LN, 1.1) + ''.join(C(32 + 26.8 * math.cos(a * math.pi / 18), 32 + 26.8 * math.sin(a * math.pi / 18), 1.05, '#f3d07a') for a in range(36)) + ''.join(at(32, 32, P('M0 -6 C-4.6 -9.6 -4.4 -16.4 0 -21.6 C4.4 -16.4 4.6 -9.6 0 -6Z', '#ffdc72', LN, 1) + P('M0 -8 V-17', 'none', '#a66c14', .9), 1, a * 36) for a in range(10)) + C(32, 32, 8.6, c['h'], LN, 1.2) + C(32, 32, 4.4, 'url(#r)', LN, .9))
    # the headquarters: a glass dome between two pavilions, as the Grand Palais
    dome = 'M12.6 31 C13.4 18.6 21.6 10.6 32 9.4 C42.4 10.6 50.6 18.6 51.4 31Z'; hall = 'M4 60.4 V34 H60 V60.4Z'
    put('pieces', 'affiche', f'hq-{s}', d + '<ellipse cx="33.4" cy="61" rx="29.6" ry="2.2" fill="#000" opacity=".3"/>' + P(dome, c['bg'], c['bg'], 5) + P(hall, c['bg'], c['bg'], 5) + P('M32 10 V1.6', 'none', c['bg'], 4) + P('M32 9 V1.8', 'none', LN, 1.4) + P('M32.4 2 C36 .8 38 4 42 2.4 V7 C38 8.6 36 5.4 32.4 6.6Z', c['h'], LN, .9) + P(dome, c['hl'], LN, 1.5) + P('M32 9.6 V31 M25 11.4 C20.6 17 19.6 24 19.6 31 M39 11.4 C43.4 17 44.4 24 44.4 31 M16 20.6 C26 17.6 38 17.6 48 20.6', 'none', LN, 1) + P('M29 12.6 C25.6 17 25 24 25.4 29.6', 'none', '#fff', 1.5, 'opacity=".55"') + P(hall, c['h'], LN, 1.5) + P('M2.6 30.6 H61.4 V36 H2.6Z', 'url(#r)', LN, 1.2) + ''.join(P(f'M{x} 60 V43.6 C{x} 39.4 {x+6} 39.4 {x+6} 43.6 V60Z', c['bg'], LN, 1) for x in (7, 15, 43, 51)) + P('M22.6 60.4 V47 C22.6 34.6 41.4 34.6 41.4 47 V60.4Z', 'url(#r)', LN, 1.3) + P('M26 60.4 V48 C26 39.6 38 39.6 38 48 V60.4Z', c['hd'], LN, 1.1) + P('M32 42 V60 M26.4 49 C29.6 49 32 46.6 32 43 C32 46.6 34.4 49 37.6 49', 'none', '#f3d07a', 1.1))
def poster(name, base, line, op, extra=''):
    """Paper with rings that link from cell to cell, and a small flower at each corner."""
    g = ''.join(C(x, y, 25.6, 'none', line, 1.1) + C(x, y, 21.4, 'none', line, .7) for x, y in ((0, 0), (64, 0), (0, 64), (64, 64))) + ''.join(P(f'M{x} {y} m-6 0 C-2 -1.6 -1.6 -2 0 -6 C1.6 -2 2 -1.6 6 0 C2 1.6 1.6 2 0 6 C-1.6 2 -2 1.6 -6 0Z'.replace('m-6 0', ''), '') for x, y in ())
    star = at(32, 32, P('M0 -7.4 C1 -2.4 2.4 -1 7.4 0 C2.4 1 1 2.4 0 7.4 C-1 2.4 -2.4 1 -7.4 0 C-2.4 -1 -1 -2.4 0 -7.4Z', line))
    put('boards', 'affiche', name, rect(base) + f'<clipPath id="k"><path d="M0 0H64V64H0Z"/></clipPath><g clip-path="url(#k)" opacity="{op}">{g}{"" if extra else star}</g>' + f'<rect x=".6" y=".6" width="62.8" height="62.8" fill="none" stroke="#5a4030" stroke-width="1.2" opacity=".35"/>' + extra)
poster('ground-neutral', '#f1e9d3', '#a8925f', .3); poster('ground-fire', '#e9b79f', '#a5523a', .28); poster('ground-ice', '#b5cbd9', '#46739a', .28)
poster('ground-fire-cut-off', '#efd9cc', '#b8907f', .26); poster('ground-ice-cut-off', '#d9e3e6', '#8aa3b2', .26)
poster('ground-mine-spot', '#f1e9d3', '#a8925f', .3, ros(32, 32, 12, '#f3c04a', 9))
put('boards', 'affiche', 'ground-void', rect('#3a2c26') + '<rect x=".6" y=".6" width="62.8" height="62.8" fill="none" stroke="#4d3c34" stroke-width="1.2"/>')

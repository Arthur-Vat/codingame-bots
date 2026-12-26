"""New drawings for A Code of Ice and Fire: one folder a theme, named as in the app."""
import os, math
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'out')
SVG = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">%s</svg>\n'
def put(kind, theme, name, body):
    d = f'{OUT}/{kind}/{theme}'; os.makedirs(d, exist_ok=True)
    open(f'{d}/{name}.svg', 'w').write(SVG % body)
def poly(pts, fill, extra=''):
    return f'<path d="M{" L".join(f"{x} {y}" for x, y in pts)}Z" fill="{fill}"{" " + extra if extra else ""}/>'
def mir(pts): return [(64 - x, y) for x, y in pts]
def rect(fill): return f'<rect width="64" height="64" fill="{fill}"/>'
SIDES = ('fire', 'ice')

# ---------------------------------------------------------------- the figure of today's sets
LEGS = 'M27 40 L29.8 40 L29.4 50 L26.2 50Z M34.2 40 L37 40 L37.8 50 L34.6 50Z'
SKIRT = 'M25.5 32 L38.5 32 L40.5 41 L23.5 41Z'
BODY = 'M27 20 Q32 18 37 20 L38.5 33 L25.5 33Z'
ARML = 'M27 21 L23.5 31 L25.5 31.8 L28.5 24Z'
CAPE = 'M27 20 C22 28 19.5 40 18.5 50 L45.5 50 C44.5 40 42 28 37 20Z'
HELM = 'M27.4 14 A4.6 4.6 0 0 1 36.6 14 L36.6 15.4 L27.4 15.4Z'
def figure(level, c):
    """(path, colour) pairs of a soldier, thicker weapons than today's."""
    p = []
    if level == 3:
        p += [(CAPE, c['dark']), ('M43 51 V5.6 h2.8 V51Z', c['wood']), ('M45.4 5.6 L59.4 7.6 L55 12 L59.4 16.6 L45.4 16.6Z', c['flag'])]
    p += [(LEGS, c['main']), (SKIRT, c['dark']), (BODY, c['main'])]
    if level == 1:
        p += [(ARML, c['main']), ('M37 21 L42 28 L40 29.8 L36 24Z', c['main']), ('M41 12 h2.8 V51 h-2.8Z', c['wood']), ('M42.4 5 L46.2 13.4 L38.6 13.4Z', c['steel'])]
    if level == 2:
        p += [('M37 21 L41.5 16 L43.2 17.6 L38.6 24Z', c['main']), ('M40.4 7.4 L42.2 4.8 L44 7.4 V17 H40.4Z', c['steel']), ('M37.6 16.4 h9.2 v2.6 h-9.2Z', c['wood'])]
    if level == 3:
        p += [('M37 21 L42.8 15 L44.4 16.6 L38.6 24Z', c['main']), (ARML, c['main'])]
    p += [('M32 9.2 a4.9 4.9 0 1 0 .01 0Z', c['skin'])]
    if level > 1: p += [(HELM, c['steel'])]
    if level == 3: p += [('M30 10 C30 7 32.4 5 37.4 4.6 C36.6 7 35.4 8.8 34.4 10.4Z', c['flag'])]
    if level == 2:
        p += [('M23 21 a9 9 0 1 0 .01 0Z', c['rim']), ('M23 23.2 a6.8 6.8 0 1 0 .01 0Z', c['flag']), ('M23 27.6 a2.4 2.4 0 1 0 .01 0Z', c['rim'])]
    return p
def drawn(parts, rim=None, width=3):
    s = ''
    if rim: s += f'<g fill="{rim}" stroke="{rim}" stroke-width="{width}" stroke-linejoin="round">' + ''.join(f'<path d="{d}"/>' for d, _ in parts) + '</g>'
    return s + ''.join(f'<path d="{d}" fill="{f}"/>' for d, f in parts)
def about(k, body, cx=32, cy=56): return f'<g transform="translate({cx*(1-k):.2f} {cy*(1-k):.2f}) scale({k})">{body}</g>'

# ---------------------------------------------------------------- Scandinavian, A: today's drawings, stronger
SCA = {'fire': dict(main='#a83219', dark='#6f1a0b', flag='#ffb08a', rim='#fff6e8', skin='#f7dfbd', wood='#33261c', steel='#33261c'),
       'ice': dict(main='#1f5b93', dark='#0f3358', flag='#a9d6ff', rim='#fff6e8', skin='#f7dfbd', wood='#22282f', steel='#22282f')}
RIM = '#fffaf0'
for s in SIDES:
    c = SCA[s]
    sh = '<ellipse cx="32" cy="57.4" rx="19" ry="3.2" fill="#000" opacity=".28"/>'
    for l in (1, 2, 3):
        stand = [('M19 50.4 h26 a2.8 2.8 0 0 1 0 5.6 h-26 a2.8 2.8 0 0 1 0 -5.6Z', c['dark'])]
        put('pieces', 'scandinavian-a', f'unit-{s}-{l}', sh + about(1.06, drawn(stand + figure(l, c), RIM, 2.6), 32, 57.5))
    put('pieces', 'scandinavian-a', f'hq-{s}', sh.replace('19', '25') + drawn([('M12 29 H52 V57 H12Z', c['main']), ('M44 9 h6 v14 h-6Z', c['dark']), ('M6 31 L32 7 L58 31Z', c['dark'])], RIM, 2.6)
        + '<path d="M27.5 42 h9 V57 h-9Z M17 36 h7.6 v7.6 h-7.6Z M39.4 36 h7.6 v7.6 h-7.6Z M26 23 h12 v3 h-12Z" fill="#fff6e8"/>')
    put('pieces', 'scandinavian-a', f'tower-{s}', sh.replace('19', '15') + drawn([('M22 22 H42 V57 H22Z', c['main']), ('M17 23 L32 4 L47 23Z', c['dark'])], RIM, 2.6)
        + '<path d="M28 28 h8 v9 h-8Z M22 43 h20 v3.4 h-20Z" fill="#fff6e8"/>')
    put('pieces', 'scandinavian-a', f'mine-{s}', sh.replace('19', '25') + drawn([('M44 10 h3 V36 h-3Z', c['wood']), ('M46 10 L60 15.5 L46 21Z', c['main']), ('M7 57 C7 40 18 28 32 28 C46 28 57 40 57 57Z', '#6d665e')], RIM, 2.6)
        + '<path d="M22 57 V46 C22 39.6 26.4 36 32 36 C37.6 36 42 39.6 42 46 V57Z" fill="#231d18"/><circle cx="32" cy="50.4" r="4.6" fill="#ffc53d"/>')

# ---------------------------------------------------------------- Scandinavian, B: painted wooden pegs
for s in SIDES:
    c = SCA[s]; m, d, f = c['main'], c['dark'], c['flag']
    sh = '<ellipse cx="32" cy="57.4" rx="17" ry="3.2" fill="#000" opacity=".28"/>'
    peg = 'M20 56 V37 C20 27 25 24.5 32 24.5 C39 24.5 44 27 44 37 V56 Q32 59.5 20 56Z'
    head = 'M32 6.5 a10 10 0 1 0 .01 0Z'
    cap = 'M22.2 16.5 C22.2 8 27 5 32 5 C37 5 41.8 8 41.8 16.5 Q32 13 22.2 16.5Z'
    band = lambda y: f'<path d="M20 {y} Q32 {y+3.4} 44 {y} V{y+4} Q32 {y+7.4} 20 {y+4}Z" fill="#fff6e8"/>'
    base = [(peg, m), (head, c['skin'])]
    face = '<circle cx="28.6" cy="18.4" r="1.3" fill="#33261c"/><circle cx="35.4" cy="18.4" r="1.3" fill="#33261c"/>'
    put('pieces', 'scandinavian-b', f'unit-{s}-1', sh + drawn(base + [(cap, d)], RIM, 2.6) + face + band(43))
    put('pieces', 'scandinavian-b', f'unit-{s}-2', sh + drawn([('M46 14 h3.4 V57 h-3.4Z', c['wood']), ('M47.7 4 L52.4 16 H43Z', c['steel'])] + base + [(cap, d)], RIM, 2.6) + face + band(38) + band(46))
    put('pieces', 'scandinavian-b', f'unit-{s}-3', sh + drawn([('M15 57 C15 40 19 27 32 25 C45 27 49 40 49 57 Q32 60 15 57Z', d)] + base + [('M21 13 L21 1.5 L26.6 6.5 L32 .6 L37.4 6.5 L43 1.5 L43 13 Q32 9.6 21 13Z', '#ffc53d')], RIM, 2.6) + face + band(33) + band(40.5) + band(48))
    for n in ('hq', 'tower', 'mine'):
        src = open(f'{OUT}/pieces/scandinavian-a/{n}-{s}.svg').read()
        put('pieces', 'scandinavian-b', f'{n}-{s}', src[src.index('height="64">') + 12:].strip()[:-6])

# ---------------------------------------------------------------- Slate: the studio's own look
SL = {'fire': ('#ff7a59', '#4a130a', '#ffd9cc'), 'ice': ('#62b4ff', '#08294a', '#dbeeff')}
for s in SIDES:
    a, k, lt = SL[s]
    ring = f'<circle cx="32" cy="33.6" r="24" fill="#000" opacity=".35"/><circle cx="32" cy="32" r="24" fill="{a}"/><circle cx="32" cy="32" r="22.6" fill="none" stroke="{lt}" stroke-width="1.6" opacity=".65"/>'
    for l in (1, 2, 3):
        top = 32 - (l - 1) * 5.2
        put('pieces', 'slate', f'unit-{s}-{l}', ring + ''.join(f'<path d="M19.5 {top+i*10.4+4.6} L32 {top+i*10.4-5} L44.5 {top+i*10.4+4.6}" fill="none" stroke="{k}" stroke-width="5.2" stroke-linejoin="round" stroke-linecap="round"/>' for i in range(l)))
    put('pieces', 'slate', f'hq-{s}', f'<path d="M32 4.6 L57 19 V48 L32 62.4 L7 48 V19Z" fill="#000" opacity=".35"/><path d="M32 3 L57 17.4 V46.4 L32 60.8 L7 46.4 V17.4Z" fill="{a}"/><path d="M32 6 L54.4 18.9 V44.9 L32 57.8 L9.6 44.9 V18.9Z" fill="none" stroke="{lt}" stroke-width="1.6" opacity=".65"/><path d="M32 16 L36.2 27 L48 27.6 L38.8 35 L42 46.4 L32 39.8 L22 46.4 L25.2 35 L16 27.6 L27.8 27Z" fill="{k}"/>')
    put('pieces', 'slate', f'tower-{s}', f'<path d="M12 57.6 V15.6 h9 v7 h6.5 v-7 h9 v7 h6.5 v-7 h9 V57.6Z" fill="#000" opacity=".35"/><path d="M12 56 V14 a2 2 0 0 1 2-2 h5 a2 2 0 0 1 2 2 v7 h6.5 v-7 a2 2 0 0 1 2-2 h5 a2 2 0 0 1 2 2 v7 h6.5 v-7 a2 2 0 0 1 2-2 h5 a2 2 0 0 1 2 2 V54 a3 3 0 0 1-3 3 H15 a3 3 0 0 1-3-3Z" fill="{a}"/><path d="M26 57 V44 a6 6 0 0 1 12 0 V57Z M18 29 h28 v3.6 H18Z" fill="{k}"/>')
    put('pieces', 'slate', f'mine-{s}', f'<path d="M32 7.6 L58 33.6 L32 59.6 L6 33.6Z" fill="#000" opacity=".35"/><path d="M32 6 L58 32 L32 58 L6 32Z" fill="{a}" stroke="{a}" stroke-width="3" stroke-linejoin="round"/><circle cx="32" cy="32" r="13.4" fill="{k}"/><circle cx="32" cy="32" r="9.6" fill="#ffc94d"/><path d="M32 26 v12" stroke="{k}" stroke-width="3.4" stroke-linecap="round"/>')
def slate(name, fill, edge, extra=''):
    put('boards', 'slate', name, rect('#1b1f26') + f'<rect x="1.2" y="1.2" width="61.6" height="61.6" rx="7" fill="{fill}"/><rect x="1.9" y="1.9" width="60.2" height="60.2" rx="6.4" fill="none" stroke="{edge}" stroke-width="1.4"/>' + extra)
slate('ground-neutral', '#39414e', '#465060'); slate('ground-fire', '#8d3527', '#a54a3a'); slate('ground-ice', '#235a92', '#3570ab')
slate('ground-fire-cut-off', '#5a413d', '#6b504b'); slate('ground-ice-cut-off', '#3d4f63', '#4d6177')
slate('ground-mine-spot', '#39414e', '#465060', '<path d="M32 20 L44 32 L32 44 L20 32Z" fill="none" stroke="#ffc94d" stroke-width="3" stroke-linejoin="round"/>')
put('boards', 'slate', 'ground-void', rect('#1b1f26'))

# ---------------------------------------------------------------- Chess club: turned, lacquered pieces on wood
def turned(prof):
    """A silhouette from the right half's cubic segments, offsets from the axis x = 32."""
    r, l = '', ''
    x0, y0 = prof[0]; r = f'M{32+x0} {y0}'
    segs = []; cur = prof[0]
    for seg in prof[1:]:
        segs.append((cur, seg)); cur = seg[-2:] if len(seg) > 2 else seg
        r += f' L{32+seg[0]} {seg[1]}' if len(seg) == 2 else f' C{32+seg[0]} {seg[1]} {32+seg[2]} {seg[3]} {32+seg[4]} {seg[5]}'
    ex, ey = cur; l = f' L{32-ex} {ey}'
    for start, seg in reversed(segs):
        l += f' L{32-start[0]} {start[1]}' if len(seg) == 2 else f' C{32-seg[2]} {seg[3]} {32-seg[0]} {seg[1]} {32-start[0]} {start[1]}'
    return r + l + 'Z'
FOOT = [(9, 44, 14, 46, 15, 50), (17, 50.5, 18, 52, 18, 54), (18, 58)]
PAWN = [(0, 12), (6, 12, 9, 16, 9, 20.5), (9, 24, 7, 26.5, 5, 28), (10, 28.6), (10, 32), (5, 32.6), (5, 38, 6, 41, 9, 44)] + FOOT
QUEEN = [(0, 8), (3, 8), (4, 18), (10.5, 6), (10.5, 19), (16, 11), (11, 26), (11, 29.5), (6, 30.4), (6, 38, 7, 41, 9, 44)] + FOOT
ROOK = [(0, 14), (4.5, 14), (4.5, 9), (9.5, 9), (9.5, 14), (13, 14), (13, 9), (16, 9), (16, 20), (11, 24), (11, 41), (14, 45), (17, 48), (18, 50), (18, 58)]
KING = [(2.4, 2), (2.4, 6.2), (6.8, 6.2), (6.8, 10.8), (2.4, 10.8), (2.4, 15), (9, 13, 17, 16, 17, 22), (17, 27, 13, 30, 11, 33), (13, 33.6), (13, 37), (9, 37.6), (9.6, 41, 11, 43, 14, 45), (20, 47, 21, 49, 21, 52), (23, 52.4), (23, 59)]
DRUM = [(14, 36), (17, 36.4), (17, 40), (14.5, 41), (14.5, 48), (19, 50), (21, 51.5), (21, 58)]
KNIGHT = 'M46 50 C49 36 50 20 36 10 L35 3.6 L30 9 C22 12 18 18 11 29 C9.6 31.6 11 35 14 36.4 C16 37.2 18.4 35.6 20 34 C24 34.6 27 32.6 30 30 C30 37 21 41 19 50Z'
CH = {'fire': ('#c3281a', '#7a120a', '#ff8d72', '#2a0a06'), 'ice': ('#1f5fae', '#0f3566', '#86bdf5', '#07182c')}
for s in SIDES:
    m, d, hi, ink = CH[s]
    grad = f'<defs><linearGradient id="g" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="{d}"/><stop offset=".36" stop-color="{m}"/><stop offset=".46" stop-color="{hi}"/><stop offset=".56" stop-color="{m}"/><stop offset="1" stop-color="{d}"/></linearGradient></defs>'
    sh = lambda w: f'<ellipse cx="34" cy="58.6" rx="{w}" ry="3.6" fill="#000" opacity=".35"/>'
    st = f'fill="url(#g)" stroke="{ink}" stroke-width="1.7" stroke-linejoin="round"'
    line = lambda w, y: f'<path d="M{32-w} {y} H{32+w}" stroke="{ink}" stroke-width="1.3" opacity=".75"/>'
    put('pieces', 'chess', f'unit-{s}-1', grad + sh(18) + f'<path d="{turned(PAWN)}" {st}/>' + line(10, 30.3) + line(17, 52.4))
    foot = turned([(10, 47), (14, 47.6), (18, 50), (18, 58)])
    put('pieces', 'chess', f'unit-{s}-2', grad + sh(18) + f'<path d="{KNIGHT}" {st}/><path d="{foot}" {st}/><path d="M37 13 C46 22 46 36 43 46" fill="none" stroke="{hi}" stroke-width="2" stroke-linecap="round"/><circle cx="27" cy="19" r="2" fill="{ink}"/><circle cx="14.6" cy="31.6" r="1.2" fill="{ink}"/>' + line(17, 52.4))
    put('pieces', 'chess', f'unit-{s}-3', grad + sh(18) + f'<path d="{turned(QUEEN)}" {st}/>' + ''.join(f'<circle cx="{x}" cy="{y}" r="2.7" fill="#ffcf57" stroke="{ink}" stroke-width="1.2"/>' for x, y in ((16, 10), (21.5, 5.4), (32, 5), (42.5, 5.4), (48, 10))) + line(11, 27.8) + line(17, 52.4))
    put('pieces', 'chess', f'tower-{s}', grad + sh(18) + f'<path d="{turned(ROOK)}" {st}/>' + line(14, 21.4) + line(12, 42.4) + line(17, 51.6))
    put('pieces', 'chess', f'hq-{s}', grad + sh(23) + f'<path d="{turned(KING)}" {st}/>' + line(12, 35.2) + line(22, 53.4) + f'<path d="M32 17 C27 21 26 26 27 31" stroke="{hi}" stroke-width="1.8" fill="none" stroke-linecap="round"/>')
    coins = ''.join(f'<path d="M20 {y} v4 a12 4.4 0 0 0 24 0 v-4Z" fill="#c98a1a" stroke="{ink}" stroke-width="1.2"/><ellipse cx="32" cy="{y}" rx="12" ry="4.4" fill="#ffcf57" stroke="{ink}" stroke-width="1.2"/>' for y in (32, 26.6, 21.2))
    put('pieces', 'chess', f'mine-{s}', grad + sh(21) + f'<path d="{turned(DRUM)}" {st}/>' + coins + line(20, 52.6))
def wood(name, base, dark, light, extra=''):
    g = ''
    for i, y in enumerate((5, 12.5, 19, 27.5, 34, 42, 50, 58)):
        a = (2.2, -1.6, 1.2, 2.6, -2.2, 1.4, -1.2, 2)[i]
        g += f'<path d="M0 {y} C18 {y+a} 26 {y-a} 40 {y+a*.6:.2f} S56 {y-a*.4:.2f} 64 {y}" stroke="{dark if i % 3 else light}" stroke-width="{(1.1,.6,.8,1.4,.6,.9,.6,1.2)[i]}" fill="none" opacity=".42"/>'
    put('boards', 'chess', name, rect(base) + g + f'<path d="M0 .5 H64 M.5 0 V64" stroke="{light}" stroke-width="1" opacity=".5"/><path d="M0 63.4 H64 M63.4 0 V64" stroke="{dark}" stroke-width="1.2" opacity=".55"/>' + extra)
wood('ground-neutral', '#e3c799', '#a97f49', '#f6e4c1'); wood('ground-fire', '#d08d6c', '#8e4a2e', '#ecb99c'); wood('ground-ice', '#8fb0c8', '#4f7590', '#bcd5e6')
wood('ground-fire-cut-off', '#d9b7a2', '#a37f6a', '#ecd6c8'); wood('ground-ice-cut-off', '#b9c6cc', '#83959f', '#dbe4e8')
wood('ground-mine-spot', '#e3c799', '#a97f49', '#f6e4c1', '<path d="M32 21 L43 32 L32 43 L21 32Z" fill="#c98a1a" stroke="#7a4f08" stroke-width="1.4"/><path d="M32 21 L43 32 L32 32 L21 32Z" fill="#ffcf57"/>')
put('boards', 'chess', 'ground-void', rect('#3a2415') + '<path d="M0 9 C20 12 40 6 64 9 M0 24 C22 20 44 28 64 24 M0 40 C20 44 40 37 64 40 M0 55 C24 52 44 58 64 55" stroke="#24150b" stroke-width="1.4" fill="none"/>')

# ---------------------------------------------------------------- Staff map: painted blocks with the signs of military maps
ST = {'fire': ('#c22f22', '#7f1a11', '#ea6a55'), 'ice': ('#1f5ea8', '#113a6b', '#5c98dc')}
IV = '#fff8e6'
for s in SIDES:
    m, d, hi = ST[s]
    block = f'<path d="M9 14 h48 v45 h-48Z" fill="#000" opacity=".25"/><path d="M6 10 H54 L58 14 V56 H10 L6 52Z" fill="{d}"/><rect x="6" y="10" width="48" height="42" fill="{m}"/><path d="M6 52 V10 H54" fill="none" stroke="{hi}" stroke-width="1.8"/>'
    box = f'<rect x="12.4" y="24.4" width="35.2" height="22" fill="none" stroke="{IV}" stroke-width="3"/>'
    sign = {1: '<path d="M12.4 24.4 L47.6 46.4 M47.6 24.4 L12.4 46.4" stroke="%s" stroke-width="3"/>' % IV, 2: '<path d="M12.4 46.4 L47.6 24.4" stroke="%s" stroke-width="3"/>' % IV, 3: '<rect x="18.4" y="29.8" width="23.2" height="11.2" rx="5.6" fill="none" stroke="%s" stroke-width="3"/>' % IV}
    for l in (1, 2, 3):
        x0 = 30 - (l - 1) * 3.6
        rank = ''.join(f'<path d="M{x0+i*7.2:.1f} 13.4 V20.6" stroke="{IV}" stroke-width="3.4"/>' for i in range(l))
        put('pieces', 'staff', f'unit-{s}-{l}', block + box + sign[l] + rank)
    put('pieces', 'staff', f'hq-{s}', f'<ellipse cx="22" cy="58.4" rx="15" ry="3.4" fill="#000" opacity=".28"/><rect x="11" y="3" width="4.6" height="54" fill="#2c2620"/><path d="M8 54 h11 v5 H8Z" fill="#2c2620"/><path d="M15.6 5 H60 V37 H15.6Z" fill="{m}" stroke="{d}" stroke-width="2"/><path d="M37.8 9.4 L41.2 17.6 L50 18.2 L43.2 23.8 L45.4 32.4 L37.8 27.6 L30.2 32.4 L32.4 23.8 L25.6 18.2 L34.4 17.6Z" fill="{IV}"/>')
    pts = []
    for i in range(10):
        r = 25 if i % 2 == 0 else 15.4
        pts.append((round(32 + r * math.sin(i * math.pi / 5), 1), round(33 - r * math.cos(i * math.pi / 5), 1)))
    put('pieces', 'staff', f'tower-{s}', poly([(x + 2, y + 3) for x, y in pts], '#000', 'opacity=".25"') + poly(pts, m, f'stroke="{d}" stroke-width="2.4" stroke-linejoin="round"') + f'<circle cx="32" cy="33" r="8.4" fill="{IV}"/><circle cx="32" cy="33" r="3.6" fill="{d}"/>')
    put('pieces', 'staff', f'mine-{s}', f'<circle cx="33.6" cy="35" r="24" fill="#000" opacity=".25"/><circle cx="32" cy="32" r="24" fill="{m}" stroke="{d}" stroke-width="2.4"/><circle cx="32" cy="32" r="18" fill="{IV}"/><g stroke="#2c2620" stroke-width="3.2" stroke-linecap="round" fill="none"><path d="M24 42 L39 23"/><path d="M40 42 L25 23"/></g><path d="M29 19.4 C35 17.6 42 20 45.6 26.4 C41 24 36.6 23.4 33 25Z M35 19.4 C29 17.6 22 20 18.4 26.4 C23 24 27.4 23.4 31 25Z" fill="#a8730c"/>')
def paper(name, base, line, op=.36, extra=''):
    put('boards', 'staff', name, rect(base) + f'<g fill="none" stroke="{line}" stroke-width="1" opacity="{op}"><path d="M0 20 C16 6 26 26 38 20 S56 12 64 20"/><path d="M0 46 C12 34 24 56 38 46 S56 38 64 46" stroke-width="1.6"/></g><path d="M0 .4 H64 M.4 0 V64" stroke="#5b5442" stroke-width=".9" opacity=".55"/>' + extra)
hatch = lambda c, o: f'<path d="M-4 20 L20 -4 M-4 44 L44 -4 M-4 68 L68 -4 M20 68 L68 20 M44 68 L68 44" stroke="{c}" stroke-width="3" opacity="{o}"/>'
paper('ground-neutral', '#efe7cf', '#a98d56'); paper('ground-fire', '#eba596', '#a8452f', .32); paper('ground-ice', '#a3c2e2', '#3c6796', .32)
paper('ground-fire-cut-off', '#efd2c4', '#a8452f', .3); paper('ground-ice-cut-off', '#d0dce4', '#3c6796', .3)
paper('ground-mine-spot', '#efe7cf', '#a98d56', .36, '<circle cx="32" cy="32" r="12.6" fill="#efe7cf" stroke="#6b5a33" stroke-width="2"/><path d="M26.4 38.4 L36 26 M37.6 38.4 L28 26" stroke="#6b5a33" stroke-width="2.4" stroke-linecap="round"/>')
put('boards', 'staff', 'ground-void', rect('#6f8c94') + '<g fill="none" stroke="#54727b" stroke-width="1.6"><path d="M0 10 q8 -5 16 0 t16 0 t16 0 t16 0"/><path d="M0 26 q8 -5 16 0 t16 0 t16 0 t16 0"/><path d="M0 42 q8 -5 16 0 t16 0 t16 0 t16 0"/><path d="M0 58 q8 -5 16 0 t16 0 t16 0 t16 0"/></g>')

# ---------------------------------------------------------------- Origami
OR = {'fire': ('#ff8a62', '#ee5733', '#cf3a1c', '#97230d'), 'ice': ('#7fbcff', '#3f8be0', '#2465b4', '#133f78')}
for s in SIDES:
    a, b, c, d = OR[s]
    def folded(shape, w=18, cy=57):
        sil = ''.join(f'<path d="M{" L".join(f"{x} {y}" for x, y in p)}Z"/>' for p, _ in shape)
        return f'<ellipse cx="34" cy="{cy}" rx="{w}" ry="3.4" fill="#000" opacity=".26"/><g fill="#fffdf6" stroke="#fffdf6" stroke-width="2.6" stroke-linejoin="round">{sil}</g>' + ''.join(poly(p, f, f'stroke="{f}" stroke-width=".4"') for p, f in shape)
    put('pieces', 'origami', f'unit-{s}-1', folded([([(12, 32), (34, 28), (26, 52)], b), ([(34, 28), (50, 38), (26, 52)], c), ([(12, 32), (3, 24), (18, 31)], d), ([(34, 28), (40, 13), (47, 22)], a), ([(34, 28), (47, 22), (50, 38)], b), ([(47, 19), (60, 23), (46, 26)], '#ffc53d'), ([(18, 32), (36, 31), (27, 44)], a), ([(28, 51), (33, 48), (31, 57)], d)], 15))
    put('pieces', 'origami', f'unit-{s}-2', folded([([(32, 34), (46, 57), (18, 57)], c), ([(32, 34), (32, 57), (18, 57)], b), ([(46, 57), (60, 46), (41, 48)], a), ([(60, 46), (52, 57), (46, 57)], d), ([(12, 5), (30, 18), (13, 26)], c), ([(52, 5), (34, 18), (51, 26)], d), ([(13, 24), (32, 15), (32, 45)], a), ([(51, 24), (32, 15), (32, 45)], b), ([(13, 24), (24, 32), (32, 45)], '#fffdf6'), ([(51, 24), (40, 32), (32, 45)], '#e8e2d6'), ([(29.4, 40.6), (34.6, 40.6), (32, 45.4)], '#2a2422')], 18))
    put('pieces', 'origami', f'unit-{s}-3', folded([([(42, 40), (62, 14), (47, 47)], d), ([(22, 40), (4, 16), (17, 47)], c), ([(4, 16), (1, 27), (9.4, 24)], '#ffc53d'), ([(20, 40), (17, 3), (33, 30)], b), ([(44, 40), (49, 3), (31, 30)], a), ([(17, 3), (33, 30), (27, 12)], a), ([(49, 3), (31, 30), (38, 13)], b), ([(17, 44), (32, 29), (32, 56)], b), ([(47, 44), (32, 29), (32, 56)], c), ([(24, 40), (32, 29), (40, 40), (32, 46)], a)], 18, 58))
    put('pieces', 'origami', f'tower-{s}', folded([([(20, 22), (32, 27), (32, 58), (20, 54)], b), ([(44, 22), (32, 27), (32, 58), (44, 54)], c), ([(32, 2), (14, 21), (32, 28)], a), ([(32, 2), (50, 21), (32, 28)], d), ([(29, 58), (29, 45), (32, 40), (32, 58)], '#fffdf6'), ([(35, 57), (35, 45), (32, 40), (32, 58)], '#e8e2d6')], 16, 58))
    put('pieces', 'origami', f'hq-{s}', folded([([(12, 36), (32, 41), (32, 60), (12, 55)], b), ([(52, 36), (32, 41), (32, 60), (52, 55)], c), ([(32, 20), (4, 36), (32, 43)], a), ([(32, 20), (60, 36), (32, 43)], d), ([(20, 18), (32, 21), (32, 31), (20, 27)], b), ([(44, 18), (32, 21), (32, 31), (44, 27)], c), ([(32, 2), (13, 18), (32, 23)], a), ([(32, 2), (51, 18), (32, 23)], d), ([(26, 58), (26, 49), (32, 44), (32, 60)], '#fffdf6'), ([(38, 58), (38, 49), (32, 44), (32, 60)], '#e8e2d6')], 24, 59))
    put('pieces', 'origami', f'mine-{s}', folded([([(6, 44), (32, 38), (32, 60)], b), ([(58, 44), (32, 38), (32, 60)], c), ([(12, 22), (22, 9), (32, 22)], '#ffe08a'), ([(22, 9), (42, 9), (32, 22)], '#fff0bd'), ([(42, 9), (52, 22), (32, 22)], '#f2b632'), ([(12, 22), (32, 22), (32, 50)], '#ffc53d'), ([(52, 22), (32, 22), (32, 50)], '#d9921a'), ([(6, 44), (20, 46), (32, 60)], a), ([(58, 44), (44, 46), (32, 60)], d)], 22, 59))
def fold(name, l, dk, extra=''):
    put('boards', 'origami', name, rect(l) + f'<path d="M64 0 V64 H0Z" fill="{dk}"/><path d="M0 64 L64 0" stroke="#fff" stroke-width=".9" opacity=".55"/><path d="M0 .5 H64 M.5 0 V64" stroke="#fff" stroke-width="1" opacity=".6"/><path d="M0 63.5 H64 M63.5 0 V64" stroke="#000" stroke-width="1" opacity=".14"/>' + extra)
fold('ground-neutral', '#f3eee4', '#ebe4d7'); fold('ground-fire', '#f8bfa6', '#f2ad90'); fold('ground-ice', '#b9d6f0', '#a6c8e8')
fold('ground-fire-cut-off', '#f3ddd2', '#ecd2c5'); fold('ground-ice-cut-off', '#dbe5ec', '#ced9e2')
fold('ground-mine-spot', '#f3eee4', '#ebe4d7', poly([(32, 20), (44, 32), (32, 32)], '#f2b632') + poly([(32, 20), (20, 32), (32, 32)], '#ffe08a') + poly([(44, 32), (32, 44), (32, 32)], '#d9921a') + poly([(20, 32), (32, 44), (32, 32)], '#ffc53d'))
put('boards', 'origami', 'ground-void', rect('#454b57') + '<path d="M64 0 V64 H0Z" fill="#3c424d"/>')

# ---------------------------------------------------------------- Greek vase: painted roundels
GR = {'fire': ('#1b120e', '#e58a4e', '#f7c79c'), 'ice': ('#12304f', '#f3ead6', '#9cc4e4')}
def crest(col, big):
    return f'<path d="M13 {19 if big else 21} C16 {3 if big else 8} 48 {3 if big else 8} 51 {19 if big else 21} L45 {23 if big else 24} C42 15 22 15 19 {23 if big else 24}Z" fill="{col}"/>'
for s in SIDES:
    k, f, g2 = GR[s]
    disc = f'<circle cx="32.6" cy="34" r="29" fill="#000" opacity=".28"/><circle cx="32" cy="32" r="29" fill="{k}"/><circle cx="32" cy="32" r="26.2" fill="none" stroke="{f}" stroke-width="1.7"/>'
    helm = f'<path d="M32 16 C22 16 18.4 23 18.4 30 L19.6 43 C20.4 48.6 26 50.6 29.8 53 L30.4 38 L32 41 L33.6 38 L34.2 53 C38 50.6 43.6 48.6 44.4 43 L45.6 30 C45.6 23 42 16 32 16Z" fill="{f}"/><path d="M21.8 32.4 C24 29 28.4 29.4 30 33.4 C27 36 23.6 35.4 21.8 32.4Z M42.2 32.4 C40 29 35.6 29.4 34 33.4 C37 36 40.4 35.4 42.2 32.4Z" fill="{k}"/><path d="M20.4 26.6 C25 22.4 39 22.4 43.6 26.6" fill="none" stroke="{k}" stroke-width="1.6"/>'
    leaves = ''.join(f'<ellipse cx="{x}" cy="{y}" rx="4.4" ry="2" transform="rotate({r} {x} {y})" fill="{g2}"/>' for x, y, r in ((12.4, 36, 70), (14, 43, 55), (18.4, 49, 40), (51.6, 36, -70), (50, 43, -55), (45.6, 49, -40)))
    put('pieces', 'greek', f'unit-{s}-1', disc + f'<g transform="translate(0 -2.4)">{helm}</g>')
    put('pieces', 'greek', f'unit-{s}-2', disc + f'<g transform="translate(0 1)">{crest(g2, False)}{helm}<path d="M23.4 17.4 L22 11.6 M32 16 V8.6 M40.6 17.4 L42 11.6" stroke="{k}" stroke-width="1.5"/></g>')
    put('pieces', 'greek', f'unit-{s}-3', disc + f'<g transform="translate(0 1.4)">{crest(g2, True)}{helm}<path d="M20 20.4 L18 11 M25 17.6 L24 7.6 M32 16.6 V6.4 M39 17.6 L40 7.6 M44 20.4 L46 11" stroke="{k}" stroke-width="1.5"/>{leaves}</g>')
    put('pieces', 'greek', f'tower-{s}', disc + f'<path d="M17 14 h30 v4.4 h-30Z M20.6 45.6 h22.8 v3.4 h-22.8Z M17.6 49.8 h28.8 v4 h-28.8Z" fill="{f}"/><path d="M23.6 19 h16.8 L42 45 H22Z" fill="{f}"/><path d="M27.4 20 L26.8 45 M32 20 V45 M36.6 20 L37.2 45" stroke="{k}" stroke-width="1.7"/><circle cx="19.4" cy="21.4" r="4.4" fill="{f}"/><circle cx="44.6" cy="21.4" r="4.4" fill="{f}"/><circle cx="19.4" cy="21.4" r="1.7" fill="{k}"/><circle cx="44.6" cy="21.4" r="1.7" fill="{k}"/>')
    put('pieces', 'greek', f'hq-{s}', f'<path d="M4 60 V25 L33 5 L62 25 V60Z" fill="#000" opacity=".25"/><path d="M2 59 V23.6 L32 2.4 L62 23.6 V59Z" fill="{k}"/><path d="M8.4 24 L32 7.4 L55.6 24Z M7 26 h50 v4 H7Z M7 49.4 h50 v2.8 H7Z M5 53.4 h54 v3 H5Z" fill="{f}"/><path d="M10 31.4 h6.4 v16.6 H10Z M22.6 31.4 H29 v16.6 h-6.4Z M35 31.4 h6.4 v16.6 H35Z M47.6 31.4 H54 v16.6 h-6.4Z" fill="{f}"/><circle cx="32" cy="18" r="4" fill="{k}"/>')
    put('pieces', 'greek', f'mine-{s}', disc + '<path d="M26 11 h12 v3.4 h-2.6 v6 C42 23 46 28 45 34.4 C44 41 38 45 36 49.6 h3.4 v4 H24.6 v-4 H28 C26 45 20 41 19 34.4 C18 28 22 23 28.6 20.4 v-6 H26Z" fill="#ffc53d"/><path d="M27.6 15.6 C19 14.6 16.4 22 20.4 27.4 M36.4 15.6 C45 14.6 47.6 22 43.6 27.4" fill="none" stroke="#ffc53d" stroke-width="2.8"/>' + f'<path d="M20 31 h24 M21 37 h22" stroke="{k}" stroke-width="1.8"/><path d="M22 34 h2.4 v-1.6 M27 34 h2.4 v-1.6 M32 34 h2.4 v-1.6 M37 34 h2.4 v-1.6" stroke="{k}" stroke-width="1.1" fill="none"/>')
def clay(name, base, line, extra=''):
    put('boards', 'greek', name, rect(base) + f'<path d="M0 .7 H64 M.7 0 V64 M0 63.3 H64 M63.3 0 V64" stroke="{line}" stroke-width="1.4" opacity=".55"/><path d="M5 11 V5 H11 V9 H8 M59 11 V5 H53 V9 H56 M5 53 V59 H11 V55 H8 M59 53 V59 H53 V55 H56" fill="none" stroke="{line}" stroke-width="1.3" opacity=".6"/>' + extra)
clay('ground-neutral', '#efdfbd', '#8c6a3c'); clay('ground-fire', '#d67c49', '#5e2912'); clay('ground-ice', '#7fa8c6', '#1f4666')
clay('ground-fire-cut-off', '#e3b598', '#8a5236'); clay('ground-ice-cut-off', '#bccdd6', '#54748a')
clay('ground-mine-spot', '#efdfbd', '#8c6a3c', '<circle cx="32" cy="32" r="11.4" fill="#e3a524" stroke="#5e3f10" stroke-width="2"/><path d="M32 25 V39 M26.6 29 C29 33 35 33 37.4 29" stroke="#5e3f10" stroke-width="2" fill="none" stroke-linecap="round"/>')
put('boards', 'greek', 'ground-void', rect('#2a1d17') + '<path d="M8 40 V20 H40 V44 H20 V32 H30" fill="none" stroke="#44302600" stroke-width="3"/><path d="M12 48 V16 H50 V44 H24 V28 H38 V34" fill="none" stroke="#3b2a21" stroke-width="3.4"/>')

# ---------------------------------------------------------------- Stained glass
SG = {'fire': dict(main='#e8431f', dark='#a91513', flag='#ffb321', rim='#ffe28a', skin='#ffe9c4', wood='#ffd35c', steel='#ffd35c'),
      'ice': dict(main='#2f7de0', dark='#123f97', flag='#9be0ff', rim='#eafaff', skin='#fff3dc', wood='#cfe6f5', steel='#cfe6f5')}
LEAD = '#12100f'
HALO = {'fire': ('#ffd35c', '#f7a81f'), 'ice': ('#f2fbff', '#a9ddf7')}
for s in SIDES:
    c = SG[s]; h1, h2 = HALO[s]
    lead = lambda parts, w=1.8: ''.join(f'<path d="{d}" fill="{f}" stroke="{LEAD}" stroke-width="{w}" stroke-linejoin="round"/>' for d, f in parts)
    halo = f'<circle cx="32" cy="32" r="28" fill="{h1}" stroke="{LEAD}" stroke-width="3"/><path d="M32 32 L32 4 A28 28 0 0 1 56.2 18Z M32 32 L56.2 46 A28 28 0 0 1 32 60Z M32 32 L7.8 46 A28 28 0 0 1 7.8 18Z" fill="{h2}"/><path d="M32 4 V60 M7.8 18 L56.2 46 M56.2 18 L7.8 46" stroke="{LEAD}" stroke-width="1.4"/>'
    for l in (1, 2, 3):
        put('pieces', 'glass', f'unit-{s}-{l}', halo + about(1.03, lead(figure(l, c)), 32, 50))
    put('pieces', 'glass', f'tower-{s}', halo + lead([('M21 24 H43 V56 H21Z', c['main']), ('M17 11 h6 v5 h6 v-5 h6 v5 h6 v-5 h6 v13 H17Z', c['dark']), ('M27.6 56 V43 C27.6 38 36.4 38 36.4 43 V56Z', h1), ('M29.4 27 h5.2 v7 h-5.2Z', h1)], 2.2))
    put('pieces', 'glass', f'hq-{s}', lead([('M4 60 V26 L32 3 L60 26 V60Z', h1), ('M4 60 V26 L32 3 V60Z', h2), ('M13 57 V31 L32 14 L51 31 V57Z', c['main']), ('M32 14 L51 31 H13Z', c['dark']), ('M25 57 V44 C25 36 39 36 39 44 V57Z', h1)], 2.4) + f'<circle cx="32" cy="24.6" r="4" fill="{c["flag"]}" stroke="{LEAD}" stroke-width="1.8"/>')
    put('pieces', 'glass', f'mine-{s}', halo.replace(h1, c['main']).replace(h2, c['dark']) + lead([('M16 27 L24 15 H40 L48 27 L32 51Z', '#ffc93a'), ('M24 15 L27 27 H16Z', '#ffe9a0'), ('M40 15 L37 27 H48Z', '#f09a12'), ('M27 27 H37 L32 51Z', '#ffdf7a')], 2))
def glass(name, cols, extra=''):
    a, b, c, d = cols
    put('boards', 'glass', name, rect(a) + poly([(0, 0), (36, 0), (26, 28), (0, 22)], b) + poly([(64, 34), (64, 64), (34, 64), (26, 28)], c) + poly([(0, 22), (26, 28), (34, 64), (0, 64)], d) + f'<path d="M36 0 L26 28 L0 22 M26 28 L34 64 M26 28 L64 34" fill="none" stroke="{LEAD}" stroke-width="1.5" opacity=".8"/><rect width="64" height="64" fill="none" stroke="{LEAD}" stroke-width="3.6"/>' + extra)
glass('ground-neutral', ('#d5dbc4', '#e3e6d2', '#c8d1bb', '#dcdfc8')); glass('ground-fire', ('#b81d1d', '#d23a1f', '#c42a1c', '#a51519')); glass('ground-ice', ('#1c55a8', '#2f74c8', '#2463b8', '#174691'))
glass('ground-fire-cut-off', ('#b98079', '#c79289', '#bf8a81', '#ad746d')); glass('ground-ice-cut-off', ('#8096b0', '#93a8c0', '#8a9fb8', '#748ba6'))
glass('ground-mine-spot', ('#d5dbc4', '#e3e6d2', '#c8d1bb', '#dcdfc8'), f'<path d="M32 17 L47 32 L32 47 L17 32Z" fill="#ffc93a" stroke="{LEAD}" stroke-width="2"/><path d="M17 32 H47 M32 17 V47" stroke="{LEAD}" stroke-width="1.3"/>')
put('boards', 'glass', 'ground-void', rect('#2b2825') + '<path d="M0 21 H64 M0 43 H64 M22 0 V21 M48 21 V43 M14 43 V64" stroke="#1a1816" stroke-width="2.4"/>')

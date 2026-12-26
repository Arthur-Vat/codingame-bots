"""One SVG a board: a position drawn with a pieces' theme on a board's theme, as the app draws it."""
import re, sys, os
H = os.path.dirname(os.path.abspath(__file__))
APP = H + '/../w-themes/studio/web/src/games/ice-and-fire/themes'
ROWS = ["rrrr..##..##", "rrrrr..#...#", "rrrrrr.....#", "#rrrrr......", "##rrrr.bb...", "##.rr.bbb...", "..Rbbbbbbb##", "..RRbbbbbb##", "....bbbbbbb#", "#...bbbbbbbb", "#...#bb.bbbb", "##..##.bbbbb"]
SPOTS = [(3, 1), (5, 2), (8, 3), (8, 10), (6, 9), (3, 8)]
BUILD = [('hq', 0, 0, 0), ('hq', 1, 11, 11), ('mine', 0, 3, 1), ('mine', 1, 8, 10), ('tower', 0, 3, 3), ('tower', 1, 8, 8)]
UNITS = [(0, 1, 5, 1), (0, 1, 5, 4), (0, 1, 4, 5), (0, 2, 5, 3), (0, 3, 4, 4), (0, 1, 2, 7), (0, 2, 2, 2),
         (1, 1, 3, 6), (1, 1, 8, 4), (1, 1, 5, 8), (1, 2, 5, 6), (1, 2, 4, 7), (1, 3, 6, 6), (1, 1, 6, 5), (1, 2, 9, 9)]
SIDE = ('fire', 'ice')
def load(kind, theme, name):
    for base in (H + '/out', APP):
        p = f'{base}/{kind}/{theme}/{name}.svg'
        if os.path.exists(p): return re.sub(r'^.*?<svg[^>]*>|</svg>\s*$', '', open(p).read(), flags=re.S)
    raise SystemExit(f'no {kind}/{theme}/{name}')
class Sheet:
    def __init__(self): self.defs = {}
    def use(self, kind, theme, name, x, y, extra='', size=1):
        key = f'{kind[0]}-{theme}-{name}'
        if key not in self.defs:
            b = load(kind, theme, name)
            b = re.sub(r'id="([^"]+)"', lambda m: f'id="{key}-{m[1]}"', b); b = re.sub(r'url\(#([^)]+)\)', lambda m: f'url(#{key}-{m[1]})', b)
            self.defs[key] = f'<symbol id="{key}" viewBox="0 0 64 64">{b}</symbol>'
        return f'<use href="#{key}" x="{x}" y="{y}" width="{size}" height="{size}"{extra}/>'
    def svg(self, body, w, h, px):
        return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{px}" height="{px*h/w:.0f}"><defs>{"".join(self.defs.values())}</defs>{body}</svg>'
def board(pieces, ground, x0=0, y0=0, n=12, px=640, mirror=True):
    s = Sheet(); b = ''
    for y in range(y0, y0 + n):
        for x in range(x0, x0 + n):
            c = ROWS[y][x]
            name = {'#': 'void', '.': 'mine-spot' if (x, y) in SPOTS else 'neutral', 'r': 'fire', 'b': 'ice', 'R': 'fire-cut-off', 'B': 'ice-cut-off'}[c]
            flip = mirror and (x * 7 + y * 13 + x * y) % 2
            t = f' transform="matrix(-1 0 0 1 {2*x+1} 0)"' if flip else ''
            b += s.use('boards', ground, 'ground-' + name, x, y, t)
            if (x, y) in SPOTS and c in 'rb' and not any(q[2:] == (x, y) for q in BUILD):
                b += f'<path d="M.5 .26L.74 .5L.5 .74L.26 .5Z" transform="translate({x} {y})" fill="none" stroke="#f2c14e" stroke-width=".07" stroke-dasharray=".12 .08"/>'
    for k, o, x, y in BUILD:
        if x0 <= x < x0 + n and y0 <= y < y0 + n: b += s.use('pieces', pieces, f'{k}-{SIDE[o]}', x, y)
    for o, l, x, y in UNITS:
        if x0 <= x < x0 + n and y0 <= y < y0 + n: b += s.use('pieces', pieces, f'unit-{SIDE[o]}-{l}', x, y, ' opacity=".45"' if ROWS[y][x] in 'RB' else '')
    for y in range(y0, y0 + n):
        for x in range(x0, x0 + n):
            if ROWS[y][x] in 'RB': b += f'<path d="M{x} {y+.5} L{x+.5} {y} M{x} {y+1} L{x+1} {y} M{x+.5} {y+1} L{x+1} {y+.5}" stroke="#000" stroke-opacity=".25" stroke-width=".05"/>'
    out = s.svg(b, n, n, px)
    return out.replace(f'viewBox="0 0 {n} {n}"', f'viewBox="{x0} {y0} {n} {n}"')
def row(pieces, ground, px=640):
    """The twelve pieces of a set, a side a row, on their own ground."""
    s = Sheet(); b = ''
    for j, side in enumerate(SIDE):
        for i, p in enumerate(('unit-%s-1', 'unit-%s-2', 'unit-%s-3', 'tower-%s', 'mine-%s', 'hq-%s')):
            b += s.use('boards', ground, 'ground-' + side, i, j) + s.use('pieces', pieces, p % side, i, j)
    return s.svg(b, 6, 2, px)
if __name__ == '__main__':
    os.makedirs(H + '/svg', exist_ok=True)
    for p, g in (('scandinavian', 'scandinavian'), ('scandinavian-a', 'scandinavian'), ('scandinavian-b', 'scandinavian'), ('slate', 'slate'), ('chess', 'chess'), ('staff', 'staff'), ('origami', 'origami'), ('greek', 'greek'), ('glass', 'glass'), ('nouveau', 'nouveau'), ('kupka', 'kupka'), ('klimt', 'klimt'), ('azulejo', 'azulejo'), ('pixel', 'pixel')):
        m = g not in ('scandinavian', 'slate', 'greek')
        open(f'{H}/svg/{p}-board.svg', 'w').write(board(p, g, mirror=m)); open(f'{H}/svg/{p}-row.svg', 'w').write(row(p, g))

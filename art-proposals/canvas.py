import os, json, datetime, re
import compose as C
H = C.H; R = H + '/canvas/project'; A = H + '/canvas-art'; os.makedirs(A, exist_ok=True); os.makedirs(R, exist_ok=True)
URL = dict(l.split() for l in open(H + '/urls.txt'))
BG, PANEL, LINE, INK, SOFT, ACC = '#14181f', '#1d232c', '#2f3845', '#f1f4f8', '#b4bfcd', '#8ab8ff'
FONT = "Inter, system-ui, 'Segoe UI', sans-serif"
def page(name, title, w, h, body, script='', props=''):
    open(f'{R}/{name}.dc.html', 'w').write(f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&amp;display=swap">
<style>
body{{margin:0}}
a{{color:{ACC}}}a:hover{{color:#b5d2ff}}
@keyframes come{{from{{opacity:0}}}}
@media (prefers-reduced-motion: reduce){{*{{animation:none!important}}}}
</style>
</helmet>
{body}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{{props}"$preview":{{"width":{w},"height":{h}}}}}'>
{script or 'class Component extends DCLogic { renderVals() { return {}; } }'}
</script>
</body>
</html>
''')
def art(name, svg): open(f'{A}/{name}.svg', 'w').write(svg); return '/_blob/' + URL[name]
boards = {}; order = []
def place(name, x, y, w, h, title, **k):
    boards[f'{name}.dc.html'] = dict(x=x, y=y, w=w, h=h, title=title, **k); order.append(f'{name}.dc.html')

# the Scandinavian pieces, today's and two stronger sets, on the same corner of a game
cols = ''
for p, h, t in (('scandinavian', 'Today', 'Muted colours, thin shapes, no outline.'),
                ('scandinavian-a', 'A. Same figures, stronger', 'Deeper colours, dark weapons, a cream outline.'),
                ('scandinavian-b', 'B. Painted wooden pegs', 'Fuller shapes. Level: bands, a spear, a crown.')):
    b = art(f'{p}-corner', C.board(p, 'scandinavian', 1, 1, 8, 480, mirror=False)); r = art(f'{p}-pieces', C.row(p, 'scandinavian', 480))
    cols += f'''<div style="display: flex; flex-direction: column; gap: 14px; width: 480px">
<h2 style="margin: 0; font-size: 24px; line-height: 1.2; font-weight: 600; color: {INK}">{h}</h2>
<p style="margin: 0; font-size: 16px; line-height: 1.4; color: {SOFT}">{t}</p>
<img src="{b}" alt="Part of a game drawn with this set" style="display: block; width: 480px; height: 480px; border-radius: 8px">
<img src="{r}" alt="The six pieces of each side" style="display: block; width: 480px; height: 160px; border-radius: 8px">
</div>
'''
page('Main', 'Scandinavian minimal pieces', 1600, 900, f'''<div style="width: 1600px; height: 900px; box-sizing: border-box; padding: 44px 48px; background: {BG}; font-family: {FONT}; display: flex; flex-direction: column; gap: 28px">
<h1 style="margin: 0; font-size: 36px; line-height: 1.1; font-weight: 700; color: {INK}">Scandinavian minimal pieces</h1>
<div style="display: flex; gap: 32px">
{cols}</div>
</div>''')
place('Main', 0, 0, 1600, 900, 'Scandinavian minimal: today, A, B')

# six new themes: a whole board and the pieces
THEMES = (('slate', 'Slate', 'Flat tokens in the studio’s own colours. Level 1, 2, 3: one, two, three chevrons.', False),
          ('chess', 'Chess club', 'Lacquered pieces on a wooden board. Level 1, 2, 3: pawn, knight, queen.', True),
          ('staff', 'Staff map', 'Blocks on a paper map, with military map signs. Level 1, 2, 3: one, two, three bars.', True),
          ('origami', 'Origami', 'Folded paper with sharp facets. Level 1, 2, 3: bird, fox, crane.', True),
          ('greek', 'Greek vase', 'Painted roundels on clay. Level 1, 2, 3: helmet, crest, tall crest and laurel.', False),
          ('glass', 'Stained glass', 'Leaded glass, bright colours. Level 1, 2, 3: spear, shield, banner.', True))
for i, (k, n, t, m) in enumerate(THEMES):
    b = art(f'{k}-board', C.board(k, k, px=640, mirror=m)); r = art(f'{k}-pieces', C.row(k, k, 640))
    f = n.replace(' ', '')
    page(f, n, 736, 1040, f'''<div style="width: 736px; height: 1040px; box-sizing: border-box; padding: 40px 48px; background: {BG}; font-family: {FONT}; display: flex; flex-direction: column; gap: 14px">
<h1 style="margin: 0; font-size: 34px; line-height: 1.1; font-weight: 700; color: {INK}">{n}</h1>
<p style="margin: 0; font-size: 16px; line-height: 1.4; color: {SOFT}">{t}</p>
<img src="{b}" alt="A game drawn with the {n} theme" style="display: block; width: 640px; height: 640px; border-radius: 8px">
<img src="{r}" alt="The six pieces of each side" style="display: block; width: 640px; height: 213px; border-radius: 8px">
</div>''')
    place(f, (i % 3) * 816, 1360 + (i // 3) * 1160, 736, 1040, n)

# moving a unit: works in Play
N, X0, Y0 = 8, 1, 1
us, bs = C.UNITS + [(1, 1, 6, 3)], C.BUILD
C.ROWS = [r if i != 3 else '#rrrrrbb....' for i, r in enumerate(C.ROWS)]
C.UNITS = []; ground = art('moves-ground', C.board('scandinavian-a', 'scandinavian', X0, Y0, N, 640, mirror=False)); C.UNITS = us
for side in C.SIDE:
    for l in (1, 2, 3): art(f'unit-{side}-{l}', open(f'{H}/out/pieces/scandinavian-a/unit-{side}-{l}.svg').read())
    art(f'ground-{side}', open(f'{C.APP}/boards/scandinavian/ground-{side}.svg').read())
inside = lambda x, y: X0 <= x < X0 + N and Y0 <= y < Y0 + N
units = [dict(id=i, side=C.SIDE[o], level=l, x=x - X0, y=y - Y0, dead=False) for i, (o, l, x, y) in enumerate(u for u in us if inside(u[2], u[3]) and C.ROWS[u[3]][u[2]] not in 'RB')]
rows = [r[X0:X0 + N].replace('R', '.') for r in C.ROWS[Y0:Y0 + N]]
build = [dict(kind=k, side=C.SIDE[o], x=x - X0, y=y - Y0) for k, o, x, y in bs if inside(x, y)]
script = '''const N = 8;
const ROWS = %s;
const UNITS = %s;
const BUILT = %s;
const BLUE = %s;
const ART = %s;
const pc = (v) => (v * 100) / N + '%%';
class Component extends DCLogic {
  constructor(props) { super(props); this.state = this.fresh(); this.board = null; this.timers = []; }
  fresh() { return { units: UNITS.map((u) => ({ ...u })), land: [], sel: null, drag: null, look: (this.state && this.state.look) || 'outline', ms: (this.state && this.state.ms) || 220, note: 'Drag a red unit, or press it and then a cell.' }; }
  componentWillUnmount() { this.timers.forEach(clearTimeout); }
  still() { return typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches; }
  owner(s, x, y) {
    for (let i = s.land.length - 1; i >= 0; i--) if (s.land[i].x === x && s.land[i].y === y) return s.land[i].side;
    const c = ROWS[y][x]; return c === 'r' ? 'fire' : c === 'b' ? 'ice' : c === '#' ? 'void' : null;
  }
  built(s, x, y) { const b = BUILT.find((q) => q.x === x && q.y === y); return b && this.owner(s, x, y) === b.side ? b : null; }
  guarded(s, x, y, by) { return [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => { const q = this.built(s, x + a, y + b); return q && q.kind === 'tower' && q.side !== by && this.owner(s, x, y) === q.side; }); }
  cells(s, u) {
    return [[1, 0], [-1, 0], [0, 1], [0, -1]].map(([a, b]) => [u.x + a, u.y + b]).filter(([x, y]) => {
      if (x < 0 || y < 0 || x >= N || y >= N || this.owner(s, x, y) === 'void') return false;
      const other = s.units.find((q) => !q.dead && q.x === x && q.y === y);
      if (other && other.side === u.side) return false;
      const b = this.built(s, x, y); if (b && b.side === u.side) return false;
      if (u.level < 3 && ((other && other.level >= u.level) || this.guarded(s, x, y, u.side))) return false;
      return true;
    }).map(([x, y]) => ({ x, y, take: s.units.some((q) => !q.dead && q.side !== u.side && q.x === x && q.y === y) || !!this.built(s, x, y) }));
  }
  go(id, x, y) {
    this.setState((s) => {
      const u = s.units.find((q) => q.id === id);
      return { units: s.units.map((q) => q.id === id ? { ...q, x, y } : !q.dead && q.x === x && q.y === y ? { ...q, dead: true } : q),
        land: this.owner(s, x, y) === u.side ? s.land : [...s.land, { x, y, side: u.side }], sel: null, drag: null, note: 'Moved. In this trial a unit can move again at once.' };
    });
  }
  at(e) { const r = this.board.getBoundingClientRect(); return [((e.clientX - r.left) / r.width) * N, ((e.clientY - r.top) / r.height) * N]; }
  down(e) {
    if (!this.board) return; const [px, py] = this.at(e); const x = Math.floor(px), y = Math.floor(py); const s = this.state;
    const mine = s.units.find((q) => !q.dead && q.side === 'fire' && q.x === x && q.y === y);
    if (mine) { e.preventDefault(); try { this.board.setPointerCapture(e.pointerId); } catch (err) {} this.setState({ sel: mine.id, was: s.sel, drag: { id: mine.id, px, py, x0: px, y0: py, on: false } }); return; }
    const u = s.units.find((q) => q.id === s.sel); if (!u) return;
    if (this.cells(s, u).some((c) => c.x === x && c.y === y)) this.go(u.id, x, y); else this.setState({ sel: null });
  }
  move(e) {
    const d = this.state.drag; if (!d) return; const [px, py] = this.at(e);
    this.setState({ drag: { ...d, px, py, on: d.on || Math.hypot(px - d.x0, py - d.y0) > 0.12 } });
  }
  up() {
    const s = this.state, d = s.drag; if (!d) return; const u = s.units.find((q) => q.id === d.id);
    if (!d.on) { this.setState({ drag: null, sel: s.was === d.id ? null : d.id }); return; }
    const x = Math.floor(d.px), y = Math.floor(d.py);
    if (this.cells(s, u).some((c) => c.x === x && c.y === y)) this.go(u.id, x, y); else this.setState({ drag: null, sel: d.id, note: 'Not a cell it can reach: it glides back.' });
  }
  blue() {
    this.timers.forEach(clearTimeout); this.setState({ ...this.fresh(), note: 'Blue plays four moves, one after the other.' });
    this.timers = BLUE.map(([id, x, y], i) => setTimeout(() => this.go(id, x, y), 350 + i * (this.state.ms + 160)));
  }
  renderVals() {
    const s = this.state, still = this.still(), ms = still ? 0 : s.ms; const sel = s.units.find((q) => q.id === s.sel && !q.dead);
    const cells = sel ? this.cells(s, sel) : []; const d = s.drag && s.drag.on ? s.drag : null;
    const over = d ? Math.floor(d.px) + ',' + Math.floor(d.py) : '';
    const has = (x, y) => cells.some((c) => c.x === x && c.y === y);
    const dim = []; if (sel && s.look === 'spotlight') for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) if (!has(x, y) && !(x === sel.x && y === sel.y) && this.owner(s, x, y) !== 'void') dim.push({ left: pc(x), top: pc(y) });
    const opt = (list, now, set) => list.map(([id, label]) => ({ label, on: id === now, off: id !== now, pick: () => set(id) }));
    return {
      setBoard: (el) => { this.board = el; }, down: (e) => this.down(e), move: (e) => this.move(e), up: () => this.up(), note: s.note,
      land: s.land.map((c) => ({ src: ART['ground-' + c.side], left: pc(c.x), top: pc(c.y), time: ms + 'ms' })), dim,
      marks: cells.map((c) => { const hot = over === c.x + ',' + c.y; return { left: pc(c.x), top: pc(c.y), label: (c.take ? 'Take ' : 'Move to ') + (c.x + 1) + ', ' + (c.y + 1),
        key: (e) => { if (e.detail === 0) this.go(sel.id, c.x, c.y); },
        frame: s.look !== 'dots', dot: s.look === 'dots' && !c.take, ring: s.look === 'dots' && c.take,
        line: c.take ? '#ff9d1f' : '#ffffff', fill: hot ? 'rgba(255,255,255,.62)' : s.look === 'outline' ? 'rgba(255,255,255,.26)' : 'rgba(255,255,255,.1)', size: hot ? '46%%' : '30%%' }; }),
      home: sel ? [{ left: pc(sel.x), top: pc(sel.y), src: ART['unit-' + sel.side + '-' + sel.level], ghost: !!d }] : [],
      units: s.units.map((u) => { const g = d && d.id === u.id; return { src: ART['unit-' + u.side + '-' + u.level], left: g ? pc(d.px - 0.5) : pc(u.x), top: g ? pc(d.py - 0.62) : pc(u.y),
        label: (u.side === 'fire' ? 'Red' : 'Blue') + ' level ' + u.level + ' at ' + (u.x + 1) + ', ' + (u.y + 1), key: (e) => { if (e.detail === 0 && u.side === 'fire') this.setState({ sel: s.sel === u.id ? null : u.id }); },
        z: g ? 9 : u.id === s.sel ? 6 : 4, scale: g ? 'scale(1.18)' : 'none', shadow: g ? 'drop-shadow(0 9px 6px rgba(0,0,0,.38))' : 'none', fade: u.dead ? 0 : 1, hand: u.side === 'fire' ? (g ? 'grabbing' : 'grab') : 'default',
        tab: u.dead || u.side !== 'fire' ? -1 : 0, trans: g ? 'transform 120ms ease-out, filter 120ms ease-out' : 'left ' + ms + 'ms cubic-bezier(.3,.1,.2,1), top ' + ms + 'ms cubic-bezier(.3,.1,.2,1), transform 140ms ease-out, filter 140ms ease-out, opacity ' + Math.round(ms * 0.5) + 'ms linear ' + Math.round(ms * 0.45) + 'ms' }; }),
      looks: opt([['outline', 'Outline'], ['spotlight', 'Spotlight'], ['dots', 'Dots']], s.look, (look) => this.setState({ look })),
      speeds: opt([[140, 'Quick'], [220, 'Medium'], [380, 'Slow']], s.ms, (v) => this.setState({ ms: v })),
      blue: () => this.blue(), reset: () => { this.timers.forEach(clearTimeout); this.setState(this.fresh()); }
    };
  }
}'''
find = lambda o, x, y: next(u['id'] for u in units if u['side'] == C.SIDE[o] and (u['x'], u['y']) == (x - X0, y - Y0))
blue = [(find(1, 6, 6), 5 - X0 + 1, 5 - Y0), (find(1, 6, 6), 5 - X0, 5 - Y0), (find(1, 8, 4), 7 - X0 + 1, 3 - Y0), (find(1, 5, 8), 4 - X0, 8 - Y0)]
blue = [(find(1, 6, 5), 6 - X0, 4 - Y0), (find(1, 5, 6), 5 - X0, 5 - Y0), (find(1, 6, 6), 6 - X0, 5 - Y0), (find(1, 3, 6), 3 - X0, 7 - Y0)]
script = script % (json.dumps(rows), json.dumps(units), json.dumps(build), json.dumps(blue), json.dumps({k: '/_blob/' + v for k, v in URL.items() if k.startswith(('unit', 'ground'))}))
btn = lambda bg, ink, line: f'min-height: 44px; padding: 0 16px; border: 1px solid {line}; border-radius: 8px; background: {bg}; color: {ink}; font: 600 15px/1 {FONT}; cursor: pointer'
def choice(title, name):
    return f'''<div style="display: flex; flex-direction: column; gap: 10px">
<h2 style="margin: 0; font-size: 16px; line-height: 1.3; font-weight: 600; color: {INK}">{title}</h2>
<div style="display: flex; flex-wrap: wrap; gap: 8px">
<sc-for list="{{{{ {name} }}}}" as="o" hint-placeholder-count="3">
<sc-if value="{{{{ o.on }}}}" hint-placeholder-val="{{{{ false }}}}"><button type="button" aria-pressed="true" onClick="{{{{ o.pick }}}}" style="{btn(ACC, '#0c1b30', ACC)}">{{{{ o.label }}}}</button></sc-if>
<sc-if value="{{{{ o.off }}}}" hint-placeholder-val="{{{{ true }}}}"><button type="button" aria-pressed="false" onClick="{{{{ o.pick }}}}" style="{btn(PANEL, INK, LINE)}">{{{{ o.label }}}}</button></sc-if>
</sc-for>
</div>
</div>'''
CELL = 'position: absolute; box-sizing: border-box; width: 12.5%; height: 12.5%'
page('Moves', 'Moving a unit', 1100, 800, f'''<div style="width: 1100px; height: 800px; box-sizing: border-box; padding: 40px 48px; background: {BG}; font-family: {FONT}; display: flex; flex-direction: column; gap: 24px">
<h1 style="margin: 0; font-size: 34px; line-height: 1.1; font-weight: 700; color: {INK}">Moving a unit</h1>
<div style="display: flex; gap: 40px; align-items: flex-start">
<div ref="{{{{ setBoard }}}}" onPointerDown="{{{{ down }}}}" onPointerMove="{{{{ move }}}}" onPointerUp="{{{{ up }}}}" onPointerCancel="{{{{ up }}}}" style="position: relative; flex: none; width: 640px; height: 640px; border-radius: 8px; overflow: hidden; touch-action: none; user-select: none">
<img src="{ground}" alt="Part of a map" draggable="false" style="display: block; width: 640px; height: 640px">
<sc-for list="{{{{ land }}}}" as="c" hint-placeholder-count="0"><img src="{{{{ c.src }}}}" alt="" draggable="false" style="{CELL}; left: {{{{ c.left }}}}; top: {{{{ c.top }}}}; animation: come {{{{ c.time }}}} linear"></sc-for>
<sc-for list="{{{{ dim }}}}" as="c" hint-placeholder-count="0"><div style="{CELL}; left: {{{{ c.left }}}}; top: {{{{ c.top }}}}; background: rgba(16,20,28,.46)"></div></sc-for>
<sc-for list="{{{{ home }}}}" as="c" hint-placeholder-count="0"><div style="{CELL}; left: {{{{ c.left }}}}; top: {{{{ c.top }}}}; background: rgba(255,255,255,.34)"><sc-if value="{{{{ c.ghost }}}}" hint-placeholder-val="{{{{ false }}}}"><img src="{{{{ c.src }}}}" alt="" draggable="false" style="display: block; width: 100%; height: 100%; opacity: .35"></sc-if></div></sc-for>
<sc-for list="{{{{ units }}}}" as="u" hint-placeholder-count="12"><button type="button" aria-label="{{{{ u.label }}}}" tabindex="{{{{ u.tab }}}}" onClick="{{{{ u.key }}}}" style="{CELL}; left: {{{{ u.left }}}}; top: {{{{ u.top }}}}; z-index: {{{{ u.z }}}}; opacity: {{{{ u.fade }}}}; transform: {{{{ u.scale }}}}; filter: {{{{ u.shadow }}}}; transition: {{{{ u.trans }}}}; cursor: {{{{ u.hand }}}}; padding: 0; border: 0; background: transparent"><img src="{{{{ u.src }}}}" alt="" draggable="false" style="display: block; width: 100%; height: 100%"></button></sc-for>
<sc-for list="{{{{ marks }}}}" as="m" hint-placeholder-count="0"><button type="button" aria-label="{{{{ m.label }}}}" onClick="{{{{ m.key }}}}" style="{CELL}; left: {{{{ m.left }}}}; top: {{{{ m.top }}}}; z-index: 5; display: grid; place-items: center; padding: 0; border: 0; background: transparent; cursor: pointer; animation: come 130ms linear">
<sc-if value="{{{{ m.frame }}}}" hint-placeholder-val="{{{{ true }}}}"><span style="grid-area: 1/1; width: 84%; height: 84%; box-sizing: border-box; border: 4px solid {{{{ m.line }}}}; border-radius: 12px; background: {{{{ m.fill }}}}; box-shadow: 0 0 0 1.5px rgba(20,24,31,.55), inset 0 0 0 1.5px rgba(20,24,31,.35)"></span></sc-if>
<sc-if value="{{{{ m.dot }}}}" hint-placeholder-val="{{{{ false }}}}"><span style="grid-area: 1/1; width: {{{{ m.size }}}}; height: {{{{ m.size }}}}; border-radius: 50%; background: #17324f; box-shadow: 0 0 0 3px #ffffff; opacity: .92"></span></sc-if>
<sc-if value="{{{{ m.ring }}}}" hint-placeholder-val="{{{{ false }}}}"><span style="grid-area: 1/1; width: 88%; height: 88%; box-sizing: border-box; border: 6px solid #ff9d1f; border-radius: 50%; box-shadow: 0 0 0 1.5px rgba(20,24,31,.6)"></span></sc-if>
</button></sc-for>
</div>
<div style="display: flex; flex-direction: column; gap: 30px; width: 320px">
<p style="margin: 0; min-height: 50px; font-size: 17px; line-height: 1.45; color: {INK}">{{{{ note }}}}</p>
{choice('Cells it can reach', 'looks')}
{choice('Speed of the glide', 'speeds')}
<div style="display: flex; flex-wrap: wrap; gap: 8px">
<button type="button" onClick="{{{{ blue }}}}" style="{btn('#ffffff', '#14181f', '#ffffff')}">Play Blue’s turn</button>
<button type="button" onClick="{{{{ reset }}}}" style="{btn('transparent', INK, LINE)}">Start again</button>
</div>
<p style="margin: 0; font-size: 15px; line-height: 1.5; color: {SOFT}">White marks a free cell or enemy land, orange a cell where the unit takes a piece. A dropped unit that cannot go there glides back.</p>
</div>
</div>
</div>''', script)
place('Moves', 1680, 0, 1100, 800, 'Moving a unit (press Play)', is_interactive=True)
notes = {'t1': dict(x=0, y=1010, text='New themes', kind='title1', maxW=2368)}
now = datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
json.dump({'v': 3, 'createdOnFiles': {'v': 1, 'at': now}, 'title': 'Ice and Fire themes and moves', 'launch': {'view': 'canvas'}, 'pages': [], 'boards': boards, 'order': order, 'notes': notes, 'designSystems': []}, open(R + '/canvas.json', 'w'), indent=1)

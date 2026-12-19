"""Every tower built in the games against zasmu, read from the game files'
boards: where it stands, what it changes on the enemy's next turn, and what
becomes of it. Writes towers.pkl (one dict per tower).

The enemy's next turn is modelled in Python on the board after the tower's
ply: the enemy's cheapest chain of trainings into each of our cells (10, 20
or 30 gold by the level needed, rules of RULES.md "Capture"), starting from
its active cells, its units' one free step counted as a first step at no
cost, within the gold it has at the start of its ply. "Reach" is our cells it
can enter that way; "cut" the most of our active cells one such chain takes
or cuts off from our HQ. The same with the tower removed (its cell empty, its
protection gone) gives the tower's effect.
Usage: python3 towers.py <data>/ice-and-fire [jobs]
"""
import csv, glob, heapq, json, os, pickle, re, sys
from multiprocessing import Pool

W = os.path.dirname(os.path.abspath(__file__))
N = 12
HDR = re.compile(r'^### Ply (\d+) · turn (\d+) · (red|blue) to play')
INF = 10 ** 9


def group(name, release):
    if name == 'zasmu':
        return 'zasmu'
    if name != 'Tarleya':
        return None
    if release == 'ice-and-fire-v037':
        return 'v037'
    if release in ('ice-and-fire-v034', 'ice-and-fire-v035', 'ice-and-fire-v036'):
        return 'v034-36'
    return None


def boards(path):
    """Board at the start of each ply: {ply: [[cell str of 2 chars]*12]*12} as b[y][x]."""
    out, lines = {}, open(path).read().split('\n')
    i = 0
    while i < len(lines):
        m = HDR.match(lines[i])
        if m:
            ply = int(m.group(1))
            j = i + 1
            while not lines[j].startswith('```text'):
                j += 1
            rows = lines[j + 2:j + 2 + N]
            out[ply] = [[r[3 + 3 * x:5 + 3 * x] for x in range(N)] for r in rows]
            i = j + 2 + N
        else:
            i += 1
    return out


def nbrs(b, x, y):
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        u, v = x + dx, y + dy
        if 0 <= u < N and 0 <= v < N and b[v][u] != '##':
            yield u, v


def active(b, L):
    return {(x, y) for y in range(N) for x in range(N) if b[y][x][0] == L}


def protected(b, L, skip=None):
    """Our active cells protected by an active tower of ours (towers at skip removed)."""
    p = set()
    for (x, y) in active(b, L):
        if b[y][x][1] == 'T' and (x, y) != skip:
            p.add((x, y))
            for u, v in nbrs(b, x, y):
                if b[v][u][0] == L:
                    p.add((u, v))
    return p


def need(b, L, prot, c, skip):
    """Level the enemy needs to enter our (side L) cell c; 0 if not ours."""
    x, y = c
    o, k = b[y][x]
    if o.upper() != L:
        return 0
    if k == 'T' and c != skip:
        return 3
    if o == L and c in prot:
        return 3
    if k in '123':
        return min(int(k) + 1, 3)
    return 1


def chains(b, L, E, skip=None):
    """Enemy (letter E) Dijkstra into the board: dist and pred per cell."""
    prot = protected(b, L, skip)
    dist, pred, h = {}, {}, []
    for c in active(b, E):
        dist[c] = 0
        heapq.heappush(h, (0, c))
    # one free step of each enemy unit
    for (x, y) in active(b, E):
        k = b[y][x][1]
        if k in '123':
            lv = int(k)
            for u, v in nbrs(b, x, y):
                if b[v][u][0].upper() == E:
                    continue
                n = need(b, L, prot, (u, v), skip)
                o, kk = b[v][u]
                if o.upper() != L:
                    n = 1 if kk not in '123' else min(int(kk) + 1, 3)
                if lv >= n and dist.get((u, v), INF) > 0:
                    dist[(u, v)] = 0
                    pred[(u, v)] = (x, y)
                    heapq.heappush(h, (0, (u, v)))
    while h:
        d, c = heapq.heappop(h)
        if d > dist.get(c, INF):
            continue
        for u, v in nbrs(b, *c):
            o, kk = b[v][u]
            if o.upper() == E:
                continue
            if o.upper() == L:
                n = need(b, L, prot, (u, v), skip)
            else:
                n = 1 if kk not in '123' else min(int(kk) + 1, 3)
            nd = d + 10 * n
            if nd < dist.get((u, v), INF):
                dist[(u, v)] = nd
                pred[(u, v)] = c
                heapq.heappush(h, (nd, (u, v)))
    return dist, pred


def connected(b, L, hq, removed):
    if hq in removed:
        return set()
    seen, st = {hq}, [hq]
    while st:
        c = st.pop()
        for u, v in nbrs(b, *c):
            if (u, v) not in seen and (u, v) not in removed and b[v][u][0] == L:
                seen.add((u, v))
                st.append((u, v))
    return seen


def effect(b, L, E, hq, budget, skip):
    dist, pred = chains(b, L, E, skip)
    mine = active(b, L) | {c for c in dist if b[c[1]][c[0]][0] == L.lower()}
    reach = [c for c in active(b, L) if dist.get(c, INF) <= budget]
    best = 0
    na = len(active(b, L))
    for t in reach:
        path, c = set(), t
        while c in pred:
            path.add(c)
            c = pred[c]
        path.add(c)
        lost = na - len(connected(b, L, hq, path))
        best = max(best, lost)
    return len(reach), best, min(dist.get(hq, INF), 999), set(reach)


def steps(b, srcs, target):
    if target in srcs:
        return 0
    seen, fr, d = set(srcs), list(srcs), 0
    while fr:
        d += 1
        nx = []
        for c in fr:
            for u, v in nbrs(b, *c):
                if (u, v) not in seen:
                    if (u, v) == target:
                        return d
                    seen.add((u, v))
                    nx.append((u, v))
        fr = nx
    return 99


def game(gid):
    try:
        rec = json.load(open(f'{W}/rec/{gid}.json'))
        idx = IDX.get(gid, {})
        names = [p['name'] for p in rec['players']]
        B = boards(f'{W}/gf/{gid}.md')
        gold = {}
        for r in csv.DictReader(open(f'{W}/gf/{gid}.csv')):
            gold[int(r['ply'])] = (float(r['red_gold']), float(r['blue_gold']))
        out = []
        for p, t in enumerate(rec['turns']):
            seat = t[0]['seat']
            g = group(names[seat], idx.get('release'))
            if g is None or not t[0]['lines']:
                continue
            cmds = t[0]['lines'][0].split(';')
            built = [tuple(map(int, c.split()[2:4])) for c in cmds if c.startswith('BUILD TOWER')]
            if not built or p + 1 not in B:
                continue
            L, E = ('R', 'B') if seat == 0 else ('B', 'R')
            hq = (0, 0) if seat == 0 else (N - 1, N - 1)
            ehq = (N - 1, N - 1) if seat == 0 else (0, 0)
            b = B[p + 1]
            turn = p // 2 + 1
            budget = gold[p + 1][1 - seat] if p + 1 in gold else 0
            base = effect(b, L, E, hq, budget, None)
            eact = active(b, E)
            for c in built:
                x, y = c
                if b[y][x] != L + 'T':
                    continue  # refused or already gone
                wo = effect(b, L, E, hq, budget, c)
                zone = {c} | {(u, v) for u, v in nbrs(b, x, y) if b[v][u][0] == L}
                others = protected(b, L, c)
                na = len(active(b, L))
                joint = any(na - len(connected(b, L, hq, {z})) > 1 for z in zone)
                fate = []
                for k in range(1, 6):
                    q = p + 2 * k
                    if q not in B:
                        fate.append(None)
                        continue
                    o, kk = B[q][y][x]
                    if o.upper() == L and kk == 'T':
                        fate.append('stand' if o == L else 'stand-inactive')
                    elif o.upper() == E:
                        fate.append('taken')
                    else:
                        fate.append('gone')
                lost_by = None
                for q in range(p + 2, p + 12):
                    if q not in B:
                        break
                    o, kk = B[q][y][x]
                    if not (o.upper() == L and kk == 'T'):
                        lost_by = ('L' + kk if kk in '123' else 'empty') if o.upper() == E else 'other'
                        break
                zk = None
                if p + 10 in B:
                    zk = sum(B[p + 10][v][u][0] == L for u, v in zone) / len(zone)
                out.append(dict(
                    game=gid, grp=g, seat=seat, won=rec['winner'] == seat, kind=idx.get('kind'),
                    turn=turn, ply=p, x=x, y=y, gold=gold.get(p, (0, 0))[seat], budget=budget,
                    towers_before=sum(1 for (u, v) in active(B[p], L) if B[p][v][u][1] == 'T'),
                    frontier=any(n in eact for n in nbrs(b, x, y)),
                    d_enemy=steps(b, eact, c) if eact else 99,
                    d_hq=steps(b, {hq}, c), d_ehq=steps(b, {ehq}, c),
                    zone=len(zone), overlap=len(zone & others), joint=joint,
                    reach_w=base[0], reach_wo=wo[0], cut_w=base[1], cut_wo=wo[1],
                    hq_w=base[2], hq_wo=wo[2],
                    zone_threat=len(zone & wo[3]),
                    built_this_ply=len(built), fate=fate, lost_by=lost_by, zone_kept5=zk))
        return out
    except Exception as e:  # report and go on
        return [dict(error=f'{gid}: {e!r}')]


def init(idx):
    global IDX
    IDX = idx


if __name__ == '__main__':
    data = sys.argv[1]
    idx = {}
    for l in open(data + '/index.jsonl'):
        d = json.loads(l)
        idx[str(d['game_id'])] = d
    gids = [os.path.basename(p)[:-5] for p in glob.glob(W + '/rec/*.json')]
    with Pool(int(sys.argv[2]) if len(sys.argv) > 2 else 4, init, (idx,)) as pool:
        res = [r for rs in pool.imap_unordered(game, gids, chunksize=20) for r in rs]
    errs = [r for r in res if 'error' in r]
    res = [r for r in res if 'error' not in r]
    print(len(gids), 'games,', len(res), 'towers,', len(errs), 'errors')
    for e in errs[:5]:
        print(e['error'])
    pickle.dump(res, open(W + '/towers.pkl', 'wb'))

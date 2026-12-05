"""Turns of v038 (red) against zasmu: per our turn t, the metrics at the start
of our ply and the change of the unit exchange over the full turn (our ply and
zasmu's reply). Writes turns.pkl."""
import csv, glob, json, os, pickle
import sys
S = sys.argv[1] if len(sys.argv) > 1 else '../loss'  # a folder with gf38/ (game files) and rec38/ (records)
out = []
for f in sorted(glob.glob(S + '/gf38/*.csv')):
    gid = os.path.basename(f)[:-4]
    rec = json.load(open(f'{S}/rec38/{gid}.json'))
    rows = [r for r in csv.DictReader(open(f))]
    ours = {}
    theirs = {}
    for r in rows:
        (ours if r['to_act'] == 'red' else theirs).setdefault(int(r['turn']), r)
    turns = sorted(ours)
    for t in turns:
        if t + 1 not in ours:
            continue
        a, b = ours[t], ours[t + 1]
        z = theirs.get(t)
        num = lambda r: {k: float(v) for k, v in r.items() if k not in ('to_act', 'phase')}
        out.append(dict(game=gid, seed=rec['seed'], won=rec['winner'] == 0, turn=t,
                        now=num(a), nxt=num(b), mid=num(z) if z else None,
                        prev=num(ours[t - 1]) if t - 1 in ours else None,
                        prev2=num(ours[t - 2]) if t - 2 in ours else None))
pickle.dump(out, open('turns.pkl', 'wb'))
print(len(out), 'turns from', len({o['game'] for o in out}), 'games')

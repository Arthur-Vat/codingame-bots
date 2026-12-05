"""Whether a plan close to the one our search chose would have left fewer units
open to a cut, at our ply before each of zasmu's replies and one and two of
our plies earlier. Usage: python3 avoid.py DIR, DIR holding route/kills.csv,
surprise/rows.csv and avoid/, avoid-b1/, avoid-b2/ (each with close.csv)."""
import csv, collections, os, statistics as st, sys

D = sys.argv[1]
K = {(r['game_id'], int(r['side']), int(r['turn'])): r for r in csv.DictReader(open(os.path.join(D, 'route/kills.csv')))}
S = {(r['game_id'], r['ply']): r for r in csv.DictReader(open(os.path.join(D, 'surprise/rows.csv')))}
for b, d in ((0, 'avoid'), (1, 'avoid-b1'), (2, 'avoid-b2')):
    P = collections.defaultdict(list)
    for r in csv.DictReader(open(os.path.join(D, d, 'close.csv'))):
        P[(r['game_id'], r['ply'], r['kind'])].append(r)
    res = collections.defaultdict(list)
    for (g, ply, kind), rs in P.items():
        # The position is `b` of our plies before the ply judged by the surprise rows.
        s = S.get((g, str(int(ply) + 2 * b)))
        if not s or s['opponent'] != 'zasmu':
            continue
        t, seat = int(s['turn']), int(s['seat'])
        if not 7 <= t <= 20:
            continue
        k = K.get((g, 1 - seat, t if seat == 0 else t + 1))
        if not k:
            continue
        cutu = sum(int(k[f'cut_l{i}']) for i in (1, 2, 3))
        ch = [r for r in rs if r['chosen'] == '1']
        if not ch:
            continue
        wc = int(ch[0]['worst_units'])
        alts = [int(r['worst_units']) for r in rs if r['chosen'] != '1' and r['rank'] != '' and int(r['gap']) <= 10]
        grp = 'cut' if (kind == 'bank' and cutu > 0) else ('control' if kind == 'control' else None)
        if grp:
            res[grp].append((wc, min(alts) if alts else None))
            if grp == 'cut' and b == 0:
                res['cut, foreseen' if int(s['surprise']) >= 0 else 'cut, missed'].append((wc, min(alts) if alts else None))
    for grp in ('cut', 'control', 'cut, foreseen', 'cut, missed'):
        if not res[grp]:
            continue
        x = res[grp]
        n = len(x)
        print(f'before {b} ({grp}): {n} positions; chosen exposes {st.mean(a[0] for a in x):.1f} (0 in {100*sum(a[0]==0 for a in x)/n:.0f}%); '
              f'a plan within 10 exposes >=10 less {100*sum(1 for a in x if a[1] is not None and a[1] <= a[0]-10)/n:.0f}%, '
              f'exposes none where chosen did {100*sum(1 for a in x if a[1] == 0 and a[0] > 0)/n:.0f}%')

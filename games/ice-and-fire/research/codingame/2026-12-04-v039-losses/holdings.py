"""Our level-1 units, mines, towers and active cells at the start of chosen game
turns, over all games of each group, whatever the result. Usage as by_seat.py:
python3 holdings.py G..."""
import csv, glob, json, os, sys
SIDES = ('red', 'blue')
for grp in sys.argv[1:]:
    acc = {}
    for path in sorted(glob.glob(f'gf{grp}/*.csv')):
        rec = json.load(open(f'rec{grp}/' + os.path.basename(path)[:-4] + '.json'))
        us = SIDES[next(i for i, p in enumerate(rec['players']) if p['name'] == 'Tarleya')]
        first = {}
        for r in csv.DictReader(open(path)):
            first.setdefault(int(r['turn']), r)
        for t in (10, 12, 14, 16, 20):
            if t in first:
                a = acc.setdefault(t, [0, 0, 0, 0, 0])
                r = first[t]
                a[0] += 1
                for i, c in enumerate(('level1', 'mines', 'towers', 'cells'), 1):
                    a[i] += float(r[f'{us}_{c}'])
    print(f'\n{grp}\n| turn | games | level 1 | mines | towers | cells |\n|---:|---:|---:|---:|---:|---:|')
    for t, a in sorted(acc.items()):
        print(f'| {t} | {a[0]} | ' + ' | '.join(f'{a[i] / a[0]:.2f}' for i in range(1, 5)) + ' |')

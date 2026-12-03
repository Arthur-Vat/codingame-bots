"""Early towers (turns 7-10, lead -29..+29) that fell within 5 turns: the enemy ply that took them."""
import pickle, json, csv, statistics as st, collections
import towers as TW
S = pickle.load(open('early.pkl', 'rb'))
def m(v): return sum(v)/len(v) if v else float('nan')
def md(v): return st.median(v) if v else float('nan')
out = collections.defaultdict(list)
last = None
for t in S:
    if t['fate'][4] != 'taken': continue
    if t['game'] != last:
        last = t['game']; b = TW.boards(f"gf/{t['game']}.md"); rec = json.load(open(f"rec/{t['game']}.json"))
        rows = {int(r['ply']): r for r in csv.DictReader(open(f"gf/{t['game']}.csv"))}
    L, E = ('R', 'B') if t['seat'] == 0 else ('B', 'R'); ec = 'blue' if t['seat'] == 0 else 'red'; oc = 'red' if t['seat'] == 0 else 'blue'
    j = next(q for q in range(t['ply'] + 2, t['ply'] + 12) if q in b and b[q][t['y']][t['x']] != L + 'T' and b[q][t['y']][t['x']][0] == E)
    q = j - 1  # the enemy's ply that took it
    cmds = rec['turns'][q][0]['lines'][0].split(';') if rec['turns'][q][0]['lines'] else []
    k = (t['grp'] == 'zasmu', t['frontier'])
    d = dict(turns_after=(q - t['ply'] + 1) // 2, l3_trained=sum(c.startswith('TRAIN 3') for c in cmds),
             trains=sum(c.startswith('TRAIN') for c in cmds), moves=sum(c.startswith('MOVE') for c in cmds),
             gold=float(rows[q][f'{ec}_gold']), captured=float(rows[j][f'{ec}_captured']) if j in rows else float('nan'),
             our_cells_lost=float(rows[q][f'{oc}_cells']) - float(rows[j][f'{oc}_cells']) if j in rows else float('nan'),
             l3_on_tower=b[j][t['y']][t['x']][1] == '3',
             trained_on=f"TRAIN 3 {t['x']} {t['y']}" in cmds)
    # the level 3 that took it: alive at our next ply's end (still there 2 plies later)?
    out[k].append(d)
print('| | ' + ' | '.join(f"{'zasmu' if z else 'us'} {'frontier' if f else '2+ steps'} ({len(out[(z,f)])})" for z in (True, False) for f in (True, False)) + ' |')
print('|---' * 5 + '|')
for name, fn in [('turns after the build (median)', lambda D: md([d['turns_after'] for d in D])),
                 ('enemy gold at the start of that ply (median)', lambda D: md([d['gold'] for d in D])),
                 ('level-3 trainings in that ply', lambda D: m([d['l3_trained'] for d in D])),
                 ('trainings in that ply', lambda D: m([d['trains'] for d in D])),
                 ('moves in that ply', lambda D: m([d['moves'] for d in D])),
                 ('cells captured in that ply', lambda D: m([d['captured'] for d in D])),
                 ('our active cells lost in that ply (median)', lambda D: md([d['our_cells_lost'] for d in D])),
                 ('a level 3 stands on the cell', lambda D: m([d['l3_on_tower'] for d in D])),
                 ('the level 3 trained on the tower itself', lambda D: m([d['trained_on'] for d in D]))]:
    print(f'| {name} | ' + ' | '.join(f'{fn(out[(z,f)]):.2f}' for z in (True, False) for f in (True, False)) + ' |')

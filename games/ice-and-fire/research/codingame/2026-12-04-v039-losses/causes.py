"""For each loss decided by a large cut, whether our search expected the reply (its
surprise at our ply before the cut) and why its model of the reply could have missed it.
Usage: python3 causes.py MOMENTS.csv ROWS.csv, the files of `ice-and-fire-review
codingame-moments --out` and `codingame-surprise --out` on the same games."""
import collections, csv, sys

def cause(r):
    # The order of `Cause` in the review crate's surprise.rs, the wall finder added.
    removed = int(r['taken']) + int(r['cut'])
    if removed == 0:
        return 'no cell of ours removed'
    if 2 * int(r['without_moves']) < removed:
        return 'moves needed'
    if int(r['finder']) >= removed:
        return "the search's cut finder finds it"
    if int(r['finder_wide']) >= removed:
        return 'only the wider cut finder'
    if int(r['wall']) >= removed:
        return 'only the wall finder (trainings alone)'
    return 'no finder'

rows = {(r['game_id'], int(r['ply'])): r for r in csv.DictReader(open(sys.argv[2]))}
seen = collections.Counter()
missed = collections.Counter()
for m in csv.DictReader(open(sys.argv[1])):
    if m['group'] != 'loss' or m['kind'] != 'large cut':
        continue
    r = rows.get((m['game_id'], int(m['ply']) - 1))  # our ply just before the cut
    if r is None:
        continue
    seen[cause(r)] += 1
    s = int(r['surprise'])
    seen['all'] += 1
    missed['all' if s <= -50 else 'expected' if s > -20 else 'partly'] += 1
    if s <= -50:
        missed[cause(r)] += 1
print('| Cause | Decisive large cuts | Of which large misses (<= -50) |\n|---|---:|---:|')
for k in sorted(seen, key=lambda k: -seen[k]):
    print(f'| {k} | {seen[k]} | {missed[k]} |')
print(f"\nExpected (surprise above -20): {missed['expected']}; partly (-50 to -20): {missed['partly']}")

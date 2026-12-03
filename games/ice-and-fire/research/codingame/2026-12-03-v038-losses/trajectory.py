"""The economy and the exchange of each side at the start of chosen game
turns, in our losses and our wins, from game files (`ice-and-fire-review
games`) and their records. Usage: python3 trajectory.py RECORDS GAMES ME
RECORDS holds the records (`ice-and-fire-review codingame --out`), GAMES the
game files' CSVs (`ice-and-fire-review games --out`), ME our nickname."""
import collections, csv, glob, json, os, sys

RECORDS, GAMES, ME = sys.argv[1:4]
TURNS = (10, 12, 14, 16, 18, 20)
COLUMNS = ('cells', 'income', 'gold', 'mines', 'towers', 'cum_neutral', 'cum_captured',
           'cum_lost', 'cum_killed_fight', 'cum_killed_cut')
SIDES = ('red', 'blue')

total = collections.defaultdict(float)
count = collections.Counter()
kept = collections.defaultdict(float)
plies = collections.Counter()
for path in sorted(glob.glob(os.path.join(GAMES, '*.csv'))):
    record = json.load(open(os.path.join(RECORDS, os.path.basename(path)[:-4] + '.json')))
    seat = next(i for i, p in enumerate(record['players']) if p['name'] == ME)
    won = record['winner'] == seat
    us, them = SIDES[seat], SIDES[1 - seat]
    rows = list(csv.DictReader(open(path)))
    first = {}
    for row in rows:
        first.setdefault(int(row['turn']), row)  # the start of the turn's first ply
    for turn in TURNS:
        if turn in first:
            count[(won, turn)] += 1
            for column in COLUMNS:
                total[(won, turn, 'us', column)] += float(first[turn][f'{us}_{column}'] or 0)
                total[(won, turn, 'them', column)] += float(first[turn][f'{them}_{column}'] or 0)
    # The share of its gold each side kept unspent in its plies of game turns 10 to 14,
    # read after the ply (a game file's row is the state at the start of a ply).
    for i, row in enumerate(rows[:-1]):
        if 10 <= int(row['turn']) <= 14:
            mover = SIDES[int(row['ply']) % 2]
            side = 'us' if mover == us else 'them'
            kept[(won, side)] += float(rows[i + 1][f'{mover}_kept_share'] or 0)
            plies[(won, side)] += 1

for won in (False, True):
    print(f"\n### {'Wins' if won else 'Losses'}\n")
    print('| Turn | Games | ' + ' | '.join(f'{c} (us / them)' for c in COLUMNS) + ' |')
    print('| ---: ' * (len(COLUMNS) + 2) + '|')
    for turn in TURNS:
        n = count[(won, turn)]
        if n:
            cells = [f"{total[(won, turn, 'us', c)] / n:.1f} / {total[(won, turn, 'them', c)] / n:.1f}"
                     for c in COLUMNS]
            print(f'| {turn} | {n} | ' + ' | '.join(cells) + ' |')
    print('\nGold kept unspent, game turns 10 to 14: '
          + ', '.join(f"{side} {kept[(won, side)] / plies[(won, side)]:.0f}%"
                      for side in ('us', 'them') if plies[(won, side)]))

"""Reads the CSV files of redlost.rs: our units alive after our plies of game turns
7 to 11 as red, and what the enemy's next ply did to them, losses against wins.
Usage: python3 redlost.py CSV..."""
import csv,sys,collections
rows=[r for p in sys.argv[1:] for r in csv.DictReader(open(p)) if r['fate']!='ended']
games={(r['game'],r['won']) for r in rows}
nw=collections.Counter(w for _,w in games)
print(f"games: {nw['0']} losses, {nw['1']} wins; unit-plies {len(rows)}")
def rate(sel):
    out=[]
    for w in ('0','1'):
        s=[r for r in rows if r['won']==w and sel(r)]
        lost=sum(r['fate']!='kept' for r in s)
        out.append(f"{lost}/{len(s)} = {100*lost/max(1,len(s)):.1f}%  ({lost/nw[w]:.2f} a game)")
    return ' | '.join(out)
print('\n| units | losses: lost / alive | wins |\n|---|---|---|')
print('| all |',rate(lambda r:True),'|')
for t in range(7,12): print(f'| after our ply of turn {t} |',rate(lambda r,t=t:int(r['turn'])==t),'|')
for name,f in [('trained in this ply',lambda r:r['new']=='1'),('trained earlier, stepped this ply',lambda r:r['new']=='0' and r['moved']=='1'),('trained earlier, stayed',lambda r:r['new']=='0' and r['moved']=='0'),
               ('next to enemy land',lambda r:r['front']=='1'),('1-2 steps from enemy active land',lambda r:r['front']=='0' and int(r['enemy'])<=2),('3+ steps',lambda r:int(r['enemy'])>=3),
               ('on a joint of our land',lambda r:r['joint']=='1'),('not on a joint',lambda r:r['joint']=='0')]:
    print(f'| {name} |',rate(f),'|')
# how they were lost
c=collections.Counter((r['won'],r['fate']) for r in rows if r['fate']!='kept')
print('\nlost by fate:',dict(c))
# cut-off units: were they on a joint / were they new
for w in ('0','1'):
    cut=[r for r in rows if r['won']==w and r['fate']=='cut']
    print(f"won={w}: cut-off units {len(cut)}: new {sum(r['new']=='1' for r in cut)}, stepped {sum(r['new']=='0' and r['moved']=='1' for r in cut)}, stayed {sum(r['new']=='0' and r['moved']=='0' for r in cut)}; front {sum(r['front']=='1' for r in cut)}; enemy steps median {sorted(int(r['enemy']) for r in cut)[len(cut)//2] if cut else '-'}")
# The units trained in our ply of game turn 7 (the search's first ply), and how many
# the enemy had removed by the end of its ply of game turn 10, by their steps from the
# enemy's active land when trained.
all_rows=[r for p in sys.argv[1:] for r in csv.DictReader(open(p))]
gone={(r['game'],r['id']) for r in all_rows
      if r['trained']=='7' and r['fate'] in ('taken','cut') and int(r['turn'])<=10}
print('\n| trained at game turn 7 | losses: lost by turn 10 / trained | wins |\n|---|---|---|')
for name,sel in (('all',lambda r:True),('0-2 steps from enemy land',lambda r:int(r['enemy'])<=2),
                 ('3-4 steps',lambda r:3<=int(r['enemy'])<=4),('5+ steps',lambda r:int(r['enemy'])>=5)):
    cells=[]
    for w in ('0','1'):
        s=[r for r in all_rows if r['turn']=='7' and r['new']=='1' and r['won']==w and sel(r)]
        l=sum((r['game'],r['id']) in gone for r in s)
        cells.append(f"{l}/{len(s)} = {100*l/max(1,len(s)):.0f}%")
    print(f'| {name} | '+' | '.join(cells)+' |')

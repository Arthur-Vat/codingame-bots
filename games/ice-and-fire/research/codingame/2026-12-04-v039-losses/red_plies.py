"""Red games only: means after our ply and after the enemy's ply of game turns 6
to 11, losses / wins. Usage as by_seat.py, groups separated by commas:
python3 red_plies.py 038r,039r"""
import csv,glob,json,os,sys,collections
groups=sys.argv[1].split(',')
AFTER_US=['red_trains','red_spent_units','red_moves','red_kept_share','red_gold','red_cells','red_level1','red_frontier_units','red_inner_units','red_hq_guard','red_exposed30','blue_can_cut','red_joints','red_frontier_joints','red_empty_joints','red_line_ends','red_room','red_frontier','red_reach','red_far_cells','blue_contact','red_towers','red_can_cut']
AFTER_THEM=['blue_trains','blue_spent_units','blue_moves','blue_captured','red_units_lost','blue_cum_killed_cut','blue_cum_killed_fight','blue_cells','blue_level1','blue_level2','blue_gold']
acc=collections.defaultdict(float); n=collections.Counter()
for grp in groups:
    for path in sorted(glob.glob(f'gf{grp}/*.csv')):
        rec=json.load(open(f'rec{grp}/'+os.path.basename(path)[:-4]+'.json'))
        seat=next(i for i,p in enumerate(rec['players']) if p['name']=='Tarleya')
        if seat!=0: continue
        won=rec['winner']==seat
        rows=list(csv.DictReader(open(path)))
        for r in rows:
            t=int(r['turn']); p=int(r['ply'])
            if not 5<=t<=12: continue
            if p%2==1:   # start of blue's ply: after our ply of turn t
                n[(won,t,'us')]+=1
                for c in AFTER_US: acc[(won,t,'us',c)]+=float(r[c] or 0)
            else:        # start of red's ply of turn t: after the enemy's ply of turn t-1
                n[(won,t-1,'them')]+=1
                for c in AFTER_THEM: acc[(won,t-1,'them',c)]+=float(r[c] or 0)
T=range(6,12)
for side,cols,label in (('us',AFTER_US,'after our ply of game turn t'),('them',AFTER_THEM,"after the enemy's ply of game turn t")):
    print(f'\n### {label}: losses / wins')
    print('| metric | '+' | '.join(f't{t}' for t in T)+' |')
    print('| n | '+' | '.join(f"{n[(False,t,side)]}/{n[(True,t,side)]}" for t in T)+' |')
    for c in cols:
        print(f'| {c} | '+' | '.join(f"{acc[(False,t,side,c)]/max(1,n[(False,t,side)]):.1f} / {acc[(True,t,side,c)]/max(1,n[(True,t,side)]):.1f}" for t in T)+' |')

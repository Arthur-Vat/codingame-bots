"""Loads every CodinGame game against zasmu (records in rec/, game files in
gf/, the data directory given): per side and ply, the metrics at the start
of its ply and what it sent then; pickled to rows.pkl."""
import csv,json,glob,os,pickle,sys
W=os.path.dirname(os.path.abspath(__file__)); C=sys.argv[1]
idx={}
for l in open(C+'/index.jsonl'):
    d=json.loads(l); idx[str(d['game_id'])]=d
F=['gold','income','upkeep','cells','units','mines','towers','free_spots','hq_gap','exposed30','can_cut','max_cut','voronoi','material','level1','level2','level3']
rows=[]
for sp in glob.glob(W+'/gf/*.summary.json'):
    s=json.load(open(sp)); gid=os.path.basename(sp).split('.')[0]; d=idx[gid]
    rec=json.load(open(f'{W}/rec/{gid}.json')); names=[p['name'] for p in rec['players']]
    w=rec['winner']; turns=rec['turns']
    for r in csv.DictReader(open(sp.replace('.summary.json','.csv'))):
        ply=int(r['ply']); seat=0 if r['to_act']=='red' else 1; col=r['to_act']; op='blue' if col=='red' else 'red'
        if ply>=len(turns): continue
        cmd=turns[ply][0]['lines'][0] if turns[ply][0]['lines'] else ''
        name=names[seat]
        grp='zasmu' if name=='zasmu' else (d.get('release') or 'us') if name=='Tarleya' else 'other'
        x={'game':gid,'kind':d['kind'],'release':d.get('release'),'turn':int(r['turn']),'ply':ply,'seat':seat,'grp':grp,'won':w==seat,
           'mine_cmds':[c for c in cmd.split(';') if c.startswith('BUILD MINE')],
           'trains':[int(c.split()[1]) for c in cmd.split(';') if c.startswith('TRAIN')],
           'towers_built':sum(c.startswith('BUILD TOWER') for c in cmd.split(';'))}
        for k in F:
            x[k]=float(r[f'{col}_{k}']); x['op_'+k]=float(r[f'{op}_{k}'])
        rows.append(x)
pickle.dump(rows,open(W+'/rows.pkl','wb')); print(len(rows))

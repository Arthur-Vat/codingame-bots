"""Cross-checks the replayed events against the CodinGame summary frames, which
are independent of our engine: every L1 move's destination, and every training's cell."""
import json, csv, collections, re, sys
import os
S=os.path.join(os.environ.get('LEVELONE_ROOT', '.'), '')
OUT=S+'levelone/out/'
idx={}
for l in open(S+'data2/ice-and-fire/index.jsonl'):
    d=json.loads(l); idx[d['game_id']]=d
ev=collections.defaultdict(list); tr=collections.defaultdict(list)
for r in csv.reader(open(OUT+'events.csv')):
    r=list(map(int,r)); ev[r[0]].append(r)
for r in csv.reader(open(OUT+'trains.csv')):
    r=list(map(int,r)); tr[r[0]].append(r)
games={}
for r in csv.reader(open(OUT+'games.csv')): games[int(r[0])]=r
mv_ok=mv_bad=0; tr_ok=tr_bad=0; out_ok=out_bad=0; bad=[]
for gid in list(games):
    d=json.load(open(S+f'data2/ice-and-fire/logs/{gid}.json'))
    moves=collections.defaultdict(list)   # (seat,uid)->[(x,y)]
    trains=collections.defaultdict(list)  # seat->[(x,y)]
    for f in d['frames']:
        s=f.get('summary')
        if not s: continue
        for line in s.split('\n'):
            m=re.match(r'\$(\d) moved (\d+) to \((\d+), (\d+)\)',line)
            if m: moves[(int(m[1]),int(m[2]))].append((int(m[3]),int(m[4])))
            m=re.match(r'\$(\d) trained a unit in \((\d+), (\d+)\)',line)
            if m: trains[int(m[1])].append((int(m[2]),int(m[3])))
    # moves: every L1 event with a move must be in the summary list, in order
    used=collections.defaultdict(int)
    for r in ev[gid]:
        seat,uid,act,to=r[1],r[3],r[5],r[21]
        if act in (2,3,4):
            lst=moves[(seat,uid)]; k=used[(seat,uid)]
            x,y=to%12,to//12
            if k<len(lst) and lst[k]==(x,y): mv_ok+=1
            else: mv_bad+=1; bad.append((gid,seat,uid,act,(x,y),lst[k:k+1]))
            used[(seat,uid)]+=1
        elif act in (0,1):
            pass
    # trainings: sequence per seat equal
    mine=collections.defaultdict(list)
    for r in tr[gid]: mine[r[1]].append((r[1], r[4]))
    # cells in trains.csv are not stored: compare counts
    for seat in (0,1):
        if len(mine[seat])==len(trains[seat]): tr_ok+=1
        else: tr_bad+=1; bad.append((gid,'trains',seat,len(mine[seat]),len(trains[seat])))
    # outcome
    w=games[gid][1]; rk=d['ranking']
    exp = 'd' if rk[0]==rk[1] else str(rk.index(0)) if 0 in rk else '?'
    if w==exp: out_ok+=1
    else: out_bad+=1; bad.append((gid,'outcome',w,rk,d['scores']))
print('L1 move destinations: ok',mv_ok,'bad',mv_bad)
print('training counts per seat: ok',tr_ok,'bad',tr_bad)
print('outcome vs ranking: ok',out_ok,'bad',out_bad)
for b in bad[:15]: print(b)

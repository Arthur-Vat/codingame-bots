"""From an --all-plies bank and the records: the positions of our plies before
the opponent's first large cut (and, as a control, all our other middle-game
plies), with `played` and `reply` lines for the plan bot's `surprise`."""
import json,sys,os,glob
bank,rdir,gdir,out=sys.argv[1:5]
cutply={}
for sp in glob.glob(gdir+'/*.summary.json'):
    s=json.load(open(sp)); me=s['players'].index('v038')
    m=[x for x in s['moments'] if x['favours']!=me and x['kind']=='large cut']
    cutply[s['name']]=(me,int(m[0]['ply']) if m else None)
blocks=open(bank).read().split('position ')[1:]
o=open(out,'w'); n=0
for b in blocks:
    head=b.split('\n',1)[0].split(); name,ply,turn=head[0],int(head[1]),int(head[2])
    me,cp=cutply.get(name,(None,None))
    if cp is None or ply!=cp-1: continue
    rec=json.load(open(os.path.join(rdir,name+'.json'))); t=rec['turns']
    played=t[ply][0]['lines'][0]; reply=t[ply+1][0]['lines'][0]
    body=b.rsplit('end\n',1)[0]
    o.write('position '+body+f'played {played}\nreply {reply}\nend\n'); n+=1
print(n,'positions')

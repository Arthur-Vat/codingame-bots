"""From an --all-plies bank and the records: every ply of v038 from game
turn 6 with `played` and `reply` lines, for the plan bot's `surprise`."""
import json,sys,os
bank,rdir,out=sys.argv[1:4]
o=open(out,'w'); n=0
for b in open(bank).read().split('position ')[1:]:
    head=b.split('\n',1)[0].split(); name,ply,turn=head[0],int(head[1]),int(head[2])
    rec=json.load(open(os.path.join(rdir,name+'.json'))); me=[x['name'] for x in rec['players']].index('v038'); t=rec['turns']
    if t[ply][0]['seat']!=me or turn<6 or ply+1>=len(t): continue
    body=b.rsplit('end\n',1)[0]
    o.write('position '+body+f"played {t[ply][0]['lines'][0]}\nreply {t[ply+1][0]['lines'][0]}\nend\n"); n+=1
print(n)

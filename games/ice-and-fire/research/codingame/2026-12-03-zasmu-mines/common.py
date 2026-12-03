"""The rows of load.py, grouped: zasmu, v037, and v034 to v036 together."""
import pickle,collections,statistics as st
R=pickle.load(open('rows.pkl','rb'))
def grp(x):
    if x['grp']=='zasmu': return 'zasmu'
    r=x['grp']
    if r in ('ice-and-fire-v037',): return 'v037'
    if r in ('ice-and-fire-v034','ice-and-fire-v035','ice-and-fire-v036'): return 'v034-36'
    return None
G=('zasmu','v037','v034-36')
rows=[dict(x,g=grp(x)) for x in R if grp(x)]
SEAT=['red','blue']
def mean(v): return sum(v)/len(v) if v else float('nan')

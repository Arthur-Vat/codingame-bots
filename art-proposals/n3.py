import compose as c
for t in ('metro','facade','affiche'):
    open(f'svg/{t}-board.svg','w').write(c.board(t,t,mirror=t=='affiche')); open(f'svg/{t}-row.svg','w').write(c.row(t,t))

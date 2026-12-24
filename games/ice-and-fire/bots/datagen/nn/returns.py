"""Writes in `left` of each position played the blend of what follows it.

Usage: returns.py FILE LAMBDA (in place)
For the side to act, 1 to 65535: a chance of winning. From the last position of
a game backwards, G(i) = (1 - LAMBDA) V(i + 1) + LAMBDA G(i + 1), G(last) the
result, V(i) the chance the search's score gives (train.odds). 0: no value.
"""
import sys, os
import numpy as np
import train as T

def main():
    lam = float(sys.argv[2]); n = os.path.getsize(sys.argv[1]) // T.DT.itemsize
    a = np.memmap(sys.argv[1], T.DT, 'r+', shape=(n,)); L = 2_000_000
    for at in range(0, n, L):
        r = a[at:at + L]; r['left'] = 0
        ix = np.flatnonzero((r['fl'] & 8) == 0); q = r[ix]; m = len(q)
        turn = np.clip(q['turn'].astype(int) - 6, 0, 8); blue = np.where(q['seat'] == 1, 1., -1.)
        z = T.KT[turn] * np.clip(q['score'], -900, 900) / 100. + T.BT[turn] + T.CT[turn] * blue
        z = np.where(q['fl'] & 1, 6., np.where(q['fl'] & 2, -6., z)); v = 1 / (1 + np.exp(-z)); v = np.where(blue > 0, 1 - v, v)
        known = (q['fl'] & 7) != 0; won = np.where(blue > 0, -q['res'], q['res']).astype(float) / 2 + .5
        last = np.append(q['game'][1:] != q['game'][:-1], True); g = np.empty(m)
        # Backwards, all games at once: the distance to the end of its game.
        end = np.flatnonzero(last)[np.searchsorted(np.flatnonzero(last), np.arange(m))]; back = end - np.arange(m)
        g[back == 0] = won[back == 0]
        for d in range(1, int(back.max()) + 1):
            i = np.flatnonzero(back == d); j = i + 1
            g[i] = np.where(known[j], (1 - lam) * v[j] + lam * g[j], g[j])
        mine = np.where(blue > 0, 1 - g, g); left = np.zeros(m, np.uint16); ok = q['res'] != 0
        left[ok] = np.clip(np.round(mine[ok] * 65535), 1, 65535); r['left'][ix] = left
    a.flush(); print(sys.argv[1], n)

if __name__ == '__main__': main()

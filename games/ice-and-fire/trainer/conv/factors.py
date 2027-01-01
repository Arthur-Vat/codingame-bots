"""factors.py KNOBS.rs FILE.csv [A B]: what each setting of a study `factors` is worth in Elo over the first of its values, all fitted together (a logistic fit of red's result on both sides' settings); with A and B, each pair of values of these two over the first of both. FILE is study/RUN/factors.csv of the branch claude/study/RUN"""
import re, sys, math
import numpy as np
text = open(sys.argv[1]).read(); ALL = [(n, [int(v) for v in vs.split(',')]) for n, vs in re.findall(r'\("(\w+)", &\[([^\]]+)\]\)', text)]
rows = [l.strip().split(',') for l in open(sys.argv[2])][1:]; rows = [r for r in rows if len(r) == 8]  # shard, game, red, turn, times, settings
levels = lambda k: np.array([[ord(c) - 97 for c in r[k]] for r in rows]); A, B = levels(6), levels(7); y = np.array([(float(r[2]) + 1) / 2 for r in rows])
assert A.shape[1] == len(ALL), (A.shape, len(ALL)); E = 400 / math.log(10); names = [n for n, _ in ALL]
def fit(columns):
    Z = np.stack([np.ones(len(y))] + [f(A) * 1. - f(B) for _, f in columns], 1); w = np.zeros(Z.shape[1])
    for _ in range(25): p = 1 / (1 + np.exp(-Z @ w)); H = Z.T @ (Z * (p * (1 - p))[:, None]) + 1e-6 * np.eye(len(w)); w -= np.linalg.solve(H, Z.T @ (p - y))
    s = 1.96 * np.sqrt(np.diag(np.linalg.inv(H))); return [(n, E * w[i + 1], E * s[i + 1]) for i, (n, _) in enumerate(columns)]
one = lambda i, l: (f'{names[i]} {ALL[i][1][l]}', lambda S: S[:, i] == l)
print(len(rows), 'games; red', round(y.mean(), 3)); pair = [names.index(a) for a in sys.argv[3:5]]
cols = [one(i, l) for i, (_, v) in enumerate(ALL) if i not in pair for l in range(1, len(v))]
if pair:
    p, q = pair; cols = [(f'{names[p]} {a}, {names[q]} {b}', lambda S, i=i, j=j: (S[:, p] == i) & (S[:, q] == j)) for i, a in enumerate(ALL[p][1]) for j, b in enumerate(ALL[q][1]) if i or j] + cols
for n, e, s in fit(cols): print(f'{n}: {e:+.1f} ± {s:.1f}')

#!/usr/bin/env python3
"""Fits the plan bot's evaluation weights to the deep teacher's ranking of
its candidate plans (E155, the ranking target).

Standard library and numpy only. The input is the CSV of the `teacher`
study run with `--rows candidates` (scripts/study.sh): one row for each
candidate plan of the teacher's deep step, with its final score in today's
search (`score`), its deep score (`deep`), whether it is today's choice
(`today`) or the teacher's (`teacher`), and the 17 terms of its worst leaf
before their weights, from the root's seat.

  rank_fit.py --rows candidates.csv --base-weights 82,110,... [--k 0.02]
              [--margin 20] [--test-rows FILE]

Model: under weights w (multiples of the bot's), a candidate's score moves
by what its worst leaf's evaluation moves:

  s(w) = score + sum_i (w_i - 1) * base_i / 100 * term_i

an approximation: the worst leaf is the one found under the bot's weights,
and new weights could make another leaf the worst, or change the plans
found at all. Within each position, every pair of candidates whose deep
scores differ by at least --margin points is a pair to rank: the loss is
log(1 + exp(-k * (s_better - s_worse))), each position weighing the same,
plus a pull lam * sum (w_i - 1)^2 towards the bot's weights. Positions of
game turn 7 and later with two candidates or more, not all of the same deep
score. Games are split 80/20
into train and held-out with a fixed seed; lam is chosen on the held-out
games' top-1 agreement, the share of positions where the candidate ranked
first has the teacher's deep score (candidates often tie: plans that differ
in a move that changes nothing).

Prints a Markdown report: the pairs kept, pairwise accuracy and top-1
agreement of the bot's weights and of each fit, held-out and on the test
rows, and the fitted weights with the weights 25%, 50% and 100% of the way.
"""

import argparse
import csv
import random
import sys
from collections import OrderedDict

import numpy as np

NAMES = ["gold", "income", "cells", "units", "towers", "pressure", "standing",
         "debt", "shape", "strong", "idle", "threatened", "mines", "wall",
         "goal", "voronoi", "flank"]
FROM_TURN = 7
SEED = 155
LAMBDAS = [0.0, 1e-4, 1e-3, 3e-3, 1e-2, 3e-2, 1e-1]
STEPS = 2000


def load(path, base):
    """The positions kept: a list of (game, x, score, deep, teacher index)."""
    roots = OrderedDict()
    with open(path) as f:
        for row in csv.DictReader(f):
            if int(row["turn"]) < FROM_TURN:
                continue
            key = (row["name"], row["ply"])
            roots.setdefault(key, []).append(row)
    out, left = [], {"one candidate": 0, "no teacher": 0, "all alike": 0, "kept": 0}
    for (name, _), rows in roots.items():
        if len(rows) < 2:
            left["one candidate"] += 1
            continue
        teach = [i for i, r in enumerate(rows) if r["teacher"] == "1"]
        if len(teach) != 1:
            left["no teacher"] += 1
            continue
        if len({r["deep"] for r in rows}) == 1:
            left["all alike"] += 1
            continue
        x = np.array([[int(r[n]) * b / 100.0 for n, b in zip(NAMES, base)] for r in rows])
        score = np.array([float(r["score"]) for r in rows])
        deep = np.array([float(r["deep"]) for r in rows])
        today = [i for i, r in enumerate(rows) if r["today"] == "1"]
        # The record's name less its last part, the seat swap.
        game = name.rsplit("-", 1)[0]
        out.append((game, x, score, deep, teach[0], today[0] if today else -1))
        left["kept"] += 1
    return out, left


def pairs_of(roots, margin):
    """dx, ds and the weight of each pair, better minus worse."""
    dx, ds, wt = [], [], []
    for _, x, score, deep, _, _ in roots:
        n = len(deep)
        idx = [(a, b) for a in range(n) for b in range(n) if deep[a] - deep[b] >= margin]
        if not idx:
            continue
        for a, b in idx:
            dx.append(x[a] - x[b])
            ds.append(score[a] - score[b])
            wt.append(1.0 / len(idx))
    if not dx:
        return np.zeros((0, len(NAMES))), np.zeros(0), np.zeros(0)
    return np.array(dx), np.clip(np.array(ds), -1e5, 1e5), np.array(wt)


def fit(dx, ds, wt, k, lam):
    """u = w - 1 minimising the weighted pairwise logistic loss, by Adam."""
    n = dx.shape[1]
    u = np.zeros(n)
    m, v = np.zeros(n), np.zeros(n)
    rate, beta1, beta2 = 0.01, 0.9, 0.999
    total = wt.sum()
    for step in range(1, STEPS + 1):
        margin = k * (ds + dx @ u)
        # d/dm log(1 + e^-m) = -1 / (1 + e^m)
        g = -wt / (1.0 + np.exp(np.clip(margin, -50, 50))) * k / total
        grad = dx.T @ g + 2.0 * lam * u
        m = beta1 * m + (1 - beta1) * grad
        v = beta2 * v + (1 - beta2) * grad * grad
        u -= rate * (m / (1 - beta1**step)) / (np.sqrt(v / (1 - beta2**step)) + 1e-12)
    return u


def measure(roots, u, margin):
    """Pairwise accuracy (ties count half) and top-1 agreement with the teacher."""
    right = count = 0.0
    top = 0
    for _, x, score, deep, teach, _ in roots:
        s = score + x @ u
        n = len(deep)
        for a in range(n):
            for b in range(n):
                if deep[a] - deep[b] >= margin:
                    count += 1
                    right += 1.0 if s[a] > s[b] else 0.5 if s[a] == s[b] else 0.0
        # Ties for first go to the lowest index. Candidates often tie (plans
        # that differ in a move that changes nothing): any candidate with the
        # teacher's deep score agrees with it.
        top += int(deep[int(np.argmax(s))] == deep[teach])
    return right / max(count, 1), top / max(len(roots), 1)


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--rows", required=True)
    ap.add_argument("--base-weights", required=True)
    ap.add_argument("--k", type=float, default=0.02)
    ap.add_argument("--margin", type=float, default=20.0)
    ap.add_argument("--test-rows")
    args = ap.parse_args()
    base = [int(v) for v in args.base_weights.split(",")]
    if len(base) != len(NAMES):
        sys.exit(f"--base-weights needs {len(NAMES)} values")
    roots, left = load(args.rows, base)
    if left["kept"] < 50:
        sys.exit(f"too few positions: {left}")
    names = sorted({r[0] for r in roots})
    random.Random(SEED).shuffle(names)
    held_games = set(names[: max(1, len(names) // 5)])
    train = [r for r in roots if r[0] not in held_games]
    held = [r for r in roots if r[0] in held_games]
    test = None
    if args.test_rows:
        test, tleft = load(args.test_rows, base)

    k, margin = args.k, args.margin
    dx, ds, wt = pairs_of(train, margin)
    print("# E155: the evaluation's weights fitted to the teacher's ranking\n")
    print(f"Positions: {left}; games {len(names)}; train {len(train)} positions "
          f"({len(ds)} pairs at margin {margin:g}), held-out {len(held)}. k = {k}.")
    if test is not None:
        print(f"Test positions ({args.test_rows.rsplit('/', 1)[-1]}): {tleft}.")
    # How often today's choice is the teacher's, and the candidates' count.
    same = np.mean([r[5] >= 0 and r[3][r[5]] == r[3][r[4]] for r in roots])
    print(f"Today's choice has the teacher's deep score in {100 * same:.1f}% of the positions; "
          f"{np.mean([len(r[3]) for r in roots]):.1f} candidates a position.\n")

    head = " Test pairs | Test top-1 |" if test is not None else ""
    print(f"| Weights | Held-out pairs | Held-out top-1 |{head}")
    print("|---|---|---|" + ("---|---|" if test is not None else ""))

    def row(label, u):
        hp, ht = measure(held, u, margin)
        line = f"| {label} | {100 * hp:.1f}% | {100 * ht:.1f}% |"
        if test is not None:
            tp, tt = measure(test, u, margin)
            line += f" {100 * tp:.1f}% | {100 * tt:.1f}% |"
        print(line)
        return ht

    zero = np.zeros(len(NAMES))
    row("The bot's", zero)
    results = []
    for lam in LAMBDAS:
        u = fit(dx, ds, wt, k, lam)
        results.append((row(f"Fit, pull {lam:g}", u), lam, u))
    best, lam, _ = max(results, key=lambda r: (r[0], r[1]))
    adx, ads, awt = pairs_of(roots, margin)
    u = fit(adx, ads, awt, k, lam)
    print(f"\nChosen pull: {lam:g} (held-out top-1 {100 * best:.1f}%), fitted again on every position.")
    if test is not None:
        tp, tt = measure(test, u, margin)
        bp, bt = measure(test, zero, margin)
        print(f"On the test positions: pairs {100 * tp:.1f}% (bot's {100 * bp:.1f}%), "
              f"top-1 {100 * tt:.1f}% (bot's {100 * bt:.1f}%).")
    print()
    w = 1.0 + u
    print("| Term | Bot | w | 25% | 50% | 100% |")
    print("|---|---|---|---|---|---|")
    ways = {s: [round(bw * (1 + s * (wi - 1))) for bw, wi in zip(base, w)] for s in (0.25, 0.5, 1.0)}
    for i, name in enumerate(NAMES):
        print(f"| {name} | {base[i]} | {w[i]:.2f} | {ways[0.25][i]} | {ways[0.5][i]} | {ways[1.0][i]} |")
    print()
    for s in (0.25, 0.5, 1.0):
        print(f"- {int(s * 100)}%: `[{', '.join(str(v) for v in ways[s])}]`")


if __name__ == "__main__":
    main()

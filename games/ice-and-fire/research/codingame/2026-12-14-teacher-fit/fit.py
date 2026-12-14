#!/usr/bin/env python3
"""Fits the plan bot's evaluation weights to the deep teacher's values (E155).

Standard library and numpy only. The input is the CSV of the `teacher`
study (scripts/study.sh), one row a position, made by the plan bot's
analysis mode `teacher`: the evaluation, its 17 terms before their weights,
the part no weight touches (`fixed`), and the teacher's value (`deep`), all
from the side to act.

  fit.py --rows teacher.csv --base-weights 82,110,... [--k 0.02] [--test-rows FILE]

With --test-rows, a second file of rows (E155: positions of our CodinGame
games, labelled the same way) is never fitted on: each model's loss on it is
reported in a column of its own, to see whether a fit on positions of games
between our releases holds against other opponents.

Model: the evaluation with each term's weight multiplied by w_i, plus a
constant b (which the bot does not need: the search only compares values
of positions alike), predicts the teacher's value:

  pred = b + fixed + sum_i w_i * base_i / 100 * term_i

The loss compares win chances, so that won or lost positions do not
outweigh the rest: mean (sigmoid(k * pred) - sigmoid(k * deep))^2, plus a
pull lam * sum (w_i - 1)^2 towards the bot's weights; k defaults to 0.02,
about the log-odds of 100 points of value in self-play (the dynamic-depth
study, M-B). Positions of game turn 7 and later, without the `-WIN / 2`
threat, whose teacher's and today's values are under 250,000 in size, with
a deep step. Games are split 80/20 into train and held-out with a fixed seed
(a position's game is its name); lam is chosen on the held-out games.

Prints a Markdown report: the rows kept, the held-out loss of the bot's
weights and of the fit (and of today's search value, the bot's own one-turn
search, as a yardstick of what a search adds), and the fitted weights in the
bot's terms with the weights 25%, 50% and 100% of the way to them.
"""

import argparse
import csv
import random
import sys

import numpy as np

NAMES = ["gold", "income", "cells", "units", "towers", "pressure", "standing",
         "debt", "shape", "strong", "idle", "threatened", "mines", "wall",
         "goal", "voronoi", "flank"]
FROM_TURN = 7
SEED = 155
BIG = 250_000
LAMBDAS = [0.0, 1e-5, 3e-5, 1e-4, 3e-4, 1e-3, 3e-3, 1e-2]
STEPS = 3000


def sigmoid(x):
    return 1.0 / (1.0 + np.exp(-np.clip(x, -50, 50)))


def load(path, base):
    """The rows kept, as arrays: game, X (terms at the bot's weights), fixed,
    eval, deep, today; and what was left out."""
    games, xs, fixed, evals, deep, today = [], [], [], [], [], []
    left = {"early": 0, "threat": 0, "decided": 0, "no deep step": 0, "kept": 0}
    with open(path) as f:
        for row in csv.DictReader(f):
            if int(row["turn"]) < FROM_TURN:
                left["early"] += 1
                continue
            if row["threat"] == "1":
                left["threat"] += 1
                continue
            d, t = int(row["deep"]), int(row["today"])
            if abs(d) >= BIG or abs(t) >= BIG:
                left["decided"] += 1
                continue
            if row["candidates"] == "0":
                left["no deep step"] += 1
                continue
            # The record's name less its last part, the seat swap: the two
            # games of a pair are kept together.
            games.append(row["name"])
            xs.append([int(row[n]) * b / 100.0 for n, b in zip(NAMES, base)])
            fixed.append(int(row["fixed"]))
            evals.append(int(row["eval"]))
            deep.append(d)
            today.append(t)
            left["kept"] += 1
    return (games, np.array(xs), np.array(fixed, float), np.array(evals, float),
            np.array(deep, float), np.array(today, float), left)


def split(games):
    """Train and held-out masks, by game, 80/20."""
    names = sorted(set(games))
    random.Random(SEED).shuffle(names)
    held = set(names[: max(1, len(names) // 5)])
    mask = np.array([g in held for g in games])
    return ~mask, mask


def loss(w, b, x, fixed, y, k):
    pred = b + fixed + x @ w
    return float(np.mean((sigmoid(k * pred) - sigmoid(k * y)) ** 2))


def fit(x, fixed, y, k, lam, w0=None):
    """w and b minimising the loss with the pull lam, by Adam from w = 1."""
    n = x.shape[1]
    w = np.ones(n) if w0 is None else w0.copy()
    b = 0.0
    target = sigmoid(k * y)
    m, v = np.zeros(n + 1), np.zeros(n + 1)
    rate, beta1, beta2 = 0.01, 0.9, 0.999
    for step in range(1, STEPS + 1):
        pred = b + fixed + x @ w
        s = sigmoid(k * pred)
        # d/dpred of (s - target)^2 is 2 (s - target) s (1 - s) k.
        g = 2.0 * (s - target) * s * (1.0 - s) * k / len(y)
        grad = np.concatenate([x.T @ g + 2.0 * lam * (w - 1.0), [g.sum()]])
        m = beta1 * m + (1 - beta1) * grad
        v = beta2 * v + (1 - beta2) * grad * grad
        upd = rate * (m / (1 - beta1**step)) / (np.sqrt(v / (1 - beta2**step)) + 1e-12)
        w -= upd[:n]
        # Adam's steps are about `rate` whatever the gradient's size: b, in
        # points, takes steps 50 times larger.
        b -= upd[n] * 50.0
    return w, b


def fit_bias(fixed, x, y, k):
    """The best constant b for the bot's weights."""
    _, b = fit(np.zeros((len(y), 0)), fixed + x.sum(axis=1), y, k, 0.0)
    return b


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--rows", required=True)
    ap.add_argument("--base-weights", required=True)
    ap.add_argument("--k", type=float, default=0.02)
    ap.add_argument("--test-rows")
    args = ap.parse_args()
    base = [int(v) for v in args.base_weights.split(",")]
    if len(base) != len(NAMES):
        sys.exit(f"--base-weights needs {len(NAMES)} values")
    games, x, fixed, evals, deep, today, left = load(args.rows, base)
    if left["kept"] < 50:
        sys.exit(f"too few rows: {left}")
    train, held = split(games)
    k = args.k

    print("# E155: the evaluation's weights fitted to the teacher's values\n")
    print(f"Rows: {left}. Games: {len(set(games))}; train {int(train.sum())} rows, "
          f"held-out {int(held.sum())}. k = {k}.\n")
    # The bot's evaluation is rebuilt from its terms; a check of the reading.
    rebuilt = fixed + x.sum(axis=1)
    off = np.abs(rebuilt - evals)
    print(f"The terms rebuild the evaluation within {off.max():.0f} points "
          f"(median {np.median(off):.1f}; the weights round down in the bot).\n")

    test = None
    if args.test_rows:
        _, tx, tfixed, tevals, tdeep, ttoday, tleft = load(args.test_rows, base)
        test = (tx, tfixed, tdeep, ttoday)
        print(f"Test rows ({args.test_rows.rsplit('/', 1)[-1]}): {tleft}.\n")

    def on_test(w, b):
        if test is None:
            return ""
        tx, tfixed, tdeep, _ = test
        return f" {loss(w, b, tx, tfixed, tdeep, k):.5f} |"

    b0 = fit_bias(fixed[train], x[train], deep[train], k)
    base_loss = loss(np.ones(len(NAMES)), b0, x[held], fixed[held], deep[held], k)
    b_today = fit_bias(today[train], np.zeros((int(train.sum()), 0)), deep[train], k)
    today_loss = loss(np.zeros(0), b_today, np.zeros((int(held.sum()), 0)), today[held], deep[held], k)
    corr = np.corrcoef(evals, deep)[0, 1]
    corr_today = np.corrcoef(today, deep)[0, 1]

    head = " Test loss |" if test is not None else ""
    print(f"| Model | Held-out loss |{head} |")
    print("|---|---|" + ("---|" if test is not None else "") + "---|")
    test_today = ""
    if test is not None:
        tx, _, tdeep, ttoday = test
        test_today = f" {loss(np.zeros(0), b_today, np.zeros((len(tdeep), 0)), ttoday, tdeep, k):.5f} |"
    print(f"| The bot's weights, best constant | {base_loss:.5f} |{on_test(np.ones(len(NAMES)), b0)} "
          f"correlation with the teacher {corr:.3f} |")
    print(f"| Today's search value, best constant | {today_loss:.5f} |{test_today} correlation {corr_today:.3f} |")
    results = []
    for lam in LAMBDAS:
        w, b = fit(x[train], fixed[train], deep[train], k, lam)
        hl = loss(w, b, x[held], fixed[held], deep[held], k)
        results.append((hl, lam, w, b))
        print(f"| Fit, pull {lam:g} | {hl:.5f} |{on_test(w, b)} constant {b:.1f} |")
    hl, lam, w, b = min(results, key=lambda r: r[0])
    # The chosen pull, fitted again on every row.
    w, b = fit(x, fixed, deep, k, lam)
    print(f"\nChosen pull: {lam:g} (held-out loss {hl:.5f} against the bot's {base_loss:.5f}, "
          f"{100 * (base_loss - hl) / base_loss:.1f}% less).")
    if test is not None:
        # The weights fitted on every row, with the bot's on the test rows.
        tx, tfixed, tdeep, _ = test
        mine = loss(w, b, tx, tfixed, tdeep, k)
        bots = loss(np.ones(len(NAMES)), b0, tx, tfixed, tdeep, k)
        print(f"On the test rows, the chosen fit's loss is {mine:.5f} against the bot's {bots:.5f}, "
              f"{100 * (bots - mine) / bots:.1f}% less.")
    print()

    print("| Term | Bot | w | Fitted | 25% | 50% | 100% |")
    print("|---|---|---|---|---|---|---|")
    ways = {}
    for share in (0.25, 0.5, 1.0):
        ways[share] = [round(bw * (1 + share * (wi - 1))) for bw, wi in zip(base, w)]
    for i, name in enumerate(NAMES):
        print(f"| {name} | {base[i]} | {w[i]:.2f} | {round(base[i] * w[i])} | "
              f"{ways[0.25][i]} | {ways[0.5][i]} | {ways[1.0][i]} |")
    print()
    for share in (0.25, 0.5, 1.0):
        print(f"- {int(share * 100)}%: `[{', '.join(str(v) for v in ways[share])}]`")


if __name__ == "__main__":
    main()

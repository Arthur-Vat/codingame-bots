#!/usr/bin/env python3
"""The offline gate of E155: does a search with other weights choose plans
the deep teacher values more than the bot's choices?

Standard library only. Inputs, on the same bank of positions and with the
same teacher settings:

- the bot's own run (`teacher`, roots or candidates rows): its choice's
  teacher value, `today_deep` (in candidates rows, the `deep` of the row
  marked `today`);
- each variant's run with `teacher --weights W1,...,W17` (roots rows): today's
  search with those weights, its choice valued by the teacher with the bot's
  weights at the leaves (`today_deep`).

  gate.py --bot bot.csv NAME=variant.csv [NAME=variant.csv ...] [--k 0.02]

For each position of game turn 7 and later in both runs, the teacher's
value of each choice is turned into a win chance, sigmoid(k * value) (k
about the log-odds of a point in self-play, M-B), so that won or lost
positions do not outweigh the rest. The report gives, for each variant, the
mean change of that win chance against the bot's choice with a 95% interval
(paired by position), the share of positions where its choice is valued
higher, the same or lower, and the mean number of leaves (the leaves come
from each search's own replies, so a search with fewer leaves has an
easier worst leaf).
"""

import argparse
import csv
import math
import statistics

FROM_TURN = 7


def chance(value, k):
    return 1.0 / (1.0 + math.exp(-max(-50.0, min(50.0, k * value))))


def bot_values(path):
    """The bot's choice's teacher value and leaves by position."""
    out = {}
    with open(path) as f:
        for r in csv.DictReader(f):
            if int(r["turn"]) < FROM_TURN:
                continue
            key = (r["name"], r["ply"])
            if "today_deep" in r:
                out[key] = (int(r["today_deep"]), int(r["leaves"]))
            elif r["today"] == "1":
                out[key] = (int(r["deep"]), None)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--bot", required=True)
    ap.add_argument("--k", type=float, default=0.02)
    ap.add_argument("variants", nargs="+", help="NAME=FILE")
    args = ap.parse_args()
    bot = bot_values(args.bot)
    print(f"The bot's choices valued: {len(bot)} positions of turn {FROM_TURN} or later.\n")
    print("| Weights | Positions | Win chance vs the bot's choice [95%] | Higher | Same | Lower | Leaves |")
    print("|---|---|---|---|---|---|---|")
    for spec in args.variants:
        name, path = spec.split("=", 1)
        diffs, higher, same, lower, leaves = [], 0, 0, 0, []
        with open(path) as f:
            for r in csv.DictReader(f):
                key = (r["name"], r["ply"])
                if key not in bot:
                    continue
                mine, theirs = int(r["today_deep"]), bot[key][0]
                diffs.append(chance(mine, args.k) - chance(theirs, args.k))
                higher += mine > theirs
                same += mine == theirs
                lower += mine < theirs
                leaves.append(int(r["leaves"]))
        n = len(diffs)
        mean = statistics.fmean(diffs)
        half = 1.96 * statistics.stdev(diffs) / math.sqrt(n)
        print(f"| {name} | {n} | {100 * mean:+.2f} pts [{100 * (mean - half):+.2f}, "
              f"{100 * (mean + half):+.2f}] | {100 * higher / n:.1f}% | {100 * same / n:.1f}% | "
              f"{100 * lower / n:.1f}% | {statistics.fmean(leaves):.1f} |")


if __name__ == "__main__":
    main()

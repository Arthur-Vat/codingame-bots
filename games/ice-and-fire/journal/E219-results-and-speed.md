---
id: E219
date: 2026-12-24
pull_request: "none yet"
parent: ice-and-fire-v047
hypothesis: "A network that learns which side won, not only what a short search scores, judges the first turns better; and a search that does the same work in less time, and does not try again what just lost, looks at more plans in its turn: together they beat `ice-and-fire-v047`."
short: "A network that also learns who won, in a search that wastes less time, beats `ice-and-fire-v047`"
change: "To write when the candidate is chosen."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
screening: none
decision: pending
cg_rank: not reported
---

## Why

The network of [E218](E218-learned-evaluation.md) learned the scores of a
search of 250 tries. In the first turns that search is itself a poor judge: it
sees two half-turns ahead, and the games are decided later. Against Yizhi1026,
who joined CodinGame's top on 2026-12-24, v047 won 7 of 24 games: level at
turn 5, 41% at turn 6 in playouts from the real positions, 26% at turn 8.
No move of either side at turns 6 to 8 was measurably better than v047's own
choice (48 games, differences of 1 to 5 points, each interval including 0),
so the loss is not one bad move that a rule could forbid.

## The search in less time

The same choices on 966 positions, at 600 and at 2,000 tries, for each step:

- the network's tables take a quarter of the memory: +9.8 [-1.3, +20.9] over
  1,600 pairs;
- first round, in the network (its loops by vectors, the first layer's updates in
  registers): 773.55 to 646.99 million instructions (-16.4%); with the tables,
  +5.0 [-6.2, +16.2] over 1,600 pairs (run 51539642150);
- second round, outside it (the cut search, the incomes, the flood): to
  597.94 million (-7.6%).

## What lost or gained nothing clear

- Twenty of the search's settings, each over 800 to 1,600 pairs: the best was
  +12.8 [+1.6, +24.1] on a base at +9.8 (runs 51501722564, 51524173492,
  51534629530). The best of twenty is expected to look good by chance.
- Other forms of the network (wider, deeper, buckets by turn, a second
  activation): no better at the same time.
- A small layer that sees each cell with its 8 neighbours, before the first
  layer: r² 0.257 against 0.259 without it, in short fits (3,000 steps on
  6.7 million positions).
  What a slow image network adds comes with its depth: r² 0.214, 0.233 and
  0.256 with 1, 2 and 4 layers (one fit each, 2,800 to 3,000 steps of 512
  positions). So it sees what spans several cells, not local shapes, which
  speaks for giving such facts as inputs.
- Targets blended with the scores of the turns that follow (weight 0.8 a turn): no
  better than the results alone at turns 6 to 9, in short fits.

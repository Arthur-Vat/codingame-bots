---
id: E149
date: 2026-12-13
pull_request: "none yet"
parent: ice-and-fire-v041
hypothesis: Not training level-1 units inside our land, far from the front with little to take nearby, saves gold for the front and beats `ice-and-fire-v041`.
change: The action generator no longer offers a level-1 training on a cell inside our land (`actions::inside`), unless a mine spot that is not ours lies within 3 steps.
release: pending
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

The owner (2026-12-13) asked about units trained inside our territory, potentially far from
the front, that cannot claim much land, leaving out the units trained on a mine spot or that
take one soon after. In 2,365 of v041's CodinGame games against zasmu (test games of the
collection, 62 exact copies left out; replayed with our engine), a training is counted as
inside when it is not on enemy land, at least 3 steps from enemy land, with at least 2 of our
cells next to it and at most 3 neutral cells within 3 steps, and its unit takes no mine spot
within its next 3 turns:

| Per game | us | zasmu |
|---|---|---|
| Such trainings, as red | 0.52 [0.49, 0.54] | 0.29 [0.17, 0.43] (58 games) |
| Such trainings, as blue | 0.38 [0.21, 0.55] (58 games) | 0.40 [0.35, 0.45] |
| Of those, units taking at most 2 cells in their life, red | 0.26 [0.24, 0.28] | 0.19 [0.09, 0.29] |
| Of those, units taking at most 2 cells in their life, blue | 0.21 [0.09, 0.36] | 0.28 [0.24, 0.33] |

All of ours are level 1, mostly between game turns 14 and 19 (quartiles 14, 16, 19). Each
costs 10 gold and 1 a turn while the cell gives 1 a turn back. Observational, so no causal
claim: some of these units later walk to the front (2.5 moves on average; 39% are killed).

## Change

`actions::inside` (E149): a level-1 training is not offered on a cell that is not the enemy's,
has at least 2 of our cells next to it, has no enemy cell within `INSIDE - 1` steps, has at most
`INSIDE_ROOM` (3) neutral cells within `INSIDE_RANGE` (3) steps, and has no mine spot that is not
ours within those steps (the cell included). Steps go over valid cells. Off in v041
(`INSIDE` 0). By construction the rule never touches a cell within 2 steps of enemy land, so
the front's trainings, the cuts and the other macro actions are unchanged (the owner asked
that the front not get weaker).

## Screening

Variants against `ice-and-fire-v041`: control (`INSIDE` 0), d3 (3), d4 (4).

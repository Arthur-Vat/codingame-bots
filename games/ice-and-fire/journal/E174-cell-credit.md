---
id: E174
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: On its own positions at game turns 8 to 12, zasmu trains onto our cells more often than our search would there (in a fifth of its turns: 1.55 such trainings against 0.34, where our search builds 0.67 towers), and our search rates those plans of zasmu's a median 38 points lower, the worst modeled reply taking the cells back. As E145's credit for the opponent's units, a credit for the opponent's cells a plan takes or cuts off, added after the worst reply, should make our search attack as zasmu does.
short: "Crediting a plan, after the worst reply, for the opponent's cells it takes or cuts off makes our search attack where zasmu does rather than build towers, and beats `ice-and-fire-v044`"
change: `CELL_CREDIT` points for each of the opponent's active cells at the start of the turn that the plan leaves not active for it, added to the plan's score at the root after the worst modeled reply; 2, 4 or 8 (a cell is worth about 8 points in the evaluation).
release: none
sprt: not run: within noise in screening
elo: pending
pairs: pending
full_time: pending
screening: "within noise in screening (cc4 about +2 over 2,400 pairs)"
decision: dropped
cg_rank: not reported
---

## Why

v044's 102 CodinGame games against zasmu, zasmu's turns at game turns 8 to 12 (510), its played plan against the plan of our search (the opening ended) on the same position:

| Turns | Count | Trainings onto our cells, zasmu / our search | Towers, zasmu / our search | Cells gained, zasmu / our search | Our cells removed, zasmu / our search | Median score gap (our search's own plan less zasmu's, by our search) |
|---|---|---|---|---|---|---|
| zasmu trains more onto our cells | 103 | 1.55 / 0.34 | 0.15 / 0.67 | 5.35 / 4.39 | 3.00 / 1.09 | 38 |
| as many | 349 | 0.32 / 0.32 | 0.45 / 0.44 | 4.46 / 4.53 | 0.97 / 1.01 | 14 |
| our search trains more | 58 | 0.52 / 1.83 | 0.57 / 0.16 | 4.57 / 5.81 | 1.90 / 4.24 | 41.5 |

At game turns 13 to 24 (875 turns) the split is alike: in 122 turns zasmu trains more onto our cells (2.18 against 0.55), with a median gap of 44.5.

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps.

| Variant | `CELL_CREDIT` |
|---|---|
| cc2 | 2 |
| cc4 | 4 |
| cc8 | 8 |

## Screening

Run [50387085649](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50387085649), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E174 | cc2 | +2.6 [-10.0, +15.2] |
| E174 | cc4 | +5.2 [-7.6, +18.1] |
| E174 | cc8 | -21.3 [-34.6, -8.0] |

Half a cell's worth of credit (4) or less makes no difference this screening can see; a full cell's worth loses. A second run screens cc4 over 1,600 pairs.

Run [50389706545](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50389706545), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E174 | cc4 (1,600 pairs) | +1.1 [-8.3, +10.4] |

cc4 over its two runs, 2,400 pairs: about +2, within noise. Crediting the opponent's cells a plan removes does not make the search stronger at any weight screened.

Dropped: no weight screened makes the search stronger. The code stays reachable on `claude/archive` (ADR 0065).

---
id: E172
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: At game turns 8 to 11 zasmu cuts off and kills our units in 24% of our turns, we its units in 11%, and our search foresaw 92% of those losses. The evaluation values a level-1 unit at about 5 points net (8.6 for its training cost at weight 86, less 3.3 for its upkeep in three times the income) and a cell at about 8 (5 for the cell, 3.3 for its income), so a unit that takes a cell and dies still scores. Units weighed more should keep them out of cuts and train more of them, as zasmu does.
change: The weight of the units' training cost in the evaluation (`WEIGHTS[3]`, 86) at 110, 130, 160 or 200.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

v044's 102 CodinGame games against zasmu, each side's turns at game turns 8 to 11 and the opponent's reply (E167's replay of the replies):

| Units lost in the opponent's turn | Us | zasmu |
|---|---|---|
| per turn at game turn 8 / 9 / 10 / 11 | 0.26 / 0.52 / 0.75 / 0.63 | 0.11 / 0.21 / 0.35 / 0.42 |
| turns 8 to 11, in all | 220 | 111 |
| of which cut off (not a cell the opponent entered) | 134 | 73 |
| of which killed by a training on them | 80 | 28 |
| of which our plan had just moved or trained there | 150 | 78 |
| foreseen by the replies our search models | 203 | 103 |
| turns with a cut-off unit | 98 of 408 (24%) | 45 of 408 (11%) |

By game turn 12 the losses account for about one unit of the 1.3 that zasmu has more (E169).

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps.

| Variant | `WEIGHTS[3]` |
|---|---|
| u110 | 110 |
| u130 | 130 |
| u160 | 160 |
| u200 | 200 |

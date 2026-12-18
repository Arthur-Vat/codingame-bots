---
id: E168
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: At game turns 9 to 12 of quiet turns (no trade), zasmu gains about one cell a turn more than we do for the same gold, by moves: its units stand next to enemy cells they can take and it keeps more level-2 and level-3 units at the front. An evaluation that counts what a unit can take at its next turn, level 1 included, or the level 2s at the front, or that rates towers lower, should place units as zasmu does and gain those cells.
change: Variants of the evaluation, each switched on alone - level-1 moves in the cells a side can take (`MOVER_LEVEL` 1, and `MARGIN_MOVER_LEVEL` 1); each unit ready to take an enemy cell by a move counts 3 or 5 (`CAPTURE_UNIT`); each level 2 at the front counts 5 or 10 (`L2_FRONT`); towers weighed 60% instead of 81% (`WEIGHTS[4]`).
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

A study of the turns of v040 to v044's CodinGame games against zasmu (1,171 games) at game turns 9 to 12, when neither side trades units:

| Per turn | Us | zasmu |
|---|---|---|
| Cells gained | 3.38 | 4.51 |
| Moves that take a cell | 2.86 | 3.70 |
| Trainings | 0.48 | 0.69 |
| Towers built | 0.65 | 0.38 |
| Level-1 units next to an enemy cell they can take | 0.19 | 0.41 |
| Level-2 units likewise | 0.14 | 0.40 |
| Level-3 units likewise | 0.03 | 0.15 |

The gold spent is the same, and so are the turns 5 to 8. The cells a side can take at its next turn already count in the evaluation (E037's threatened cells), but only by the moves of level-2 and level-3 units, and once per cell, however many units can take it.

## Variants

All against v044 (`ice-and-fire-v044`); `control` is v044's bot with E168's switches off.

| Variant | Change |
|---|---|
| control | none |
| mv1 | `MOVER_LEVEL` 1 |
| mv1m1 | `MOVER_LEVEL` 1 and `MARGIN_MOVER_LEVEL` 1 |
| cap3 | `CAPTURE_UNIT` 3 |
| cap5 | `CAPTURE_UNIT` 5 |
| f2x5 | `L2_FRONT` 5 |
| f2x10 | `L2_FRONT` 10 |
| tw60 | towers weighed 60 |

Tries a ms on 922 positions (600-try searches): 108 to 120 for every variant, the noise of the machine.

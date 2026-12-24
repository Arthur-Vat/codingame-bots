---
id: E168
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: At game turns 9 to 12 of quiet turns (no trade), zasmu gains about one cell a turn more than we do for the same gold, by moves: its units stand next to enemy cells they can take and it keeps more level-2 and level-3 units at the front. An evaluation that counts what a unit can take at its next turn, level 1 included, or the level 2s at the front, or that rates towers lower, should place units as zasmu does and gain those cells.
short: "Counting the units that can take an enemy cell at their next turn (level 1 included), or the level 2s at the front, or weighing towers less, places units as zasmu does at turns 9 to 12 and beats `ice-and-fire-v044`"
change: Variants of the evaluation, each switched on alone - level-1 moves in the cells a side can take (`MOVER_LEVEL` 1, and `MARGIN_MOVER_LEVEL` 1); each unit ready to take an enemy cell by a move counts 3 or 5 (`CAPTURE_UNIT`); each level 2 at the front counts 5 or 10 (`L2_FRONT`); towers weighed 60% instead of 81% (`WEIGHTS[4]`).
release: none
sprt: not run: no gain in screening
elo: pending
pairs: pending
full_time: pending
screening: "no gain in screening (tw60 +6.5, f2x5 −10.4, f2x10 −36.2)"
decision: dropped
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

## Screening on GitHub

Run [50355259548](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50355259548): 800 pairs a variant over 2 shards on calibrated runners, against ice-and-fire-v044, the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E168 | control | +0.9 [-5.5, +7.2] |
| E168 | mv1 | -2.6 [-17.2, +12.0] |
| E168 | mv1m1 | -6.5 [-22.1, +9.1] |
| E168 | cap3 | +0.9 [-13.5, +15.2] |
| E168 | cap5 | -2.6 [-17.8, +12.6] |
| E168 | f2x5 | -10.4 [-24.7, +3.8] |
| E168 | f2x10 | -36.2 [-51.1, -21.4] |
| E168 | tw60 | +6.5 [-7.0, +20.1] |

Counting level-1 moves or the units ready to take a cell changes nothing measurable; level 2s at the front lose, the more so the more they count; towers weighed less is within noise.

Dropped: nothing measurable gained. The code stays reachable on `claude/archive` (ADR 0065).

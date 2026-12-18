---
id: E169
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: zasmu's lead in cells at game turns 9 to 12 comes from its own turns, by moves into free land, and not from better choices on the same position - our search, in zasmu's positions, takes as many cells as zasmu does. At the start of turns 8 to 10 more of zasmu's units stand next to free cells, while more of ours stand at the front at turns 8 and 9. Pulling our units less toward the middle and the front (the goal band, the threatened cells) or counting units next to free land should keep them expanding.
change: Variants of the evaluation, each alone unless named - each unit next to a free cell counts 3 or 6 until game turn 12 (`FREE_UNIT`); a band cell held counts 2 or 0 instead of 4 (`GOAL_OWNED`); the goal band counts until game turn 10 instead of 14 (`GOAL_UNTIL`); the threatened cells weighed 80% instead of 121% (`WEIGHTS[11]`); `FREE_UNIT` 3 with `GOAL_OWNED` 2.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

A scratch analysis mode reads v044's 102 CodinGame games against zasmu, each side's own turns: the side's standing at the start of its turn, what its played plan gained, and what our search (the opening ended) would have played there.

| Start of turn (us / zasmu) | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|
| Units | 5.55 / 5.11 | 5.44 / 5.39 | 5.21 / 5.87 | 5.15 / 6.32 | 5.33 / 6.67 |
| next to a free cell | 4.42 / 4.66 | 3.95 / 4.51 | 3.31 / 3.98 | 2.93 / 3.49 | 2.85 / 3.02 |
| next to an enemy cell | 2.46 / 1.65 | 2.53 / 2.05 | 2.59 / 2.57 | 2.46 / 3.12 | 2.62 / 3.42 |
| Cells gained in the turn | 4.21 / 4.78 | 3.85 / 4.98 | 3.61 / 4.73 | 3.67 / 4.45 | 3.75 / 4.32 |
| of which moves into free cells | 3.90 / 4.29 | 3.22 / 3.85 | 2.60 / 3.21 | 2.24 / 2.74 | 2.00 / 2.21 |
| Towers built | 0.67 / 0.48 | 0.52 / 0.25 | 0.59 / 0.33 | 0.68 / 0.50 | 0.67 / 0.46 |

At game turns 9 to 12 our search, in zasmu's positions, gains 4.59 cells a turn (zasmu 4.62) and in ours 3.69 (v044 3.72): the choice on a given position is as good, the positions differ. At turns 8 and 9 more of our units stand at the front and fewer next to free land; from turn 10 zasmu has more units, ours stay near 5.2.

(A first version of this section counted both sides' turns, from every opponent, as ours; these are our own turns in the games against zasmu.)

## Variants

All against v044; `control` is v044's bot with E169's switch off.

| Variant | Change |
|---|---|
| control | none |
| fu3 | `FREE_UNIT` 3 |
| fu6 | `FREE_UNIT` 6 |
| go2 | `GOAL_OWNED` 2 |
| go0 | `GOAL_OWNED` 0 |
| gu10 | `GOAL_UNTIL` 10 |
| thr80 | threatened cells weighed 80 |
| fu3go2 | `FREE_UNIT` 3 and `GOAL_OWNED` 2 |

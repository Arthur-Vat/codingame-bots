---
id: E169
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: zasmu's lead in cells at game turns 9 to 12 comes from its own turns, by moves into free land, and not from better choices on the same position - our search, in zasmu's positions, takes as many cells as zasmu does. At the start of turns 9 and 10 more of zasmu's units stand next to free cells, while more of ours stand at the front. Pulling our units less toward the middle and the front (the goal band, the threatened cells) or counting units next to free land should keep them expanding.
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

A scratch analysis mode reads every turn of v044's 102 CodinGame games against zasmu, for each side's own turns: the side's standing at the start of its turn, what its played plan gained, and what our search would have played there.

Cells gained in the side's own turn, by game turn (played plans):

| Game turn | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---|---|---|---|---|---|
| Us | 4.32 | 4.13 | 4.16 | 4.14 | 4.66 | 4.48 |
| zasmu | 4.98 | 4.73 | 4.45 | 4.32 | 4.39 | 4.32 |
| Our search in zasmu's positions, turns 9 to 12 and 13 to 16 | 4.59 | | | | 5.09 | |

The cells lost in the opponent's turn are the same for both sides up to game turn 13. zasmu's gain at turns 9 to 11 is moves into free cells (3.85 against 3.44 at turn 9, 3.21 against 2.85 at turn 10), and our search, in zasmu's positions, plays 3.09 such moves a turn at turns 9 to 12, zasmu 3.00. So the difference is the position at the start of the turn:

| Start of turn | 8 | 9 | 10 |
|---|---|---|---|
| Our units / zasmu's | 5.37 / 5.11 | 5.49 / 5.39 | 5.68 / 5.87 |
| next to a free cell | 4.51 / 4.66 | 4.15 / 4.51 | 3.60 / 3.98 |
| next to an enemy cell | 2.01 / 1.65 | 2.36 / 2.05 | 2.72 / 2.57 |
| next to neither | 0.22 / 0.06 | 0.30 / 0.17 | 0.54 / 0.48 |
| towers built that turn | 0.55 / 0.48 | 0.41 / 0.25 | 0.50 / 0.33 |

The units ready to take an enemy cell are taken alike by both sides (about 70%), and E168's terms for them changed nothing.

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

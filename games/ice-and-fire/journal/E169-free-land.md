---
id: E169
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: zasmu's lead in cells at game turns 9 to 12 comes from its own turns, by moves into free land, and not from better choices on the same position - our search, in zasmu's positions, takes as many cells as zasmu does. At the start of turns 8 to 10 more of zasmu's units stand next to free cells, while more of ours stand at the front at turns 8 and 9. Pulling our units less toward the middle and the front (the goal band, the threatened cells) or counting units next to free land should keep them expanding.
short: "Pulling units less toward the middle and the front, or counting those next to free land, keeps them expanding at game turns 7 to 11 as zasmu's do, and beats `ice-and-fire-v044`"
change: Variants of the evaluation, each alone unless named - each unit next to a free cell counts 3 or 6 until game turn 12 (`FREE_UNIT`); a band cell held counts 2 or 0 instead of 4 (`GOAL_OWNED`); the goal band counts until game turn 10 instead of 14 (`GOAL_UNTIL`); the threatened cells weighed 80% instead of 121% (`WEIGHTS[11]`); `FREE_UNIT` 3 with `GOAL_OWNED` 2.
release: none
sprt: not run: no variant stands out of the noise in two rounds
elo: pending
pairs: pending
full_time: pending
screening: "no variant stands out of the noise in two rounds (fu3go2 about +5.6, fu3 about +4)"
decision: dropped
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

## Screening on GitHub

Run [50368670433](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50368670433): 800 pairs a variant over 2 shards on calibrated runners, against ice-and-fire-v044, the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E169 | control | -3.5 [-11.3, +4.3] |
| E169 | fu3 | +5.6 [-9.2, +20.5] |
| E169 | fu6 | -4.3 [-19.5, +10.8] |
| E169 | go2 | -5.2 [-20.4, +9.9] |
| E169 | go0 | -32.2 [-47.8, -16.8] |
| E169 | gu10 | -15.2 [-27.3, -3.1] |
| E169 | thr80 | -2.6 [-17.0, +11.8] |
| E169 | fu3go2 | +10.4 [-4.5, +25.4] |

The goal band is worth keeping: without it the bot loses 32 Elo, and ending it at turn 10 loses 15. Units next to free land at 3 a unit, with the band halved, is the best (within noise).

Second round, run [50371848519](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50371848519), the same settings on the run's own maps:

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E169 | fu3go2 | +0.9 [-14.5, +16.2] |
| E169 | fu3 | +3.0 [-11.3, +17.4] |
| E169 | fu2go2 | +6.9 [-8.5, +22.4] |
| E169 | fu4go2 | +0.4 [-15.0, +15.8] |
| E169 | fu3go3 | +4.3 [-10.5, +19.2] |
| E169 | fu3go2u14 | -4.3 [-19.4, +10.7] |

fu3go2 falls back from +10.4 to +0.9 (about +5.6 over both rounds), fu3 from +5.6 to +3.0: no variant stands out of the noise.

Dropped: no variant stands out of the noise. The code stays reachable on `claude/archive` (ADR 0065).

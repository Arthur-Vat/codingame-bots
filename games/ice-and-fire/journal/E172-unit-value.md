---
id: E172
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: At game turns 8 to 11 zasmu cuts off and kills our units in 24% of our turns, we its units in 11%, and our search foresaw 92% of those losses. The evaluation values a level-1 unit at about 5 points net (8.6 for its training cost at weight 86, less 3.3 for its upkeep in three times the income) and a cell at about 8 (5 for the cell, 3.3 for its income), so a unit that takes a cell and dies still scores. Units weighed more should keep them out of cuts and train more of them, as zasmu does.
short: "Units weighed more in the evaluation keep them out of the cuts zasmu makes twice as often as we do and train more of them, and beat `ice-and-fire-v044`"
change: The weight of the units' training cost in the evaluation (`WEIGHTS[3]`, 86) at 110, 130, 160 or 200.
release: none
sprt: not run: u75 screened again in E189
elo: pending
pairs: pending
full_time: pending
screening: "u75 +9.6 twice (2,400 pairs), then −23.1 with E186's weights in E189's stack (`tu`, against `t` +9.6)"
decision: dropped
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

## Screening

Run [50385960694](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50385960694), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E172 | u110 | -6.9 [-21.9, +8.0] |
| E172 | u130 | -57.9 [-73.5, -42.4] |
| E172 | u160 | -130.4 [-147.6, -113.9] |
| E172 | u200 | -260.5 [-282.8, -239.9] |

The loss grows with the weight, steeply. The weight values both sides' units, so a higher one also makes a training worth more than the gold it costs and an enemy unit worth more to kill: the screening does not tell which of these costs the games. Weights above 86 do not help; a second round tries below.

### Second round

Units lost in the opponent's turn, v044's 102 CodinGame games against zasmu, game turns 8 to 11, turns whose played plan our search would also play: the change of the cell lead (ours less the opponent's) from the start of the turn to the start of the turns that follow.

| Units lost in the opponent's reply | Turns, v044 / zasmu | Cells gained by the plan, v044 / zasmu | Lead change after 1 / 2 / 3 turns, v044 | the same, zasmu |
|---|---|---|---|---|
| 0 | 273 / 337 | 3.80 / 4.74 | -0.40 / -2.08 / -3.82 | +1.69 / +2.97 / +3.64 |
| 1 | 77 / 48 | 4.14 / 4.58 | -2.57 / -4.35 / -6.08 | -0.79 / -0.56 / +0.94 |
| 2 or more | 58 / 23 | 4.41 / 5.74 | -3.66 / -4.57 / -5.43 | -5.91 / -4.00 / -1.30 |

v044 falls behind in the turns where it loses no unit about as much as in those where it does (273 turns at -3.82 against 135 at about -5.8 after three turns): the units lost are not the main source of the gap. The second round lowers the weight instead.

| Variant | `WEIGHTS[3]` |
|---|---|
| u75 | 75 |
| u60 | 60 |
| u45 | 45 |

Run [50388982591](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50388982591), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E172 | u75 | +9.6 [-5.5, +24.7] |
| E172 | u60 | -3.9 [-19.2, +11.4] |
| E172 | u45 | -50.7 [-66.7, -35.0] |

v044's weight of 86 sits near the top: from 60 to 110 the screening sees no difference, and outside it loses fast. A third run screens u75 over 1,600 pairs.

Run [50391463078](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50391463078), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E172 | u75 (1,600 pairs) | +9.6 [-1.0, +20.1] |

u75 over its two runs, 2,400 pairs on different maps: +9.6 both times. The only variant of E166 to E174 to hold up on a second run; the SPRT would decide.

Dropped: E189's stack screened the unit weight at 75 with E186's weights and it lost there (`tu` −23.1 against `t` +9.6, 800 pairs each), so it was left out of `ice-and-fire-v045`. The code stays reachable on `claude/archive` (ADR 0065).

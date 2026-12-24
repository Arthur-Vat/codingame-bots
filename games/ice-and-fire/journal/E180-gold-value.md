---
id: E180
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: A one-turn search with a static evaluation spends its gold too soon: gold kept buys next turn's options (a level-2 or level-3 training, a cut, an answer to the opponent's move), which the evaluation does not see. Our deep step, which sees our next turn, spends less, keeps more gold and takes fewer cells at once than v044 in game turns 7 to 15; a higher weight for gold makes the one-turn search play more like it and beats ice-and-fire-v044.
short: "A higher weight for gold (kept gold buys next turn's options) makes the search spend as our deep step does and beats `ice-and-fire-v044`"
change: The gold term's weight (`WEIGHTS[0]`, 82 in v044) raised in every turn, or in game turns 5 to 15 only (`PHASE_WEIGHTS`, E176).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "level with v044 on confirmation (g110 +0.2, g110p +2.2, g120p +0.4, g100p −0.4; 1,600 pairs each), after g110 +10.4 and g110p +12.2 in the first screening (800 pairs)"
decision: dropped
cg_rank: not reported
---

## Why

v044's 102 CodinGame games against zasmu: our positions of game turns 7 to 15 (900), each searched by v044's search (600 tries) and by the same search with E118's deep step (8 candidates, 1,000 ms on a session's machine, our next turn searched after each reply). The deep step chose another plan in 210 of them (23%). In those, the plan of each:

| Game turns | Positions | Gold spent, v044 / deep | Gold left, v044 / deep | Cells gained, v044 / deep | Trainings onto enemy cells, v044 / deep | Towers, v044 / deep |
|---|---|---|---|---|---|---|
| 7 to 9 | 51 | 18.1 / 16.9 | 6.4 / 7.7 | 4.12 / 3.76 | 0.10 / 0.08 | 0.73 / 0.47 |
| 10 to 12 | 80 | 28.3 / 27.2 | 9.5 / 10.5 | 3.50 / 3.20 | 0.49 / 0.40 | 0.65 / 0.65 |
| 13 to 15 | 79 | 32.6 / 27.2 | 20.1 / 25.5 | 3.62 / 2.92 | 0.84 / 0.67 | 0.76 / 0.63 |

The deep step spent less in a third of the 210 positions and more in a sixth. Whether the deep step's play in this phase wins games is E175's question; over whole games it is +84 Elo over v042 (E118's teacher).

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps.

| Variant | Gold weight | Turns |
|---|---|---|
| g95 | 95 | all |
| g110 | 110 | all |
| g130 | 130 | all |
| g110p | 110 | game turns 5 to 15 |

## Screening

[Run 50405210665](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50405210665), 800 pairs per variant, 2 shards, no faults on either side.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E180 | g95 | −10.4 [−25.5, +4.6] |
| E180 | g110 | +10.4 [−4.3, +25.1] |
| E180 | g130 | −0.9 [−15.8, +14.0] |
| E180 | g110p | +12.2 [−3.0, +27.4] |

Both variants at 110 are above zero, in every turn or in turns 5 to 15 alone; 95 is below, 130 level. Each interval reaches zero. They are screened again on fresh maps, 1,600 pairs each, with 100 and 120 in turns 5 to 15 for the shape of the curve.

## Confirmation

[Run 50468674220](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50468674220), 1,600 pairs per variant over 2 shards, the run's own maps (none shared with the first screening), no faults on either side.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E180 | g110 | +0.2 [−10.0, +10.5] |
| E180 | g110p | +2.2 [−8.2, +12.5] |
| E180 | g120p | +0.4 [−10.1, +11.0] |
| E180 | g100p | −0.4 [−10.8, +9.9] |

The first screening's +10.4 and +12.2 do not hold: on fresh maps every gold weight from 100
to 120 is level with v044. The first screening picked the best two of four noisy estimates.
Dropped; the code stays reachable on `claude/archive` (ADR 0065). E186 measures the gold weight again, with every
other weight, in a designed experiment.

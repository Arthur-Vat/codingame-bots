---
id: E170
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: As the second player (blue), v044's opening trains at game turn 6 in only 27% of its CodinGame games against zasmu, where zasmu trains in 100% and our search, left alone, in 100%; the turn without a training costs 0.7 cells that turn and a unit from then on. Handing the turn to the search when the opening would keep the gold of a training should gain those cells.
short: "Handing the turn to the search when the opening would keep the gold of a training (blue's game turn 6 above all) gains the cells and the unit zasmu gets there, and beats `ice-and-fire-v044`"
change: `HANDOVER_IDLE` on (E067's variant h): from game turn 6, the first turn the opening would buy nothing while we hold 10 gold, the search plays from then on.
release: none
sprt: not run: no gain in screening
elo: pending
pairs: pending
full_time: pending
screening: "no gain in screening (the control +2.6, idle6 −6.1)"
decision: dropped
cg_rank: not reported
---

## Why

v044's 102 CodinGame games against zasmu, our turns and zasmu's split by seat (we were red in 72, blue in 30). Our search is run on each position with the opening ended.

| Game turn 6, blue | Trainings | Cells gained | Gold spent |
|---|---|---|---|
| v044, as played (the opening) | 0.27 | 4.27 | 2.7 |
| Our search on the same positions | 1.00 | 5.00 | 10.0 |
| zasmu, as played | 1.00 | 4.88 | 10.0 |

As red, the opening trains at turn 6 as zasmu does (0.99 against 0.93). E067 screened this rule against v026 (+25.9, level with the plain hand-over at turn 7) and kept the plain one; the bot has changed much since.

## Variants

| Variant | Change |
|---|---|
| control | none |
| idle6 | `HANDOVER_IDLE` true |

## Screening on GitHub

Run [50369401135](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50369401135): 800 pairs a variant over 2 shards on calibrated runners, against ice-and-fire-v044, the run's own maps. No faults. The variant idle6 is commit `880115cc2`, wrongly titled "E170 switch back off" (the commit after it says so).

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E170 | control | +2.6 [-4.7, +9.9] |
| E170 | idle6 | -6.1 [-18.4, +6.2] |

No gain measured; how many turns the rule changes in these games was not counted. With it on, the test that the search plays from game turn 7 fails, as it should.

Dropped: no gain measured. The code stays reachable on `claude/archive` (ADR 0065).

---
id: E171
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: From game turn 8 to 12 we spend on towers what zasmu spends on level-1 trainings onto our cells, and from turn 9 our units stay near 5.2 while zasmu's grow to 6.7. Towers weighed less in the early middle game should turn that gold into units and cells.
short: "Towers weighed less in the early middle game turn the gold of zasmu's extra towers into units and cells, and beat `ice-and-fire-v044`"
change: Up to game turn `TOWER_EARLY_UNTIL`, towers weigh `TOWER_EARLY_WEIGHT` percent instead of 81 (the material term of 10 a tower; their effect on the threatened cells is unchanged).
release: none
sprt: not run: no visible difference in screening
elo: pending
pairs: pending
full_time: pending
screening: "the tower weight from 40 to 81 makes no visible difference (tw60 about +6 over 3,200 pairs)"
decision: dropped
cg_rank: not reported
---

## Why

v044's 102 CodinGame games against zasmu, each side's own turns (the study of E169):

| Game turn (us / zasmu) | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|
| Units at the start of the turn | 5.55 / 5.11 | 5.44 / 5.39 | 5.21 / 5.87 | 5.15 / 6.32 | 5.33 / 6.67 |
| Towers built | 0.67 / 0.48 | 0.52 / 0.25 | 0.59 / 0.33 | 0.68 / 0.50 | 0.67 / 0.46 |
| Trainings onto enemy cells | 0.06 / 0.25 | 0.18 / 0.52 | 0.32 / 0.70 | 0.57 / 0.68 | 0.74 / 0.83 |
| Gold spent | 15.1 / 16.2 | 18.8 / 21.5 | 26.5 / 25.7 | 27.3 / 27.8 | 29.3 / 28.4 |

E168's `tw60` (towers at 60 in every turn) screened +6.5 [-7.0, +20.1].

## Variants

All against v044, 800 pairs each over 2 shards.

| Variant | Change |
|---|---|
| te60 | towers at 60 up to game turn 11 |
| te40 | towers at 40 up to game turn 11 |
| te60u14 | towers at 60 up to game turn 14 |
| tw60 | towers at 60 in every turn (`WEIGHTS[4]`) |

## Screening on GitHub

Run [50372229427](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50372229427): 800 pairs a variant over 2 shards on calibrated runners, against ice-and-fire-v044, the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E171 | te60 | -7.4 [-21.0, +6.2] |
| E171 | te40 | -9.1 [-23.4, +5.1] |
| E171 | te60u14 | -12.2 [-26.1, +1.7] |
| E171 | tw60 | +11.3 [-2.8, +25.5] |

Towers weighed less only early lean negative, while in every turn they lean positive again (E168's tw60: +6.5 [-7.0, +20.1]; about +9 over 1,600 pairs): the gain, if any, is not where the hypothesis put it.

Second round on the run's own maps: run [50374954241](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50374954241) (tw60, 1,600 pairs over 4 shards) and run [50374978392](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50374978392) (800 pairs over 2 shards). No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E171 | tw60 (1,600 pairs) | +2.8 [-6.7, +12.4] |
| E171 | tw40 | +1.3 [-12.7, +15.3] |
| E171 | tw50 | +2.2 [-11.9, +16.3] |
| E171 | tw70 | -4.8 [-18.3, +8.8] |
| E171 | tl60 (60 from game turn 12 only) | -5.6 [-16.5, +5.2] |

tw60 over its three runs, 3,200 pairs: about +6, within noise. The tower weight between 40 and 81 makes no difference this screening can see.

Dropped: the tower weight between 40 and 81 makes no difference these screenings see. The code stays reachable on `claude/archive` (ADR 0065).

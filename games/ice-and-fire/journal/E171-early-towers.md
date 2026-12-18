---
id: E171
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: From game turn 8 to 12 we spend on towers what zasmu spends on level-1 trainings onto our cells, and from turn 9 our units stay near 5.2 while zasmu's grow to 6.7. Towers weighed less in the early middle game should turn that gold into units and cells.
change: Up to game turn `TOWER_EARLY_UNTIL`, towers weigh `TOWER_EARLY_WEIGHT` percent instead of 81 (the material term of 10 a tower; their effect on the threatened cells is unchanged).
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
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

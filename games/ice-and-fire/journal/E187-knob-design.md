---
id: E187
date: 2026-12-19
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: A designed experiment on 15 of the search's limits and the evaluation's constants, all moved at once, measures each one's effect on game results, and the constants moved along the measured effects beat `ice-and-fire-v044`.
short: "A designed experiment on 15 of the search's limits and the evaluation's constants, all moved at once, measures each one's effect on game results, and the constants moved along the measured effects beat `ice-and-fire-v044`"
change: Each run of the design sets 15 constants of the plan bot to a low or a high level around v044's.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "the design's steps lost alone (a6 −6.9, a8 −4.8, ah −8.7, af −17.8; 800 pairs each); `ah` is followed in E189 with E186's weights"
decision: dropped
cg_rank: none
---

## Why

The companion of E186 (the evaluation's weights by the same method), for the constants that
are not weights: the search's caps and time shares, the lean deep step's size (E119, E120),
the near ties (E152), the cuts offered, the credit for removed units (E145), and three of the
evaluation's constants. Most were set by one-at-a-time screenings many releases ago, at
other speeds of the search (E157 made it about 30% faster), and the search is limited by its
caps in many turns (E117).

## Design

| Factor | Constant | Low | v044 | High |
|---|---|---|---|---|
| 1 | `MAX_CLIMBS` | 24 | 32 | 44 |
| 2 | `REPLY_EVALS` | 220 | 300 | 400 |
| 3 | `MEMORY_CAP` | 6 | 8 | 11 |
| 4 | `REPLY_CUTS` | 2 | 3 | 4 |
| 5 | `CLIMB_SHARE` | 0.65 | 0.75 | 0.85 |
| 6 | `MIN_THINK_US` | 700 | 1,000 | 1,400 |
| 7 | `LEAN_DEPTH` candidates | 2 | 2 | 3 |
| 8 | `LEAN_DEPTH` replies | 1 | 2 | 3 |
| 9 | `NEAR_TIE` width | 8 | 15 | 25 |
| 10 | `MACRO_CUTS` | 3 | 4 | 6 |
| 11 | `CUT_LENGTH` | 4 | 5 | 6 |
| 12 | `PREY_SHARE` | 15 | 25 | 35 |
| 13 | `L3_FRONT` | 12 | 20 | 28 |
| 14 | `LEVEL2_DISCOUNT` | 8 | 15 | 22 |
| 15 | `UPKEEP_TURNS` of a level 2 | 2 | 3 | 4 |

32 runs: columns 1 to 15 of the 16 × 16 Sylvester Hadamard matrix, then the same 16 runs with
every sign reversed, so that each main effect is clear of the two-factor interactions
(resolution IV). Two controls at v044. Each run plays 400 pairs against `ice-and-fire-v044`
on one runner, on the same maps (seed 187). The analysis is E186's.

## Results of the design

Runs [50475332033](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50475332033) (controls), [50475983104](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50475983104), [50476237980](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50476237980), [50476869810](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50476869810) and [50477405382](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50477405382): 400 pairs a run, seed 187,
no faults on either side.

Elo over `ice-and-fire-v044` of each run (k01 has every factor at its high level, k17 every
factor at its low level; the commits `E187 design run kNN` on this branch hold each run's
constants):

| Runs | +0 | +1 | +2 | +3 | +4 | +5 | +6 | +7 |
|---|---|---|---|---|---|---|---|---|
| k01–k08 | +12.2 | −29.6 | −20.0 | −26.1 | −11.3 | −41.9 | −13.0 | −17.4 |
| k09–k16 | −27.0 | −15.6 | −16.5 | −27.9 | −27.0 | −11.3 | −34.0 | −38.4 |
| k17–k24 | −71.3 | +4.3 | −11.3 | −0.9 | −14.8 | +5.2 | −48.1 | −49.8 |
| k25–k32 | +0.9 | −20.0 | −57.0 | −10.4 | −33.1 | +10.4 | −36.6 | +0.0 |

The controls scored +6.9 and −4.3. The 32 runs average −21.2 Elo (standard deviation 19.8;
a run's noise is about 10). Every factor at its high level (k01) scored +12.2, every factor
at its low level (k17) −71.3.

Main effects (the mean Elo of a factor's high runs less that of its low runs, standard
error 3.7: the residual spread, 14.1, is a little above the runs' noise):

| Factor | Effect |
|---|---|
| `MAX_CLIMBS` | +17.6 |
| `LEVEL2_DISCOUNT` | +16.3 |
| `CUT_LENGTH` | +15.8 |
| `UPKEEP_TURNS` of a level 2 | +8.1 |
| `MIN_THINK_US` | +8.0 |
| `L3_FRONT` | +7.7 |
| `NEAR_TIE` width | +5.8 |
| `LEAN_DEPTH` replies | +5.7 |
| `PREY_SHARE` | −3.7 |
| `REPLY_EVALS` | −3.4 |
| `MEMORY_CAP` | +2.8 |
| `REPLY_CUTS` | +2.7 |
| `CLIMB_SHARE` | +2.3 |
| `LEAN_DEPTH` candidates | −1.5 |
| `MACRO_CUTS` | −0.1 |

Three factors stand out: the climb cap, the level-2 discount and the length of the cuts
offered, each worth about 16 to 18 Elo from low to high. Three more are smaller and less
certain (about 8, z near 2.1): a level 2's upkeep turns, the least thinking time and the
level-3 front. The others are within about two standard errors of nothing. These effects are
measured around the design's centre, so they say which way to step, not how far, and two of
the three large ones (the climb cap and the cuts' length) also cost time, which the
screenings at CodinGame's speed include. The step towards the high levels is tested next, on
fresh maps.

## The step towards the effects

Four candidates on fresh maps (run
[50481814620](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50481814620), 800 pairs
each against `ice-and-fire-v044`, no faults; the commits `E187 ascent candidate` hold them):
`a6` sets the six clearest factors at their high level (`MAX_CLIMBS` 44, `LEVEL2_DISCOUNT`
22, `CUT_LENGTH` 6, a level 2's `UPKEEP_TURNS` 4, `MIN_THINK_US` 1,400, `L3_FRONT` 28), `a8`
adds the near-tie width at 25 and the lean step's replies at 3, `ah` takes half the step
(38, 18, 6, 4, 1,200, 24), `af` goes further (56, 28, 7, 4, 1,800, 32, with `a8`'s two).

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E187 | a6 | −6.9 [−21.5, +7.5] |
| E187 | a8 | −4.8 [−20.0, +10.4] |
| E187 | ah | −8.7 [−22.8, +5.4] |
| E187 | af | −17.8 [−33.4, −2.3] |

None gains alone: the design's effects were measured around a centre that lost 21 Elo on
average, and moving these constants from v044's values loses a little, more the farther.
E189's stack screened `ah` with E186's `T10` weights (`tah`), which did gain twice; that
combination is followed there. Alone, the step is dropped.

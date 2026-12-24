---
id: E190
date: 2026-12-19
pull_request: "#496"
parent: ice-and-fire-v044
hypothesis: Some of the evaluation's inner constants and of the turn's time split, set one at a time by past screenings, have better values around E189's stack, and a screening design over 15 of them at once finds which way each should move.
short: "Some of the evaluation's inner constants and of the turn's time split, set one at a time by past screenings, have better values around E189's stack, and a screening design over 15 of them at once finds which way each should move"
change: None in the bot by itself; 32 design runs, each a commit of the branch with the 15 constants at their low or high level, from E189's stack at its base values.
release: ice-and-fire-v045
shipped_with: E189
sprt: accepted
elo: +28.5 [+11.7, +45.5]
pairs: 720
full_time: +28.5 [+11.7, +45.5]
screening: "judged in E189's candidate; design: ten factors beyond two standard errors, best run i03 +43.7"
decision: promoted (#496)
cg_rank: none
---

## Why

E186 and E187 found that a factorial design on GitHub's runners shows which way to move
many constants at once, where one-at-a-time screenings at about 10 Elo of noise each had
left them. They covered the term weights and the search's caps. The constants inside the
terms (how a threatened cell, a stuck unit, an exposed mine or the gold left after a chain
to the HQ is counted, when the level-3 term starts), the pressure floor of the shared
evaluation and the turn's time split were each set by one screening, often many releases
ago (E023 to E163), against bots that played differently.

## Design

From E189's stack (E182's speed-ups, E176's switch and E185's win-first check, the weights
and constants of v044), on the branch `claude/ice-and-fire-e190-internals-design`:

| Factor | Constant | Low | Stack | High |
|---|---|---|---|---|
| 1 | `THREAT_QUARTERS` | 4 | 5 | 6 |
| 2 | `MINE_EXPOSED_SHARE` | 60 | 100 | 140 |
| 3 | `SHAPE_NEAR` | 2 | 3 | 4 |
| 4 | `SHAPE_FAR` | 5 | 6 | 8 |
| 5 | `HQ_MARGIN_CAP` | 60 | 100 | 150 |
| 6 | `IDLE_CAP` | 3 | 4 | 6 |
| 7 | `STUCK_STEP` | 1 | 2 | 3 |
| 8 | `STUCK_CAP` | 2 | 3 | 4 |
| 9 | `L3_OWN_FROM` | 20 | 30 | 45 |
| 10 | `L3_ENEMY_FROM` | 20 | 30 | 45 |
| 11 | `LEAN_MARGIN_US` | 3,000 | 4,000 | 5,000 |
| 12 | `SOFT_SHARE` | 0.5 | 0.6 | 0.7 |
| 13 | `MAX_PRESSURE` (tactics) | 140 | 200 | 280 |
| 14 | `STUCK_FROM` | 7 | 9 | 11 |
| 15 | `HQ_MARGIN_HALVES` | 1 | 2 | 3 |

32 runs: columns 1 to 15 of the 16 × 16 Sylvester Hadamard matrix, then the same 16 runs
with every sign reversed, so that each main effect is clear of the two-factor interactions
(resolution IV), as in E187. Two controls at the stack's values. Each run plays 400 pairs
against `ice-and-fire-v044` on one runner, on the same maps (seed 190). The analysis is
E186's: a factor's effect is the mean Elo of its high runs less that of its low runs.

## Results of the design

Runs [50481907414](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50481907414) (controls), [50482973140](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50482973140), [50484929440](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50484929440), [50485006607](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50485006607) and [50485856712](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50485856712): 400 pairs a
run, seed 190, no faults on either side.

Elo over `ice-and-fire-v044` of each run (i01 has every factor at its high level,
i17 every factor at its low level; the commits `E190 design run` on this branch hold each
run's constants):

| Runs | +0 | +1 | +2 | +3 | +4 | +5 | +6 | +7 |
|---|---|---|---|---|---|---|---|---|
| i01–i08 | −51.6 | −34.9 | +43.7 | −9.6 | −13.0 | −13.0 | +0.0 | −33.1 |
| i09–i16 | −31.4 | −10.4 | +25.2 | −21.7 | −4.3 | −7.8 | +22.6 | +10.4 |
| i17–i24 | −6.9 | +13.9 | −39.3 | +0.9 | +6.1 | −8.7 | −26.1 | +34.9 |
| i25–i32 | +16.5 | −34.9 | −32.2 | +6.1 | −11.3 | −5.2 | −34.0 | −26.1 |

The controls scored −17.4 and +0.9. The 32 runs average −8.6 Elo (standard
deviation 22.9).

Main effects (the mean Elo of a factor's high runs less that of its low runs, over the whole
fold-over):

| Factor | Effect |
|---|---|
| `SHAPE_NEAR` | −22.9 |
| `MINE_EXPOSED_SHARE` | −18.1 |
| `STUCK_FROM` | −13.8 |
| `THREAT_QUARTERS` | +13.7 |
| `STUCK_CAP` | −11.9 |
| `HQ_MARGIN_HALVES` | +10.4 |
| `IDLE_CAP` | −9.3 |
| `SOFT_SHARE` | +8.5 |
| `L3_OWN_FROM` | +8.4 |
| `STUCK_STEP` | −8.0 |
| `SHAPE_FAR` | −2.9 |
| `MAX_PRESSURE` (tactics) | +2.2 |
| `LEAN_MARGIN_US` | −1.9 |
| `L3_ENEMY_FROM` | −0.4 |
| `HQ_MARGIN_CAP` | +0.1 |

The standard error of an effect is 3.9, and the residual spread (10.9) is the runs' own
noise (11.1): within these ranges the factors act almost independently. Ten factors are
beyond two standard errors. Counting threatened cells, the gold left after a chain to the
HQ and the level-3 term earlier (from more free cells) gain from higher values; the shape's
near reach, the exposed mines' share, the stuck units' charge (from an earlier turn, a
smaller cap and step) and the idle units' cap gain from lower ones, and a later soft limit
gains. The best run, i03, scored +43.7 and the worst, i01 (every factor high), −51.6. The
step to the good level of the ten is screened in E189's stack.

E190's step on the ten factors ships in E189's candidate `ice-and-fire-v045` (variant `loi`).

E189's candidate `ice-and-fire-v045`, which carries this change, was accepted by its SPRT against `ice-and-fire-v044`: +28.5 [+11.7, +45.5] over 720 pairs ([E189](E189-stack.md)).

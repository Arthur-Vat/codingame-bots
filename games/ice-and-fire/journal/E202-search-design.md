---
id: E202
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: Around `ice-and-fire-v046`, whose turns are bound by the time and whose evaluation gained the cut and kill threats, some of the search's limits, the turn's time split and the threat constants have better values, and a screening design over 15 of them at once finds which way each should move, more precisely than E201's one-at-a-time screenings.
short: "Around `ice-and-fire-v046`, a screening design over 15 of the search's limits, the turn's time split and the threat constants at once finds which way each should move"
change: None in the bot by itself; 32 design runs, each a commit of the branch with the 15 constants at their low or high level, from v046's values.
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "Memory +15.2, reply tries +7.6 (design effects)"
decision: dropped (leads to E205)
cg_rank: none
---
## Why

E200 and E201 screened single changes around `ice-and-fire-v046` and found
none clear of the noise (about ±10 Elo over 1,200 pairs), with several small
leads (a memory of 10 replies +9.8, the replies' cuts 2 cells longer +6.9).
E187 and E190 found, from designs of 15 constants in 32 runs, steps that
one-at-a-time screenings had missed, and v045 shipped them.

## Design

From v046's values, on the branch `claude/ice-and-fire-e200-time`:

| Factor | Constant | Low | v046 | High |
|---|---|---|---|---|
| 1 | `CUT_THREAT_QUARTERS` | 3 | 4 | 5 |
| 2 | `KILL_THREAT_PCT` | 15 | 25 | 35 |
| 3 | `MAX_CLIMBS` | 48 | 56 | 64 |
| 4 | `ROOT_CUTS` | (6, 6) | (7, 8) | (8, 12) |
| 5 | `REPLY_CUTS` | 2 | 3 | 4 |
| 6 | `MEMORY_CAP` | 6 | 8 | 10 |
| 7 | `REPLY_CUT_EXTRA` | 0 | 0 | 2 |
| 8 | `THREAT_QUARTERS` | 5 | 6 | 7 |
| 9 | `LEVEL2_DISCOUNT` | 10 | 15 | 20 |
| 10 | `CLIMB_SHARE` | 0.7 | 0.75 | 0.8 |
| 11 | `NEAR_TIE` (its margin) | 10 | 15 | 20 |
| 12 | `PREY_SHARE` | 15 | 25 | 35 |
| 13 | `REPLY_EVALS` | 200 | 300 | 400 |
| 14 | `SOFT_SHARE` | 0.65 | 0.7 | 0.75 |
| 15 | `CUT_THREAT_IDLE_PCT` | 0 | 0 | 25 |

32 runs: E190's matrix (columns 1 to 15 of the 16 × 16 Sylvester Hadamard
matrix, then the same 16 runs with every sign reversed, so that each main
effect is clear of the two-factor interactions). Two controls at v046's
values. Each run plays 400 pairs against `ice-and-fire-v046` on one runner,
on the same maps (seed 202).

## Results

On GitHub (`screen.yml`), runs 50550593971, 50550670476, 50552944284,
50553431749 (8 design runs each) and 50553957297 (the controls); no faults
on either side.

| Run | Signs (factors 1 to 15) | Elo [95%] |
|---|---|---|
| i01 | `+++++++++++++++` | +3.5 [−15.2, +22.2] |
| i02 | `−+−+−+−+−+−+−+−` | −1.7 [−22.3, +18.9] |
| i03 | `+−−++−−++−−++−−` | −20.0 [−39.5, −0.6] |
| i04 | `−−++−−++−−++−−+` | −23.5 [−44.5, −2.7] |
| i05 | `+++−−−−++++−−−−` | −26.1 [−45.6, −6.8] |
| i06 | `−+−−+−++−+−−+−+` | −6.9 [−27.0, +13.0] |
| i07 | `+−−−−++++−−−−++` | −3.5 [−23.9, +17.0] |
| i08 | `−−+−++−+−−+−++−` | +8.7 [−11.3, +28.7] |
| i09 | `+++++++−−−−−−−−` | −9.6 [−30.7, +11.5] |
| i10 | `−+−+−+−−+−+−+−+` | −10.4 [−29.6, +8.7] |
| i11 | `+−−++−−−−++−−++` | −21.7 [−42.0, −1.6] |
| i12 | `−−++−−+−++−−++−` | −14.8 [−34.0, +4.4] |
| i13 | `+++−−−−−−−−++++` | −6.9 [−27.3, +13.3] |
| i14 | `−+−−+−+−+−++−+−` | −7.8 [−29.1, +13.4] |
| i15 | `+−−−−++−−++++−−` | +20.0 [−0.6, +40.7] |
| i16 | `−−+−++−−++−+−−+` | −3.5 [−23.4, +16.4] |
| i17 | `−−−−−−−−−−−−−−−` | −33.1 [−53.3, −13.1] |
| i18 | `+−+−+−+−+−+−+−+` | −14.8 [−35.9, +6.2] |
| i19 | `−++−−++−−++−−++` | −19.1 [−38.9, +0.5] |
| i20 | `++−−++−−++−−++−` | +12.2 [−9.1, +33.5] |
| i21 | `−−−++++−−−−++++` | −1.7 [−21.0, +17.5] |
| i22 | `+−++−+−−+−++−+−` | +4.3 [−15.7, +24.5] |
| i23 | `−++++−−−−++++−−` | −7.8 [−28.1, +12.4] |
| i24 | `++−+−−+−++−+−−+` | −3.5 [−23.2, +16.2] |
| i25 | `−−−−−−−++++++++` | −13.9 [−33.8, +5.9] |
| i26 | `+−+−+−++−+−+−+−` | −16.5 [−36.8, +3.6] |
| i27 | `−++−−++++−−++−−` | +6.1 [−15.1, +27.3] |
| i28 | `++−−++−+−−++−−+` | +0.9 [−20.1, +21.8] |
| i29 | `−−−++++++++−−−−` | +8.7 [−11.0, +28.4] |
| i30 | `+−++−+−+−+−−+−+` | +3.5 [−17.7, +24.6] |
| i31 | `−++++−−++−−−−++` | −7.8 [−28.5, +12.8] |
| i32 | `++−+−−++−−+−++−` | +0.9 [−18.5, +20.2] |
| c1 | v046 | −9.6 [−21.5, +2.3] |
| c2 | v046 | +6.9 [−4.6, +18.5] |

The design runs average −6.4 (standard deviation 12.0, against 10.3 for the
noise of one run): v046's values sit near the best of this box. Main
effects (high level minus low level, standard error 3.6 Elo):

| Factor | Effect | z |
|---|---:|---:|
| `MEMORY_CAP` 10 against 6 | +15.2 | +4.2 |
| `REPLY_EVALS` 400 against 200 | +7.6 | +2.1 |
| `PREY_SHARE` 35 against 15 | +3.9 | +1.1 |
| `CUT_THREAT_IDLE_PCT` 25 against 0 | −3.3 | −0.9 |
| `CUT_THREAT_QUARTERS` 5 against 3 | +3.2 | +0.9 |
| `MAX_CLIMBS` 64 against 48 | −2.7 | −0.7 |
| `REPLY_CUT_EXTRA` 2 against 0 | +2.5 | +0.7 |
| `KILL_THREAT_PCT` 35 against 15 | +2.4 | +0.7 |
| `REPLY_CUTS` 4 against 2 | +2.4 | +0.7 |
| `SOFT_SHARE` 0.75 against 0.65 | +2.1 | +0.6 |
| `CLIMB_SHARE` 0.8 against 0.7 | +1.9 | +0.5 |
| `THREAT_QUARTERS` 7 against 5 | +1.9 | +0.5 |
| `LEVEL2_DISCOUNT` 20 against 10 | +1.4 | +0.4 |
| `NEAR_TIE` 20 against 10 | +0.6 | +0.2 |
| `ROOT_CUTS` (8, 12) against (6, 6) | +0.2 | +0.0 |

Two effects stand clear: a larger memory of the opponent's replies (z 4.2,
with E201's memory of 10 at +9.8 on its own) and longer reply climbs (z
2.1). Both make the plan played answer more of what the opponent may do.
The others are within the noise. E205 screens them, alone and together.

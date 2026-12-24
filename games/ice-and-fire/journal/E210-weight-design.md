---
id: E210
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: v046 added terms (the cut and kill threats) that shift the balance of the evaluation's other weights; a screening design over 11 weights and 4 constants, played against `ice-and-fire-v045` rather than against v046 itself, finds which way each should move.
short: "A screening design over 11 weights and 4 constants around v046, played against `ice-and-fire-v045`, finds which way each should move"
change: "Each of 32 runs moves 15 factors at once: the weights of gold, income, cells, units, towers, shape, strong units, idle units, threatened cells, mines and wall by ±15% (in `WEIGHTS` and `PHASE_WEIGHTS` alike), `CUT_THREAT_QUARTERS` 3 or 5, `KILL_THREAT_PCT` 15 or 35, `REPLY_CLIMBS` 1 or 2, `LEVEL2_DISCOUNT` 10 or 20."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "Design effects: cells +10.3, kill threat +9.8, income +9.6, gold +7.7, reply climbs −0.6"
decision: dropped (leads to E212)
cg_rank: none
---
## Why

The candidate with E207's second reply climb, which led the first v046 by
+19.7 and +21.3 in screening, was accepted against `ice-and-fire-v045` at
+15.0 [+4.2, +25.8] after 1,440 pairs, where the first v046 had shown +25.0
[+9.9, +40.2] after 640 pairs. A change to the opponent's model, screened
against a bot that plays the very climbs the model imitates, may gain more
against that bot than against others. This design is screened against
v045, the SPRT's baseline, and includes `REPLY_CLIMBS` as a factor.

The design is E202's: 32 runs, 15 factors at two levels, every pair of
factors orthogonal, 400 pairs a run on the same maps (seed 210), and two
runs of the base as controls.

## Screening

On GitHub (`screen.yml`), 400 pairs a run against `ice-and-fire-v045` at
CodinGame's speed and time, all on the same maps (seed 210): runs
50565787156, 50566422623, 50566868132 and 50567417141 (i01 to i32),
50567489362 (the controls). No faults in any run.

The controls, the base twice, score +27.0 [+8.1, +46.0] and +13.0 [−7.1,
+33.3]; the 32 runs average −11.3 (from −57.0 to +33.1). Main effects, each
the high level less the low one, with the standard error from the games'
binomial noise (3.7):

| Factor | Low → high | Effect | z |
|---|---|---:|---:|
| cells weight | −15% → +15% | +10.3 | +2.74 |
| `KILL_THREAT_PCT` | 15 → 35 | +9.8 | +2.61 |
| income weight | −15% → +15% | +9.6 | +2.56 |
| gold weight | −15% → +15% | +7.7 | +2.06 |
| units weight | −15% → +15% | −7.3 | −1.94 |
| wall weight | −15% → +15% | +6.5 | +1.73 |
| `LEVEL2_DISCOUNT` | 10 → 20 | +5.1 | +1.37 |
| `CUT_THREAT_QUARTERS` | 3 → 5 | −4.3 | −1.15 |
| strong units weight | −15% → +15% | −4.1 | −1.10 |
| idle units weight | −15% → +15% | −3.7 | −0.98 |
| mines weight | −15% → +15% | −3.0 | −0.79 |
| towers weight | −15% → +15% | +2.1 | +0.55 |
| threatened cells weight | −15% → +15% | −1.6 | −0.42 |
| `REPLY_CLIMBS` | 1 → 2 | −0.6 | −0.16 |
| shape weight | −15% → +15% | −0.3 | −0.07 |

The runs spread more than the games' noise alone (residual sd 26.2 against
10.6): the factors interact, which the main effects of this design leave
out, so a step along them needs its own screening (E212). More weight on
the material (cells, income, gold) and a larger kill threat lead; the
second reply climb has no effect against v045, as in E209.

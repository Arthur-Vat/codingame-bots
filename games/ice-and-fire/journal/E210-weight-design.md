---
id: E210
date: 2026-12-20
pull_request: "#NN"
parent: ice-and-fire-v046
hypothesis: v046 added terms (the cut and kill threats) that shift the balance of the evaluation's other weights; a screening design over 11 weights and 4 constants, played against `ice-and-fire-v045` rather than against v046 itself, finds which way each should move.
change: "Each of 32 runs moves 15 factors at once: the weights of gold, income, cells, units, towers, shape, strong units, idle units, threatened cells, mines and wall by ±15% (in `WEIGHTS` and `PHASE_WEIGHTS` alike), `CUT_THREAT_QUARTERS` 3 or 5, `KILL_THREAT_PCT` 15 or 35, `REPLY_CLIMBS` 1 or 2, `LEVEL2_DISCOUNT` 10 or 20."
release: none
sprt: none
elo: none
pairs: none
full_time: none
decision: pending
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

---
id: E166
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: In the CodinGame games, zasmu kills 27% of our unguarded level-1 units at the front at its next turn (we kill 15% of its), mostly by cutting off one-cell tips; counting the units that can be killed next turn in the evaluation should make the bot keep fewer units where they die and set up more kills of its own.
short: "Counting the units that can be killed at the next turn (charging our own, crediting the enemy's) keeps fewer of our units where they die and sets up more kills, and beats `ice-and-fire-v044`"
change: A term charges a share of the training cost of a side's units that the enemy can take or cut off at its next turn, and credits a share of the enemy's; every switch is off by default.
release: none
sprt: not run: no variant above the noise in screening
elo: pending
pairs: pending
full_time: pending
screening: "no variant above the noise in screening (e50max −1.3, e15 −1.7, the control −6.5, e25 −13.0, d20L1 −12.6; 800 pairs each)"
decision: dropped
cg_rank: not reported
---

## Switches (`games/ice-and-fire/bots/plan/src/eval.rs`)

- `RISK_SHARE`: the share (percent) of the training cost of our own units at risk that is charged.
- `RISK_ENEMY_SHARE`: the share of the enemy's units at risk that is credited.
- `RISK_DIRECT`: a unit is at risk when the enemy can take its cell (the cells of `exposed`).
- `RISK_CUT`: also when taking one such cell cuts it off from its HQ.
- `RISK_MAX_LEVEL`: only units up to this level count.
- `RISK_MAX`: only the costliest unit at risk counts, not their sum.
- `RISK_FROM`: the game turn from which the term counts.

## Local games against `ice-and-fire-v044`

200 pairs a seed, 2 games at a time on a 4-core container (not CodinGame's speed). Seed 91, then seed 101 where played.

| Variant | Change | Elo over v044 [95%] |
|---|---|---|
| ctl166 | none | 0.0 [-16.0, +16.0]; -5.2 [-24.2, +13.7] |
| d50 | own and enemy units on cells taken next turn, 50% | -61.4 [-94.8, -29.1] |
| c50 | own and enemy units cut off, 50% | -61.4 [-94.0, -29.9] |
| c50L1 | the same, level 1 only | -22.6 [-49.8, +4.3] |
| d20L1 | d50 at 20%, level 1 only | +3.5 [-27.4, +34.4] |
| e15 | enemy's units on cells we take next turn, 15% | -5.2 [-35.6, +25.1] (seed 101) |
| e25 | the same, 25% | +41.9 [+11.4, +73.0]; -6.9 [-36.0, +22.0] |
| e35 | the same, 35% | -19.1 [-50.4, +11.8] (seed 101) |
| e50 | the same, 50% | -6.9 [-36.0, +22.0] |
| e50c | e50 and the enemy's units we cut off | -17.4 [-49.2, +14.1] |
| e50max | e50, the costliest unit only | +22.6 [-6.7, +52.3]; -8.7 [-38.7, +21.2] |
| e25max | e25, the costliest unit only | 0.0 [-29.4, +29.4] (seed 101) |
| e50o20 | e50 and 20% of our own units at risk | -3.5 [-34.0, +27.0] |
| e50f9 | e50 from turn 9 | -40.1 [-69.8, -11.0] |

Charging our own units makes the bot passive. The search scores a plan at the start of our next turn, after the enemy's modelled reply, when the units the term counts can still be moved or guarded. In d50's games (seed 91, turns 9 to 12) the bot keeps 2.54 units next to enemy land a turn instead of 3.00, and half as many of level 2 or 3. It takes 0.54 cells a turn instead of 0.69, and its unguarded level-1 units at the front are lost more often (19.4% instead of 16.1%). Crediting the enemy's units at risk is level with the control locally. The local games are noisy (the same control gave +12.2 and 0.0 on seed 91 in two runs), so the enemy credit goes to a screening on GitHub's calibrated runners.

## Screening on GitHub

[Run 50322526830](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50322526830): 800 pairs per variant against `ice-and-fire-v044` on 4 calibrated runners each, at CodinGame's speed, on the run's own maps, without faults. The variants are commits of this branch.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E166 | control | -6.5 [-14.0, +0.9] |
| E166 | e15 | -1.7 [-16.8, +13.3] |
| E166 | e25 | -13.0 [-28.2, +2.1] |
| E166 | e50max | -1.3 [-15.7, +13.1] |
| E166 | d20L1 | -12.6 [-27.6, +2.4] |

No variant beats the control by more than the noise: e15 and e50max are about 5 above it, e25 (+41.9 on one local seed) and d20L1 about 6 below it.

Dropped: no variant beats the control by more than the noise. The code stays reachable on `claude/archive` (ADR 0065).

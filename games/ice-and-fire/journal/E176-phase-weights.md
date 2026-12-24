---
id: E176
date: 2026-12-18
pull_request: "#496"
parent: ice-and-fire-v044
hypothesis: v044's weights were fitted and tuned over whole games, while game turns 5 to 15 (the land race and the first contact) ask for other trade-offs: there zasmu ends with more cells and more units than v044 (E172), and v044 spends its gold on towers where zasmu trains. Weights of their own for that phase, one term changed at a time, find a direction that beats ice-and-fire-v044.
short: "Weights of their own in game turns 5 to 15, one term changed at a time, beat `ice-and-fire-v044`"
change: `PHASE_WEIGHTS` replace `WEIGHTS` in the evaluation of positions of game turns 5 to 15 (`PHASE`); one term changed a variant.
release: ice-and-fire-v045
shipped_with: E189
sprt: accepted
elo: +28.5 [+11.7, +45.5]
pairs: 720
full_time: +28.5 [+11.7, +45.5]
screening: "judged in E189's candidate; its switch ships at v044's weights; screening of its variants: −8.7 to +7.8 (400 pairs each)"
decision: promoted (#496)
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) for work on game turns 5 to 15 at several levels; this is the level of the evaluation's weights. E172 found the unit weight at 75 rather than 86 +9.6 Elo over the whole game, twice; the other terms were last tuned for whole games (E116, E120).

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps. The term, v044's weight and the phase's.

| Variant | Term | `WEIGHTS` | `PHASE_WEIGHTS` |
|---|---|---|---|
| g60p | gold | 82 | 60 |
| i135p | 3 × income | 110 | 135 |
| c150p | 4 × active cells | 124 | 150 |
| u75p | units by training cost | 86 | 75 |
| id90p | idle units | 126 | 90 |
| th90p | threatened cells | 121 | 90 |

## Screening

Run [50401372799](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50401372799), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E176 | g60p | +6.5 [-8.1, +21.2] |
| E176 | i135p | +0.4 [-14.3, +15.2] |
| E176 | c150p | +2.2 [-12.2, +16.6] |
| E176 | u75p | +3.9 [-10.7, +18.5] |
| E176 | id90p | +7.8 [-6.1, +21.8] |
| E176 | th90p | -8.7 [-22.7, +5.3] |

No variant stands out of the noise. The search plays from game turn 7 (`HANDOVER_TURN`), so the phase's weights act in game turns 7 to 15 only. u75p (+3.9) keeps about half of u75's +9.6 over whole games (E172), within noise.

The switch ships in E189's candidate `ice-and-fire-v045` with `PHASE_WEIGHTS` equal to `WEIGHTS`, so it changes no move until a later step sets weights of its own for these turns.

E189's candidate `ice-and-fire-v045`, which carries this change, was accepted by its SPRT against `ice-and-fire-v044`: +28.5 [+11.7, +45.5] over 720 pairs ([E189](E189-stack.md)).

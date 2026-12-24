---
id: E188
date: 2026-12-19
pull_request: "#496"
parent: ice-and-fire-v044
hypothesis: A designed experiment on 15 constants of the opening, the handover to the search and the evaluation's level-1, mine and idle terms, all moved at once, measures each one's effect on game results, and the constants moved along the measured effects beat `ice-and-fire-v044`.
short: "A designed experiment on 15 constants of the opening, the handover to the search and the evaluation's level-1, mine and idle terms, all moved at once, measures each one's effect on game results, and the constants moved along the measured effects beat `ice-and-fire-v044`"
change: Each run of the design sets 15 constants of the plan bot to a low or a high level around v044's.
release: ice-and-fire-v045
shipped_with: E189
sprt: accepted
elo: +28.5 [+11.7, +45.5]
pairs: 720
full_time: +28.5 [+11.7, +45.5]
screening: "judged in E189's candidate; design: handing over at turn 8 −73.9, every factor low +23.5"
decision: promoted (#496)
cg_rank: not reported
---

## Why

The third of E186's and E187's designs, for the constants that shape game turns 1 to 15 and
that the other two leave out: the opening's plans (E010, E034, E051, E056, E095), the game
turn at which the search takes over (E067), the level-1 cap (E141), the mines' bonus (E033,
E058) and the idle units' charge (E060). Each won a one-at-a-time screening against an older
release; the search has changed much since.

## Design

| Factor | Constant | Low | v044 | High |
|---|---|---|---|---|
| 1 | `OPENING_TURNS` | 8 | 9 | 10 |
| 2 | `OBJECTIVE.cells` | 2 | 3 | 4 |
| 3 | `OBJECTIVE.income` | 0 | 1 | 2 |
| 4 | `OBJECTIVE.reach` | 4 | 6 | 8 |
| 5 | `OBJECTIVE.cut` | 1 | 2 | 3 |
| 6 | `ORDER`'s cap | 6 | 8 | 11 |
| 7 | `OPENING_CROWD` | 1 | 2 | 3 |
| 8 | `OPENING_HORIZON` | 16 | 18 | 20 |
| 9 | `HANDOVER_TURN` | 6 | 7 | 8 |
| 10 | `SPAWN_FROM` | 8 | 9 | 11 |
| 11 | `L1_FREE` | 4 | 5 | 6 |
| 12 | `L1_OVER` | 4 | 6 | 9 |
| 13 | `MINE_PER_CELLS` (and the early mines', which equals it) | 3 | 4 | 5 |
| 14 | `EARLY_MINE_BONUS` | 4 | 6 | 8 |
| 15 | `IDLE_STEP` | 1 | 2 | 3 |

32 runs, the same resolution IV design as E187 (the 16 × 16 Sylvester Hadamard matrix's
columns 1 to 15, then folded). Two controls at v044. Each run plays 400 pairs against
`ice-and-fire-v044` on one runner, on the same maps (seed 188). The analysis is E186's.

## Results of the design

Runs [50478292008](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50478292008) (controls), [50478908488](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50478908488), [50479364690](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50479364690), [50479827490](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50479827490) and [50481746574](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50481746574): 400 pairs a
run, seed 188, no faults on either side.

Elo over `ice-and-fire-v044` of each run (o01 has every factor at its high level,
o17 every factor at its low level; the commits `E188 design run` on this branch hold each
run's constants):

| Runs | +0 | +1 | +2 | +3 | +4 | +5 | +6 | +7 |
|---|---|---|---|---|---|---|---|---|
| o01–o08 | −102.8 | −4.3 | −99.0 | −20.0 | −81.4 | −23.5 | −126.0 | +11.3 |
| o09–o16 | +22.6 | −48.1 | −13.0 | −57.9 | −33.1 | −78.6 | +9.6 | −70.4 |
| o17–o24 | +23.5 | −56.1 | −31.4 | −53.4 | −51.6 | −51.6 | +8.7 | −65.9 |
| o25–o32 | −103.7 | −16.5 | −115.2 | −13.0 | −86.0 | −3.5 | −100.0 | +20.9 |

The controls scored −0.9 and +6.1. The 32 runs average −44.0 Elo (standard
deviation 44.1).

Main effects (the mean Elo of a factor's high runs less that of its low runs, over the whole
fold-over):

| Factor | Effect |
|---|---|
| `HANDOVER_TURN` | −73.9 |
| `OPENING_HORIZON` | −19.8 |
| `IDLE_STEP` | −19.7 |
| `L1_OVER` | −12.8 |
| `EARLY_MINE_BONUS` | −10.9 |
| `OPENING_CROWD` | −9.2 |
| `L1_FREE` | +8.7 |
| `OBJECTIVE` reach | +6.7 |
| `OPENING_TURNS` | +5.3 |
| `OBJECTIVE` cut | −2.1 |
| `SPAWN_FROM` | +1.2 |
| `ORDER` cap | −1.1 |
| `OBJECTIVE` income | +0.9 |
| `MINE_PER_CELLS` | +0.9 |
| `OBJECTIVE` cells | +0.8 |

The standard error of an effect is 4.2 (residual spread 19.4 against a run's noise of 12:
some interactions). Handing over to the search at game turn 8 rather than 6 costs about 74
Elo, far more than anything else; a shorter opening horizon, a smaller idle step, a smaller
charge for extra level-1 units and a smaller early mine bonus gain 10 to 20 each. Every
factor at its low level (o17) scored +23.5, the best run.

E189's stack screened the step (round 2): handing over at turn 6 alone lost there (−12.2
against the stack's +2.2 in the same run), and at turn 5 more (−26.5), so turn 8's large
loss does not mean that earlier is better than 7. With the other significant factors at
their good level the step gained (+11.7 at turn 6, +8.7 at turn 5), and every factor at its
low level, o17's corner, scored +17.8: on two bases, o17's corner is ahead of v044's
values. It is followed in E189.

E188's low corner ships in E189's candidate `ice-and-fire-v045` (variant `loi`).

E189's candidate `ice-and-fire-v045`, which carries this change, was accepted by its SPRT against `ice-and-fire-v044`: +28.5 [+11.7, +45.5] over 720 pairs ([E189](E189-stack.md)).

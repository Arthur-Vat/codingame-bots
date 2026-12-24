---
id: E185
date: 2026-12-19
pull_request: "#496"
parent: ice-and-fire-v044
hypothesis: Counting a position where the side to act can already pay for its chain of trainings to the other's HQ as won, rather than as a standing threat, makes the search set up such wins and stop fearing a threat it would answer by winning first, and beats `ice-and-fire-v044`.
short: "Counting a position where the side to act can already pay for its chain of trainings to the other's HQ as won, rather than as a standing threat, makes the search set up such wins and stop fearing a threat it would answer by winning first, and beats `ice-and-fire-v044`"
change: The plan bot's evaluation gives `WIN_FIRST` points to the side to act when `can_take_hq_now` (new in the tactics crate) finds it can pay now for its chain to the other's HQ, and leaves out the shared evaluation's threat on that side's HQ, which assumes it passes.
release: ice-and-fire-v045
shipped_with: E189
sprt: accepted
elo: +28.5 [+11.7, +45.5]
pairs: 720
full_time: +28.5 [+11.7, +45.5]
screening: "judged in E189's candidate; screening: w1k +5.9, wf +5.2, wq −0.9 (1,600 pairs each)"
decision: promoted (#496)
cg_rank: not reported
---

## Why

E184 explains how the HQ race shows in the deep step's candidates (E155's study run
49272006400): in game turns 10 to 25, today's choice leaves a threat on our HQ a turn
later in 492 positions where the teacher's does not. Reading the shared evaluation for it
showed a second gap. When `seat` is to act, the evaluation takes `WIN / 2` if the
opponent, after `seat` passes and the opponent's start of turn, could pay for a chain to
`seat`'s HQ. It never asks whether `seat` itself, to act, can pay now for its own chain
to the opponent's HQ: then it takes that HQ this turn and wins, whatever the opponent
could do next. v044 counts that chance only through the standing threat (at most about
100 points) and the pressure term. At the leaves of today's search (after the
opponent's reply, us to act) a plan that leaves us a forced win next turn therefore
scores like any other, and a race we win by moving first scores `−WIN / 2` when the
opponent could pay too. The deep step sees both, by searching our next turn.

## Variants

All against v044, the run's own maps.

| Variant | `WIN_FIRST` |
|---|---|
| wf | `WIN / 2` (500,000 points: the threat's size) |
| wq | `WIN / 4` |
| w1k | 1,000 points |

## Screening

[Run 50470042283](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50470042283), 1,600 pairs per variant over 2 shards, the run's own maps, no faults on either side.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E185 | wf | +5.2 [−0.5, +10.9] |
| E185 | wq | −0.9 [−6.8, +5.0] |
| E185 | w1k | +5.9 [+0.1, +11.6] |

Small and close to zero: the three variants differ only in the size of the bonus, and their
mean is about +3. The intervals are narrower than usual for 1,600 pairs (about ±6 against
±10), probably because the change acts in few games (not measured). Kept as a
possible small part of a combined candidate (w1k), to be measured again inside it.

E189's candidate `ice-and-fire-v045`, which carries this change, was accepted by its SPRT against `ice-and-fire-v044`: +28.5 [+11.7, +45.5] over 720 pairs ([E189](E189-stack.md)).

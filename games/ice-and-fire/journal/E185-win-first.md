---
id: E185
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v044
hypothesis: Counting a position where the side to act can already pay for its chain of trainings to the other's HQ as won, rather than as a standing threat, makes the search set up such wins and stop fearing a threat it would answer by winning first, and beats `ice-and-fire-v044`.
change: The plan bot's evaluation gives `WIN_FIRST` points to the side to act when `can_take_hq_now` (new in the tactics crate) finds it can pay now for its chain to the other's HQ, and leaves out the shared evaluation's threat on that side's HQ, which assumes it passes.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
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

---
id: E182
date: 2026-12-19
pull_request: "#496"
parent: ice-and-fire-v044
hypothesis: Exact speed-ups of v044's evaluation, engine and cost floods, which leave every answer unchanged, let the search try more plans in CodinGame's time and beat `ice-and-fire-v044`.
short: "Exact speed-ups of v044's evaluation, engine and cost floods, which leave every answer unchanged, let the search try more plans in CodinGame's time and beat `ice-and-fire-v044`"
change: 13 speed-ups of the evaluation (side parts and unit counts computed once, idle units counted until all are seen, the weakness cache keyed on the joints near the enemy, a cheaper cache slot), of the shared cost floods (bucketed, stopping at the goal), of the engine (captures' cell tests, incomes kept at a start of turn), of the opponent's replies (one start of its turn for all) and of the cut finder's hasher.
release: ice-and-fire-v045
shipped_with: E189
sprt: accepted
elo: +28.5 [+11.7, +45.5]
pairs: 720
full_time: +28.5 [+11.7, +45.5]
screening: "judged in E189's candidate; screening: +3.5 [−3.8, +10.7] (1,600 pairs)"
decision: promoted (#496)
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) for work at several levels, this being the second direction
(D2): time. More time is worth much to v042's search (E156: half the time −62 Elo, twice the
time +38), and E157's exact speed-ups (about 30% faster) passed their SPRT at +8.4. A
callgrind profile of v044 on 8 positions put the cost floods (14%), the engine's `apply`
(14%) and the evaluation's weakness (13%) first.

## Change

An `implementer` agent made the speed-ups, one commit each (`perf(ice-and-fire): ...` on
this branch), each checked to answer as v044 on the speed bank. A last commit keeps clippy
clean (two reference functions now used only by the tests and the analysis).

## Checks

- Same answers as v044 on the 200 positions of `bots/plan/speed-bank.txt`, at 600 and at
  2,000 tries (`speed --answers` on v044, `--expect` on this branch, both exit 0).
- Time on that bank at 600 tries, 9 runs of each build interleaved on one machine (a session's
  machine, noisy): median 1,655.5 ms for v044 and 1,309.4 ms for this branch, −20.9%.
- The engine's tests pass, among them its parity with the referee on thousands of random
  games; the arena judges with the referee, which is unchanged.
- `cargo fmt`, clippy with and without `analysis`, the tests of the engine, the tactics and
  the plan bot; the bundle is 69,595 characters and compiles alone.

## Screening

[Run 50475255309](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50475255309), the branch at `0195c58f1` (the
speed-ups before the clippy commit, which changes no answer), 1,600 pairs over 2 shards, the
run's own maps, no faults on either side.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E182 | fast | +3.5 [−3.8, +10.7] |

A small gain, less than E157's +8.4 for its 30%, within noise of it. The search often stops
at its cap of 32 climbs before its time (E117), so a faster search gains mostly in the lean
deep step's free time (E120). Kept for a combined candidate: it changes no answer and costs
nothing.

E189's candidate `ice-and-fire-v045`, which carries this change, was accepted by its SPRT against `ice-and-fire-v044`: +28.5 [+11.7, +45.5] over 720 pairs ([E189](E189-stack.md)).

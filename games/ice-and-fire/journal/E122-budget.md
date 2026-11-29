---
id: E122
date: 2026-11-29
pull_request: "none yet"
parent: ice-and-fire-v036
hypothesis: Our CodinGame timeouts are stalls of CodinGame's machine landing on turns that run to the 45 ms limit; a turn that ends earlier (a budget of 43 or 41 ms, or a deep step that stops 4 ms before the limit) times out less often, at a cost in search small enough to keep its strength against ice-and-fire-v036.
change: The turn's budget `BUDGET_MS` lowered from 45, or the free-time deep step stopped `LEAN_MARGIN_US` before the turn's hard limit (a new switch, 0 in v036).
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

v035 lost 7 of its 160 CodinGame ranking games to a timeout of ours, v034 4
of 159. A reproduction (2026-11-29) rebuilt 53 CodinGame and 38 arena
timeouts with our engine and timed each position 50 times: no step of the
search overruns by itself (median 42 to 43 ms, 99th percentile 45 to 46,
0.05 to 0.1% of runs above 50 ms at CodinGame's time scale), and the slow
runs are one-off stalls of 20 to 45 ms in a different phase each time. In
CodinGame's own logs, the share of our busy turns at 50 ms or more without a
timeout rose from 0.04% (v029, 2026-11-19) to 0.57% (the same v029,
2026-11-20), and has stayed near 0.5% since. In turns 7 to 9, where the
free-time deep step (E120) ran in 88% of turns, turns end at the 45 ms hard
limit and leave 5 ms of margin rather than 8.5. The owner chose
(2026-11-29, "Screen lower budgets") to screen lower budgets.

## The change

On the branch `claude/ice-and-fire-e122-budget`: in
`bots/plan/src/search.rs`, `LEAN_MARGIN_US`, the deep step's own hard limit
that much before the turn's (0 in v036, answers unchanged); the variants set
it or `BUDGET_MS` in `bots/plan/src/main.rs`.

## Screening

Pending. Screenings cannot reproduce CodinGame's stalls: they measure what
the lost search costs, not the timeouts saved, which only a ranking on
CodinGame shows.

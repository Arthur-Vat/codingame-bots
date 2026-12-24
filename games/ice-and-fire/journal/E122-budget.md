---
id: E122
date: 2026-11-29
pull_request: "#420"
parent: ice-and-fire-v036
hypothesis: Our CodinGame timeouts are stalls of CodinGame's machine landing on turns that run to the 45 ms limit; a turn that ends earlier (a budget of 43 or 41 ms, or a deep step that stops 4 ms before the limit) times out less often, at a cost in search small enough to keep its strength against ice-and-fire-v036.
short: "A turn that ends earlier (budget 43 or 41 ms, or the deep step 4 ms before the limit) times out less on CodinGame and keeps the strength of `ice-and-fire-v036`"
change: The turn's budget `BUDGET_MS` lowered from 45, or the free-time deep step stopped `LEAN_MARGIN_US` before the turn's hard limit (a new switch, 0 in v036).
release: none
sprt: not run: m4 goes into the next candidate, whose SPRT judges it
elo: none
pairs: none
full_time: none
screening: "budgets 43 −9.4 and 41 −9.1, the deep step 4 ms early −2.4 (control +0.9; 3,200 pairs each); the last goes into the next candidate"
decision: pending
cg_rank: not reported
---

## Why

v035 lost 7 of its 160 CodinGame ranking games to a timeout of ours, v034 4
of 159. A reproduction (2026-11-29, in a session's scratch work, not
committed: the figures of this paragraph are its) rebuilt 53 CodinGame and 38 arena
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

Screenings cannot reproduce CodinGame's stalls: they measure what the lost
search costs, not the timeouts saved, which only CodinGame shows. Against
`ice-and-fire-v036`, 3,200 pairs a variant, 5 shards, at CodinGame's real
limits
([run 46244767715](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46244767715)):

| Variant | What | Elo over v036 [95%] | Median answer, variant / v036 |
| --- | --- | ---: | --- |
| `control` | off | +0.9 [−4.4, +6.1] | the same |
| `b43` | budget 43 ms | −9.4 [−15.4, −3.5] | about 1.5 ms less |
| `b41` | budget 41 ms | −9.1 [−15.4, −2.9] | about 2.5 ms less |
| `m4` | deep step ends 4 ms before the limit | −2.4 [−8.3, +3.5] | about 0.5 ms less |

Commits: `control` `644383d`, `b43` `3570cf4`, `b41` `409b800`, `m4`
`76d304f`. Faults: two timeouts of v036 in `b43`'s games, none else.

## Where CodinGame's long turns are

In the collected CodinGame games (our stderr, from game turn 7), a turn whose
search stopped at its 32-climb cap left time free; with v034 such a turn
almost never ran long, with E120's deep step (v035, v036) it runs to the
limit:

| Release | Turns stopped at the cap | of them 50 ms or more | Turns stopped by the clock | of them 50 ms or more |
| --- | ---: | ---: | ---: | ---: |
| v034 | 3,527 | 0.06% | 3,724 | 0.70% |
| v035 | 1,369 | 0.80% | 2,060 | 0.78% |
| v036 | 457 | 0.88% | 658 | 0.76% |

Over both kinds of turn, 0.39% of v034's turns took 50 ms or more (28 of
7,251) and 0.79% of v035's (27 of 3,429): about twice as many, as the ranking
timeouts were (4 of 159 games, then 7 of 160). The rise is in the turns
that stopped at the cap, where the deep step runs, which fits the deep step
as its cause, though nothing here proves it.

## Decision

The owner chose (2026-11-29, "Carry m4 into next release") to drop the lower
budgets and to build the next candidate with `m4` (`LEAN_MARGIN_US` 4,000)
included, its SPRT judging both, and the next ranking's timeouts counted
against v035's 7 of 160 and v036's. The switch is on the branch
`claude/ice-and-fire-e122-budget` (commit `644383d`, off; `m4` is `76d304f`),
not yet on `main`: the next candidate's branch takes it from there.

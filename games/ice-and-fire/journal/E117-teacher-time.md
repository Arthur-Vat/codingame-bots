---
id: E117
date: 2026-11-28
pull_request: "#415"
parent: ice-and-fire-v034
hypothesis: Our search given much more time, with its caps scaled with it, is a much stronger bot that later work can learn from (a teacher), and 1,000 climbs at CodinGame's time beat ice-and-fire-v034 by using the time the cap of 32 climbs leaves.
short: "Our search with much more time and caps scaled with it is a much stronger offline teacher, and 1,000 climbs at CodinGame's time beat `ice-and-fire-v034`"
change: Three switches, off in every release: `THINK_SCALE` (the turn's time multiplied), `CAP_SCALE` (the climbs, the reply tries, the reply memory and the reply cuts multiplied) and `REPLY_CUT_EXTRA` (the opponent's cuts in its replies longer by that many cells); and, on the experiment's branch only, a screening input `extra_tolerance_ms` that gives a slower bot room without telling the baseline.
release: none
sprt: not run: a measure, the teacher offline
elo: none
pairs: none
full_time: none
screening: "a measure (10 times the time and caps +23.3, 3 times +17.6, 1,000 climbs −0.9; control −2.2; 1,600 pairs each)"
decision: dropped
cg_rank: none
---

## Why

The owner asked (2026-11-28) for "a much stronger offline bot to learn
from": cleaner labels for the weight fit (E116), deeper scores as targets,
moves to copy. The simplest teacher is our own search with more time.
Nobody had measured how much stronger more time makes it.

## The change

On the branch `claude/ice-and-fire-e117-teacher` (from `main`), in
`bots/plan/src/main.rs` and `bots/plan/src/search.rs`, the three switches
above. The screening workflow gained `extra_tolerance_ms`: milliseconds
added to the calibrated tolerance, told to no bot, so that a variant that
thinks longer than CodinGame allows is not timed out while the baseline
keeps its own budget. That input stays on the experiment's branch (it was
left out of #413); it would come to `main` in a pull request of its own,
with tests, if a teacher were used again.

## Where the time goes

A first screening of time alone (3 and 10 times, caps unchanged) was
stopped: logging why each turn's search stops, in two local pairs at
CodinGame's speed (time scale 0.548), from game turn 7:

| Time | Turns | At the 32-climb cap | Out of forced starts | On time | Median climbs | Median tries |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 time | 63 | 25 | 6 | 32 | 25 | 758 |
| 10 times | 93 | 70 | 21 | 2 | 32 | 1,056 |

At 10 times the climb cap or the forced starts end 98% of the turns (the
cap alone 70 of 93), so more time alone measures
little; the reply memory (8) was full in 86 of the 93 turns.

## Screening

Against `ice-and-fire-v034`, 1,600 pairs a variant, 5 shards, extra
tolerance 10,000 ms
([run 46158259035](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46158259035)):

| Variant | Time | Caps | Reply cuts | Elo over v034 [95%] |
| --- | ---: | ---: | ---: | ---: |
| `control` | 1 | 1 | +0 | −2.2 [−7.9, +3.5] |
| `c1000` | 1 | 1,000 climbs | +0 | −0.9 [−8.5, +6.7] |
| `tk3` | 3 | 3 | +1 | +17.6 [+7.3, +27.9] |
| `tk10` | 10 | 10 | +2 | +23.3 [+12.4, +34.1] |

Commits: `control` `2072214`, `c1000` `4d05f00`, `tk3` `26b8fa9`, `tk10`
`9a6dad3`. No fault. tk10 answered in 43 to 75 ms on its median turn
(v034 about 20): in a local game it still ended 40 of 54 turns out of first
actions to start from, not on time.

## What was learned

Dropped. Ten times our search buys about +23 Elo: wider search runs out of
starts rather than of time, and more of the same climbs, replies and cuts
barely helps. It is no use to the release either: 1,000 climbs at
CodinGame's time gave nothing. This turned the teacher towards depth
(E118). The switches came to `main`, off, with E120 (#413); the screening
input stays on the branch (commit `04253066`, the switches off).

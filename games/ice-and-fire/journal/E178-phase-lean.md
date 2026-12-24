---
id: E178
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: In game turns 5 to 15 a plan's worth shows in the next turn (the land it opens, the units it brings within reach of the front), which a one-turn search misses. A two-turn check of the best candidates in every turn of that phase, paid for with part of today's search, beats ice-and-fire-v044, though over whole games it did not pay (E119, E120).
short: "A two-turn check of the best plans in every one of game turns 5 to 15 beats `ice-and-fire-v044`"
change: `PHASE_LEAN` replaces `LEAN_DEPTH` (v044: 2 candidates, their 2 worst replies, a whole turn search at each leaf, in free time only) in game turns 5 to 15.
release: none
sprt: not run: within noise in screening
elo: pending
pairs: pending
full_time: pending
screening: "within noise in screening, none above zero (f3x −2.2, l2t −4.8)"
decision: dropped
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) for work on game turns 5 to 15 at several levels, among them planning two turns ahead within CodinGame's time. E119 forced the lean deep step in every turn: 3 candidates × 3 replies with a climb at each leaf, today's search at 50%, +5.4 [−4.6, +15.5] over v034; others lost. Over the phase alone the trade may differ.

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps; the deep step in game turns 5 to 15 only.

| Variant | Today's search | Candidates × replies | Leaf | Free time only |
|---|---|---|---|---|
| l3c | 50% | 3 × 3 | climb | no |
| l4c | 60% | 4 × 2 | climb | no |
| l2t | 60% | 2 × 2 | whole search | no |
| f3x | 100% | 3 × 2 | whole search, or a climb when short | yes |

## Screening

[Run 50403025410](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50403025410), 800 pairs per variant, 2 shards, no faults on either side.

| Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|
| l3c | −6.1 [−19.8, +7.6] |
| l4c | −5.6 [−20.0, +8.7] |
| l2t | −4.8 [−13.5, +3.9] |
| f3x | −2.2 [−15.2, +10.9] |

All four are within noise and none is above zero. A two-turn check that fits within 50 ms, forced in turns 5 to 15, does not gain: the time it takes from today's search costs about what its foresight brings.

Dropped: none of the four is above zero. The code stays reachable on `claude/archive` (ADR 0065).

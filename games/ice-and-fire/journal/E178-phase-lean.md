---
id: E178
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: In game turns 5 to 15 a plan's worth shows in the next turn (the land it opens, the units it brings within reach of the front), which a one-turn search misses. A two-turn check of the best candidates in every turn of that phase, paid for with part of today's search, beats ice-and-fire-v044, though over whole games it did not pay (E119, E120).
change: `PHASE_LEAN` replaces `LEAN_DEPTH` (v044: 2 candidates, their 2 worst replies, a whole turn search at each leaf, in free time only) in game turns 5 to 15.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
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

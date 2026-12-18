---
id: E173
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: Our search foresees 92% of the units zasmu cuts off or kills at game turns 8 to 11 and accepts the loss, because the evaluation after the reply values a lost level-1 unit at about 5 points. Taking a share of the training cost of the units a modelled reply removes from that reply's score should make the search avoid those losses, without making trainings cheaper as heavier units (E172) would.
change: `KILL_SHARE`, in percent: each modelled reply's evaluation (the plan's worst reply, the damage that orders the replies, and the final choice) loses that share of the training cost of our units it removes; 50, 100 or 200.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

See E172's table: at game turns 8 to 11 of v044's CodinGame games against zasmu we lost 220 units in zasmu's turns, zasmu 111 in ours; 134 of ours were cut off, and the replies our search models foresaw 203 of the 220.

Tries a ms on 922 positions (600-try searches): 117.8 and 118.7 for v044's setting, 117.3 and 118.0 at 100.

## Variants

All against v044, 800 pairs each over 2 shards, the run's own maps.

| Variant | `KILL_SHARE` |
|---|---|
| k50 | 50 |
| k100 | 100 |
| k200 | 200 |

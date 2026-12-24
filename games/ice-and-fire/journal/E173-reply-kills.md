---
id: E173
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: Our search foresees 92% of the units zasmu cuts off or kills at game turns 8 to 11 and accepts the loss, because the evaluation after the reply values a lost level-1 unit at about 5 points. Taking a share of the training cost of the units a modelled reply removes from that reply's score should make the search avoid those losses, without making trainings cheaper as heavier units (E172) would.
short: "Counting against each modelled reply a share of the training cost of the units it kills keeps our units out of the cuts our search foresees and accepts, and beats `ice-and-fire-v044`"
change: `KILL_SHARE`, in percent: each modelled reply's evaluation (the plan's worst reply, the damage that orders the replies, and the final choice) loses that share of the training cost of our units it removes; 50, 100 or 200.
release: none
sprt: not run: loses in screening
elo: pending
pairs: pending
full_time: pending
screening: "loses in screening, more with the charge (k100 −20.9, k200 −95.3)"
decision: dropped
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

## Screening

Run [50386540046](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50386540046), on the run's own maps. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E173 | k50 | +0.9 [-13.1, +14.9] |
| E173 | k100 | -20.9 [-36.0, -5.8] |
| E173 | k200 | -95.3 [-111.0, -79.9] |

Charging a plan for the units the worst reply would take loses, the more the larger the charge. With E172, keeping our units alive is not worth what it costs: the units v044 loses in the opponent's turn seem mostly the price of the land it takes.

Dropped: charging a plan for the units the worst reply takes loses. The code stays reachable on `claude/archive` (ADR 0065).

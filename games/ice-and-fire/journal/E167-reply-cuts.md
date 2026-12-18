---
id: E167
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: In v044's CodinGame games against zasmu, 8.4% of the training cost of our units that zasmu kills at turns 9 to 16 is killed by replies our search does not model; modelling more of the opponent's cuts, alone or two at once, should foresee them and keep those units.
change: The opponent's replies hold its best 6 or 12 cuts instead of 3 (`REPLY_CUTS`), and a reply made of its two best cuts it can pay together, among its best 6 (`PAIR_POOL`).
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Offline check on the CodinGame games

A scratch analysis mode replays every turn of v044's 102 CodinGame games against zasmu. For each of our turns it takes the replies our search models for the plan we played and compares them with zasmu's actual reply, unit by unit. Turns 9 to 16, in training cost of our units killed (9,370 in all):

| Variant | Not foreseen | zasmu's reply worse than every modelled one | Replies modelled per plan | Tries a ms (600-try searches) |
|---|---|---|---|---|
| v044 (3 cuts) | 8.4% | 12.6% | 12.1 | 118.9 |
| 6 cuts | 5.9% | 11.8% | 14.4 | 118.3 |
| pair of cuts | 8.1% | 12.5% | 12.7 | 116.7 |
| both | 5.5% | 11.8% | 14.9 | 101.8 |

The same check found that our search foresees 91% of the units zasmu kills at turns 9 to 16, and that 72% of them had just been moved or trained there by our plan, a trade the search chose (zasmu's own: 77%). Played on for three turns by our bot on both sides, these trades gain cells and income over the same plan without them, and zasmu punishes them no harder than our bot does. So E167 targets only the small unforeseen part.

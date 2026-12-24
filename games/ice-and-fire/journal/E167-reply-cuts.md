---
id: E167
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: In v044's CodinGame games against zasmu, 8.4% of the training cost of our units that zasmu kills at turns 9 to 16 is killed by replies our search does not model; modelling more of the opponent's cuts, alone or two at once, should foresee them and keep those units.
short: "Modelling more of the opponent's cuts in its replies (6 or 12 instead of 3, or its two best together) foresees more of the units it can kill and keeps them, and beats `ice-and-fire-v044`"
change: The opponent's replies hold its best 6 or 12 cuts instead of 3 (`REPLY_CUTS`), and a reply made of its two best cuts it can pay together, among its best 6 (`PAIR_POOL`).
release: none
sprt: not run: every interval holds zero in screening
elo: pending
pairs: pending
full_time: pending
screening: "every interval holds zero in screening (rc12 +8.7, pair6 +6.1, both −7.8)"
decision: dropped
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

## Screening on GitHub

Run [50345351158](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50345351158): 800 pairs a variant over 4 shards on calibrated runners, against ice-and-fire-v044, the run's own maps. `control` is v044's search with E167's code switched off.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E167 | control | -0.0 [-8.2, +8.2] |
| E167 | rc6 | -6.9 [-19.2, +5.3] |
| E167 | rc12 | +8.7 [-3.8, +21.2] |
| E167 | pair6 | +6.1 [-4.5, +16.6] |
| E167 | both | -7.8 [-19.7, +4.0] |

Faults: one timeout for rc12 (and one for its baseline), none elsewhere. Every interval holds zero, and 6 cuts loses where 12 gains, so no trend shows: the replies modelled are not what holds the bot back at this depth of search.

Dropped: every interval holds zero. The code stays reachable on `claude/archive` (ADR 0065).

---
id: E225
date: 2026-12-26
pull_request: none
parent: ice-and-fire-v053
hypothesis: "A search that finds replies of more kinds, and attacks its best plan while it climbs, beats `ice-and-fire-v053`."
short: "Replies of more kinds, and the best plan attacked during the climbs, beat `ice-and-fire-v053`"
change: "In progress."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: none
decision: pending
cg_rank: not reported
---

E224 found that attacking the best plan in the time left gains, and that fewer replies searched lose. This entry goes on from both.

## How far to push the attack

Settings drawn at random (run 51901996919, 80,074 games, from E224's y1, which is v053 but for the weights of the short games' scores and the near tie), all fitted together. Elo over the bot's own value, each ± 3.5 to 4.3:

| Setting | Bot's | Others |
|---|---|---|
| 40% more time | | +41.9 |
| **The best plan attacked during the climbs too, three steps every so many climbs** | never | **8: +12.6**, 4: +2.6 |
| Weight of the opponent's search | 30% | 50%: +7.6 (as in v053) |
| Weight of the plan's own score | 50% | 75%: +1.9 (as in v053) |
| Near tie, points | 7 | 12: -1.4 (as in v053) |
| Replies left unsearched below the best by | 30 | 15: +4.9, 50: +2.2 |
| Forced first actions, at most | all | 12: +4.2, 5: -0.3 |
| Plans mended in the short games too | no | yes: +3.9 |
| Cuts in the reply search | 3 | 2: +2.4 |
| Cuts offered at our first step | 8 | 14: +2.2 |
| Plans attacked before giving up | 1 | 3: -0.2 |
| Fall that starts the climbs over | 3 points | 0: -4.4, 12: -0.3 |
| Most climbs | 120 | 250: -1.6 |
| Replies remembered | 20 | 30: -3.9 |
| Plans compared by short games | 3 | 4: -7.0 |
| Their share of the time | 32% | 20%: -0.6 |
| Their searches stop at | 60% | 80%: -0.2 |

**One climb of the opponent's turn from nothing is vital, a second is worth nothing.** Two settings must be read together: how many climbs search the replies to a plan, and whether the second goes on from the second worst known reply rather than from nothing. Direct matches within the study:

| Climbs, over the bot's (one from the worst known reply, one from nothing) | Elo |
|---|---|
| From the worst known reply only | -74 ± 10 |
| From the two worst known | -78 ± 7 |
| From the worst known, two from nothing | +4 ± 10 |
| From the two worst known, one from nothing | +17 ± 10, and -5 ± 10 in the fit |

Fitted apart, "three climbs" had +29.5: it only repaired the games where the second climb did not start from nothing. Replies found from other replies are of their kind; the search needs others.

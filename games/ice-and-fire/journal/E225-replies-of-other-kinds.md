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

## Replies of more kinds

A second study from z1, v053 with one climb in eight attacking the best plan in three steps (run 51907532809, 70,778 games), each ± 3.6 to 5.2:

| Setting | z1's | Others |
|---|---|---|
| 40% more time | | +38.7 |
| First commands of the worst known replies barred from the opponent's fresh climb | none | the worst's: -3.5, three: -0.4 |
| Share of the hand-made evaluation in that climb | as elsewhere | none: -4.4, twice: -1.4 |
| An attack begins with a climb from nothing | no | yes: +0.5 |
| Best plan attacked every so many climbs | 8 | never: -2.9, 5: -1.8, 14: -1.7 |
| Steps of an attack | 3 | 1: +2.9, 6: -0.8 |
| Mending takes out two commands at once too | no | yes: -2.3 |
| Plans mended in the short games too | no | yes: +1.1 |
| Forced first actions, at most | all | 12: -3.9 |
| Replies left unsearched below the best by | 30 | 15: +2.3, 8: +3.4 |
| Cuts in the reply search | 3 | **2: +5.2** |
| Cuts offered at our first step | 8 | **14: +6.5** |
| Weight of the opponent's search | 50% | **70%: +6.3**, 30%: -1.3 |
| Weight of the plan's own score | 75% | 50%: -3.7, 100%: +2.1 |
| Near tie, points | 12 | 7: -0.9, 20: +2.4 |
| Replies remembered | 20 | 14: -3.0 |
| Share of the time in the short games | 32% | 25%: +0.7 |
| Credit for units removed | 25% | 12%: -0.9 |

**Replies of other kinds do not gain**, however they are made: the climb from nothing already brings what is needed. The attack during the climbs, +12.6 in the first study, is worth 2.9 ± 5.1 here, 8.7 ± 3.2 in both.

Three small settings gain in every study that tried them (three each, E224's and these): 14 cuts +4.4 ± 2.2, two reply cuts +3.2 ± 2.1, replies unsearched below 15 points +3.2 ± 2.5. With the opponent's search at 70%, they make **z2**.

## Leaving tries out

Every try of six games was logged (515,566): what the action gained when last tried, and what it did to each reply then. Both together tell a try that improves the climb's best better than the last gain alone (AUC 0.905 against 0.874; a climb orders its tries by the last gain). But leaving out the tries that both call bad saves 4 to 8% of the evaluations and loses 8 to 18% of the improvements that the full passes find: not tried in games. Ordering by both is in the next study.

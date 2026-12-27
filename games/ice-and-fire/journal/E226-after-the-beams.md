---
id: E226
date: 2026-12-26
pull_request: "none yet"
parent: ice-and-fire-v054
hypothesis: "Choosing better among the plans that the search already found beats `ice-and-fire-v054`."
short: "What comes after the beams, over `ice-and-fire-v054`"
change: none yet
release: none
sprt: pending
elo: none
pairs: none
full_time: none
screening: none
decision: pending
cg_rank: none
---

## v054 against an older release

ADR 0073, decision 2 (run 52023567157, 4,000 pairs each on the same maps), over `ice-and-fire-v051`: v054 has +276.5 [+266.6, +286.8] and v053 +172.6 [+164.3, +181.0]. v053 ran out of time once.

## v054's games on CodinGame

Its release check ([surprise-by-release.md](../research/codingame/surprise-by-release.md)), on its 160 ranking games: 18% lost, large misses 4.5% of the normal plies (v053: 6.8%), foreseen large removals 3.8% (3.6%), 2 HQ threats not foreseen.

## The opponent's whole search is well set (study 9)

73,449 games of settings drawn at random, over v054's own (run 52022655866, seed 347; ± 3.6 with two values, 4.4 with three). 40% more time is worth +41.2.

| Setting | v054 | Tried | Elo |
|---|---|---|---|
| Share of the turn given to it | 5% | 3%, 10% | -2.9, +1.5 |
| The plan's usual replies searched first | no | yes | -3.0 |
| Also asked during the climbs, once this share of their time has gone | never | 60%, 85% | -2.3, +2.4 |
| The opponent's two next best plans found by it join the replies too | no | yes | -0.6 |
| Points our plan must lose to it before the climbs start over (the attack's margin too) | 3 | 1, 8 | -0.2, -1.0 |

**No value beats v054's.** Searching the usual replies first, which E225's review asked for, does not gain either.

## Why v054 lost 29 ranking games

Read by a subagent at the owner's request, on the 160 ranking games, with v054's own search at 1,400 tries, about what it has on CodinGame. *Play-outs* below are games continued with v054 on both sides, not against the real opponent.

| How the game was lost | Games |
|---|---:|
| Slowly, from turns 9 to 14 | 13 |
| One enemy turn cuts off 10 to 38 cells | 8 |
| Behind by turn 8 | 5 |
| Slowly, after turn 20 | 2 |
| Out of time on turn 13, while winning | 1 |

By opponent: ArturBieniek 7 of 31, Miek93 7 of 25, Yizhi1026 6 of 27, testing_llm 5 of 28, zasmu 4 of 24.

- **The network rates the position too well one enemy turn before the damage.** Where the score falls by 30 points or more on turns 10 to 12, our next search puts the position below what the network said in 60% of the losses, against 18% of the wins. A reply worse than all we had foreseen explains 7% (wins 2%). The eight large cuts were all foreseen, on the very turn, too late.
- **More time finds other plans, not better ones.** Ten times the tries change the choice in 34% of the turns, in losses and wins alike. By play-outs the new plan is worth +2 points of win chance [-3, +6] in the losses and -4 [-8, 0] in the wins.
- **A better plan was often found already.** Among the three or so plans that searches of various lengths find, the one a few play-outs prefer, judged by others, beats the one played by +5.5 points of win chance a decision [+3.0, +8.0] on 191 fresh turns 7 to 10. The bot cannot afford such play-outs: they need about 400 tries a turn to choose as well as it does today.
- **At turn 7 the search finds 23 points more than the network,** from both seats; at the other turns up to 10, 18 at most. The hand-made formula counts for 80% of a point until turn 8, and its charge for stuck units starts at turn 7: suspected, not verified.

*Tried and refuted in that reading:* turn 1 chosen by play-outs (-5 points), play-outs of 40 to 120 tries (no better than today's choice), a charge on level 1 trainings, new hand-made terms after turn 8.

**What follows,** in order: (1) a small fitted function of the three scores of a plan in place of the fixed weights, if it gains a point or more a decision on turns left out of the fit; (2) the study below; (3) exact speed-ups.

## How the short games choose (study 10)

Running (run 52030692771, seed 353, commit d76d149fd): the worse of the two searches counted in place of their mean; win chances that react less to a point; plans compared only when they differ enough; the turn from which stuck units are charged; the turn until which the hand-made formula counts for 80%.

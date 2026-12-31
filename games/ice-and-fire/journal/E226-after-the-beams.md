---
id: E226
date: 2026-12-26
pull_request: "#552"
parent: ice-and-fire-v054
hypothesis: "Choosing better among the plans that the search already found beats `ice-and-fire-v054`."
short: "A layer that reads neighbouring cells, and short games that share their answers, beat `ice-and-fire-v054`"
change: "A layer that reads each cell with its neighbours corrects the two networks; the answers found in each short game are tried in the others, and the opponent's once more against ours; the best plan is mended when these answers hurt it; a plan far behind is played no further; their scores count as closer to certain."
release: ice-and-fire-v055
sprt: accepted
elo: +54.7 [+29.9, +80.1]
pairs: 320
full_time: +54.7 [+29.9, +80.1]
screening: "d +77.0 [+69.4, +84.6] over 4,000 pairs"
decision: promoted
cg_rank: "Legend, 1st of 111 (1st of 962 overall), score 40.93, read 2026-12-27, after its ranking ended: submitted through the API on the owner's approval (submission 42128525, SHA-256 c6b99c929aee372363729df6216de577a5098df30a17efa9c036bf70891815af); 139 of the 171 games it had played by then won"
---

## In short

- **The bot: d.** *The correction:* one layer reads each cell with its 8 neighbours (32 units, summed over both lands and the free cells, then 16, of which 12 say something), and corrects the mean of the two networks, which hardly see what is next to what. It weighs 0.67 until turn 6, 0.4 until turn 12, 0.6 after. *Short games that share:* every answer that a search finds in one of the three games is tried in the others, against all the replies these searches know, and the opponent's answers count in each plan's own score; the opponent answers once more when ours are known. *Then:* the best plan is mended for a tenth of the time left when the answers hurt it, a plan 6 points of win chance behind is dropped, the scores of these games stand for a sharper win chance (50 points instead of 80), and the worst reply known to each plan is tried in the other games.
- **What gained,** each over v054: the correction (n: +21.6, then a, with its weights by turn: +39.0), the shared answers (c, commit 59b7d6d: +65.3), five smaller changes of the short games (d: +77.0, each worth about 1.5 to 4 in the studies, only some of them clear of zero on their own).
- **What did not gain:** the choice between the compared plans fitted to games, a slower network for that choice alone or as a teacher, plans built against a line of three turns, an output for each kind of position, more ready-made actions, corrections that are smaller, deeper, see farther, are taught in other ways or trained for longer, and searches that start from the replies found one turn down.
- **On method:** corrections this close are ranked by games only: the one trained for longer foresaw recorded games as well and lost 5 Elo.
- **The judgement of 8,000 pairs was not run:** the owner chose, on 2026-12-27, to submit at +75 or more over the 4,000 pairs of the screening, before the SPRT. The goal was +80, which the interval holds.
- **The submitted file is not the released one, but plays the same.** CI found a product that overflows in builds with debug checks, in a number used only by searches without a clock, which the bot on CodinGame never runs. The release was made again without it (SHA-256 a27eeab6d23ca00bf1915e3fb365f6d220c91fbd5083bf2d76ff6be3df0dc1ef); it gives the same answers as the submitted file in 8 games of fixed searches. **The SPRT** accepted the released file at +54.7 [+29.9, +80.1] after 320 pairs (run 52184182687, commit 0412e26), without a fault on either side. It had accepted the first file at +91.8 [+59.8, +125.5] after 240 pairs of the same maps (run 52183288402, commit b9463ab). The screening's +77.0, over 4,000 pairs, says the most.
- **Known limit:** once the last search of the short games has ended, its answers are tried in the other games without a look at the clock. The review timed 517 positions: this takes 0.3 ms at the median and 2.4 at most, so that 22 to 28 turns ended more than a millisecond after their stop, against none or one for v054. CodinGame's limit is far enough; the next release should keep time for it.
- **How the correction was trained:** `trainer/conv` on the branch `claude/ice-and-fire-e226-conv` (`near.py`, line 3 of run 52065218568, 110 minutes), written as the bot's weights by its `export.py`.

*Read below in order of time:* each section says what was known then.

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

**What followed:** a fitted function of a plan's three scores in place of the fixed weights, and the study of how the short games choose. Neither gains (below).

## How the short games choose is well set too (study 10)

90,590 games of settings drawn at random, over v054's own (run 52030692771, seed 353, commit d76d149fd; ± 3.9, time ± 3.2). 40% more time is worth +40.1.

| Setting | v054 | Tried | Elo |
|---|---|---|---|
| The two searches of a short game, in the choice | weighted (0.7 and 0.3) | the worse of the two, half way | -11.3, -3.3 |
| Points over which a score turns into a win chance | 80 | 160, 320 | -2.7, -5.9 |
| Cells, units or buildings by which the compared plans must differ | none | 8, 16 | -3.6, -38.0 |
| Turn from which stuck units are charged | 7 | 4, 10 | -2.0, -1.6 |
| Turn until which the hand-made formula counts for 80% | 8 | 6, 10 | -5.6, -9.8 |

**No value beats v054's.**

## A fitted choice between the compared plans does not gain

Five plans a turn, as the short games compare them, on 3,227 turns 4 to 18 of the bot's own games, each plan played out 4 times at about 600 tries a turn (run 52031480666, seed 402, and 679 turns of the same made here; mode `choices`, branch `claude/ice-and-fire-e226-choices`). In points of win chance a decision over the bot's own choice, on turns left out of the fit:

| Choice | Points |
|---|---|
| Three plans compared instead of five | -0.47 ± 0.41 |
| The search's own best plan, no short games | -1.96 ± 0.85 |
| Its worst reply alone, the opponent's search alone, ours alone | -1.15 ± 0.80, -0.77 ± 0.61, -0.23 ± 0.67 |
| Weights of the three scores fitted | +0.14 ± 0.34 |
| The same with more terms (the worse of two, points besides chances, distance between plans, turn) | +0.05 to +0.15, ± 0.34 at most |

The bar was 1 point. **Dropped:** the fixed weights are as good as any fit of these scores.

## What the networks miss is not in the measures tried

The owner asked (2026-12-27) whether a better network is the way, since the lost games were misjudged. On the same plans, 47 measures of the position. New to the networks: each side's best cut of up to 7 trainings at its next turn, with its gold and with 15 more, and the joints of its land. Known to them already, as numbers or from the boards: gold, income, what reaching each HQ costs, the most a one-cell capture cuts off, land, units, towers, mines.

| Fitted on them, beside the score and the turn | Of what the score misses of the result |
|---|---|
| Nothing more | 9.7% ± 1.9 |
| The best cuts | 11.0% ± 2.0 |
| One-cell cuts, cost of the HQs (both known), joints | 14.5% ± 2.1 |
| Everything | 14.6% ± 2.2 |
| The search's own score of the plan instead | 19.0% ± 2.6 |

Most of that gain is on turns 4 to 6 and moves all the plans of a turn alike. **Between the plans of a turn, which is what the search needs, they add nothing:** the scores explain 17.4% ± 3.0 of the real differences without them and 16.5% ± 2.6 with them. So the best cuts and the joints do not become inputs.

## How much a better score could bring

Two plans that end within 2 cells of each other already differ by 23.5 points of win chance (standard deviation, 235 pairs), those within 3 to 6 by 14.8. Is that luck of the play-outs, or something a score could know? The plans of 3,114 other turns were played out 4 times by a player at 600 tries a turn and 4 times by one at 1,200, and searched at 300 and 3,000 tries (run 52036278719, seed 403, commit of the branch above).

**The two players agree at 0.63 [0.58, 0.67]** on the differences between a turn's plans, noise taken off: more than half of them can be known. Of what they agree on:

| Score | Tells |
|---|---|
| The network alone, on the position after the plan | 6.6% [4.4, 9.3] |
| The plan's worst reply | 10.8% [8.1, 14.1] |
| The three scores of the short games together | 26.5% [22.8, 30.7] |
| A search of 3,000 tries from there | 31.4% [27.3, 35.7] |
| 4 play-outs of one player, for the other | 30% |
| The three scores, 3,000 tries, 300 tries and the network, fitted | 35.5% |

(The plans are those that the search put first, so its own scores hardly differ between them, which lowers the first two.) Three quarters of what makes a plan better is seen by none of the bot's scores, and a search ten times deeper sees little more: what is missing is how the position turns out over several turns.

**What a choice can gain.** With today's scores and four play-outs of each plan, choosing gains +1.56 ± 0.81 points a decision; with the longest search as well as the scores, +0.52 ± 0.44. The bot can afford neither.

## A slower network for the choice alone

The networks score thousands of positions a turn, so they add up a weight for each cell of each board and see no shape. The choice looks at 3 to 5 plans: a network a thousand times slower fits there. **c32** is a convolutional one (32 channels, 4 layers, 49,000 weights), which reads each cell with its neighbours: 16.9 million positions of the games already played, 50 minutes on the session's machine (branch `claude/ice-and-fire-e226-conv`).

On 6,211 turns whose plans were played out, asked after the plan, after its worst reply and after each search of its short game:

| Scores | Tell, of the differences two players agree on | Choosing by them, points a decision |
|---|---|---|
| The three of the short games | 26.1% [23.0, 30.1] | +0.08 ± 0.23 |
| The same and the bot's networks at the four places | 27.2% [24.1, 31.1] | +0.22 ± 0.27 |
| The same and c32 at the four places | 29.5% [25.6, 33.5] | +0.18 ± 0.41 |

**No clear gain,** for some milliseconds a turn: not built.

## The same network as a teacher

How well each foresees the results of these 29,000 plans (cross-entropy, fitted by turn, on turns left out; against the bot's score, hand-made formula included, 0.5122):

| Score | Loss |
|---|---|
| tau2, the bot's large network, before it was packed | -0.0064 ± 0.0013 |
| The mean of the three teachers used in E225 | -0.0083 ± 0.0013 |
| c32 | -0.0096 ± 0.0028 |
| **The three teachers and c32, half each** | **-0.0167 ± 0.0019** |

c32 is hardly better than the others, but it errs elsewhere: the mean gains twice as much. **The fast network does not take it in.** Trained on from tau2 for 5,000 steps on 8 parts of the games labelled by c32, everything else equal:

| Share of c32 in the lessons | Loss | Of what c32 says, left unsaid |
|---|---|---|
| None | -0.0064 ± 0.0015 | 6.5% |
| Half | -0.0048 ± 0.0017 | 6.2% |
| All | -0.0017 ± 0.0021 | 8.0% |

Even taught by c32 alone it says no more of it: its form is the limit, not the lessons. The trainings were short; a longer one was not tried. What is left unsaid is in no simple pattern either: of 432 (a kind of cell next to another, or with two or three of them around), the best ten explain 9% of it together.

## One layer of neighbours that corrects the large network

Since the fast network cannot take in what a convolutional one says, the bot gets a small part of one. **near** reads each cell with its 8 neighbours, sums its units over both lands and over the free cells, and adds what a second layer of 16 or 32 units makes of it to the large network's output. It is trained as a correction of tau2, which stays as it is, on the results and, at half weight, on the search's odds. Only the cells next to a change are summed again, and it is asked only where the large network is.

| Score | Loss against the bot's score | Tells between a turn's plans |
|---|---|---|
| tau2 alone | -0.0064 ± 0.0013 | 11.5% |
| The three teachers | -0.0083 ± 0.0013 | 12.1% |
| **tau2 and near, 64 units a cell, 32 after** | **-0.0133 ± 0.0022** | **15.4%** |
| **tau2 and near, 32 units a cell, 16 after** | **-0.0134 ± 0.0022** | **15.5%** |
| One such layer without tau2 (64 units) | +0.0052 ± 0.0030 | 8.3% |

Each trained 18 minutes on the session's machine, alone 25. The narrow one takes about 4,000 characters.

**In games,** the first version of the 64-unit one, whose code was slow (some 65% more time a try), against the same bot without it (run 52063012548, 13,144 games, each side's settings drawn at random):

| Near's weight, the large network's being 2 | Time | Elo |
|---|---|---|
| 0 | 100% | 0 |
| 2 | 100% | -39.5 ± 15.1 |
| 3 | 100% | -54.2 ± 15.0 |
| 0 | 167% | +55.6 ± 12.0 |
| 2 | 167% | +44.1 ± 14.6 |
| 3 | 167% | +27.9 ± 14.6 |

At equal search it is worth some 30 Elo, all lost to its time in this form. Its code was then rewritten (whole numbers of 16 bits, one table a kind of cell), and with 32 units it takes about 10% more time a try. **That version gains +8.3 ± 4.7 at equal time** (run 52068858940, 42,101 games, each side's settings drawn at random):

| Setting, against the bot's | Elo |
|---|---|
| Without near | -8.3 ± 4.7 |
| The hand-made formula at 60% or 40% up to turn 8, for 80% | -1.2 ± 5.7, -1.1 ± 5.7 |
| The same at 12% or 40% after turn 8, for 25% | -9.9 ± 5.7, -1.0 ± 5.7 |
| The first network's margin at 2.0 or 3.4, for 2.6 | +4.7 ± 5.8, -0.3 ± 5.8 |

**What does not make near better,** each on the same turns (-0.0134 ± 0.0022 and 15.5% for the 32-unit one above):

| Change | Loss | Tells between plans |
|---|---|---|
| A third of the games, 11 minutes | -0.0133 | 15.3% |
| The same with c32's judgement for half of its lessons | -0.0125 | 14.8% |
| The same for 90% | -0.0106 | 14.1% |
| Four more boards: the cells whose loss cuts off 2 others or more, 6 or more, of each side | -0.0133 | 15.6% |

Its form is the limit again, not the games, the time or these inputs. **Depth is what helps:** convolutional networks that judge alone, then in the mean of the three teachers, where they count for half:

| Layers that read neighbours | Alone | With the teachers | Tells between plans, with them |
|---|---|---|---|
| 1 (128 units) | +0.0050 ± 0.0030 | -0.0100 ± 0.0019 | 12.5% |
| 2 (64 units) | -0.0084 ± 0.0028 | -0.0156 ± 0.0019 | 15.1% |
| 3 (48 units) | -0.0123 ± 0.0028 | -0.0178 ± 0.0019 | 16.6% |

The last one, alone, foresees results better than tau2 (-0.0064) with about as many weights, some 60,000 each, but takes far longer to compute as it is.

**Light layers do not have it.** After near's layer, one that only mixes the units of a cell, or that also reads each unit's own neighbours first: -0.0124 and -0.0132, no better than near alone. Three such layers in place of tau2 (48 units): +0.0112, far worse. A whole layer costs about as much as the large network: counted on the speed bank, 15.7 cells change between two questions to it, 41 are next to one, 59 at two steps, of the map's 105.

**Trained together with tau2,** which then learns too (20 minutes): -0.0138 ± 0.0023 and 15.1%. No gain.

**Trained for longer, on the mean of both networks as the bot has it** (110 minutes on GitHub's machines, run 52065218568, three runs of games; two of the five trainings asked for games that GitHub no longer keeps):

| Units a cell, then after | Positions seen, millions | Loss | Tells between plans |
|---|---|---|---|
| The two networks alone | | -0.0072 ± 0.0012 | 11.5% |
| 64, 32 | 30 | -0.0156 ± 0.0022 | 17.2% |
| 48, 16 | 74 | -0.0159 ± 0.0022 | 17.5% |
| **32, 16** | 198 | **-0.0164 ± 0.0022** | **17.8%** |

The narrowest has seen the most positions in the same time, and is the best: near needs long trainings, not width. It takes the place of the first one in the bot (`claude/ice-and-fire-e226-bot`). Under test: 16 and 24 units, and 32 for four hours (run 52079040082).

## How much of the error could be known

Asked by the owner (2026-12-27). The 29,056 plans above were each played out 4 or 8 times, at 0.6 to 1.4 times the usual tries so that no two play-outs are the same. A win chance spread around what the score says (normal in log-odds, its width fitted by turn on the counts) tells what the loss would be for who knew each plan's true chance:

| Turns | Nothing known | The networks and the formula | The three scores of the search | The true chances |
|---|---|---|---|---|
| 4 to 18 | 0.692 | 0.504 | 0.486 | 0.392 |
| 4 to 6 | 0.690 | 0.678 | 0.667 | 0.577 |
| 7 to 9 | 0.690 | 0.569 | 0.540 | 0.466 |
| 10 to 12 | 0.693 | 0.448 | 0.428 | 0.336 |
| 13 to 18 | 0.693 | 0.342 | 0.327 | 0.217 |

The networks know 63% of what can be known, and near an eighth of the rest. What the true chances leave is not luck, of which the game has none, but mistakes of the players that nobody can foresee. The shape of the spread is assumed.

## Plans built against a line, not only a reply

The short games look two turns further but only choose between plans already found. Here the look-ahead takes part in building them: once the opponent's whole search has answered our best plan, a search of ours answers that, and the worst known reply follows. The three turns become one long reply, which every later plan is scored against (our answer as it stands, each command kept if the rules accept it). On 119 turns of the speed bank, that line puts the best plan more than 3 points below its score in 48%, where the reply alone does in 32%.

In games between settings drawn at random (run 52079340417, 36,273 games):

| The line is searched for | Elo over without it |
|---|---|
| Once out of ideas, as the opponent's search is | -26.9 ± 7.2 |
| At the latest after 85% of the climbs' time | -46.1 ± 8.8 |
| At the latest after 60% | -55.8 ± 8.8 |

| Points taken off what the line says | Elo over without it |
|---|---|
| 0 | -30.5 ± 7.2 |
| 10 | -41.8 ± 8.9 |
| 25 | -49.9 ± 8.8 |

**Dropped.** The more plans are built against the line, and the more it counts, the more it loses, while searching earlier costs little without the line (-2.4 to -5.9 ± 8.8). So its time is not what loses: our answer in the middle suits the plan that it was found for, and makes every other plan look worse than it is.

## Why the better correction played worse

In the same games, the correction trained for longer lost: -5.0 ± 7.1 Elo over no correction where the line above was off (-21.6 ± 10.2 in the 4,436 games where both sides had it off), when the first training had gained 8.3 ± 4.7. Yet it foresees results better, at the leaves of the searches too (-0.0085 ± 0.0021 against -0.0054 ± 0.0020 on 12,578 positions that searches asked about).

What it says is larger: 28 points on average against 17, and 9.9 against 5.2 between the plans of a turn. The bot asks the first network alone when what it says, with the last known gap to the whole, is far enough out of the bounds. The correction came after that choice, so the gap varied more than the margin allows for. On the speed bank, 67,000 questions a row:

| Correction | Settled by the first network | Wrongly | Settled with the correction beside it | Wrongly |
|---|---|---|---|---|
| None | 59% | 1.9% | | |
| First training | 60% | 3.3% | 59% | 1.8% |
| Longer training | 65% | 7.7% | 61% | 2.0% |
| Over the first network alone, 16 units | 60% | 3.5% | all | none |

A wider margin does not mend it: at three times the margin, 43% are settled and 4.0% of them wrongly. If these wrong answers were what lost, the correction would have to come before the large network is asked, which costs 1 to 1.5 µs more a question for those that the first network settled.

**The correction over the first network alone** (s16: 16 units, 22 minutes of training on this machine) loses 0.0109 ± 0.0022 less than the bot's score and tells 13.8% between plans, better than the two networks of v054 together (0.0072 and 11.5%), in less time and with 2,700 characters in place of about 19,000.

**In games, they are not what loses** (run 52083158959, 31,313 games between settings drawn at random, equal time; Elo over the bot without a correction):

| Correction | Asked after the first network's choice | Before it | Between both, its first margin three to six times as wide |
|---|---|---|---|
| First training | +8.5 ± 10.5 | +0.7 ± 14.1 | -1.4 ± 13.9 |
| Longer training | -1.5 ± 10.5 | -38.1 ± 14.1 | -18.7 ± 13.7 |
| Over the first network alone, in place of the large one | -36.6 ± 10.5 | -47.7 ± 14.1 | -35.5 ± 14.2 |

Asked rightly every time, the longer training loses the most. It then takes some 35% more time a try than no correction, which explains a good part of it, but not all: the first training pays the same time and loses nothing. And the correction over the first network alone takes about as much time as v054's networks, foresees results better, and loses 37 to 48 Elo.

**So the loss on plans already found does not tell which network plays better.** A first guess was that a search looks for the plans that its own network overrates, and that no training game was played with a correction, so that what it overrates was never played out.

**That guess is wrong.** The bot with the first correction played 24 parts of training games (run 52085991360, seed 231, branch `claude/ice-and-fire-e226-playouts`). Three of them against three of mc's (run 51991509635), 1.35 million positions each:

| Leaves that searches asked about, turns 7 to 12 | mc's games | Games with the first correction |
|---|---|---|
| What the correction is worth in the best mean, turns 7 to 9, 10 to 12 (the bot counts 0.67) | 0.56 ± 0.16, 0.75 ± 0.16 | 0.65 ± 0.16, 0.87 ± 0.16 |
| Loss that it takes away | -0.0025, -0.0056 | -0.0033, -0.0069 |
| Points a leaf is worth beside what the networks and it say | +8.7 ± 2.1, +22.9 ± 3.7 | +8.2 ± 2.1, +16.0 ± 3.5 |

It is as right on the leaves of its own searches as on those of others, and these are worth more than is said, not less. The longer training is no different (+7.3 and +14.6 points in the same games). So a correction trained on its own games has nothing more to learn there, and none is trained. Why the better one plays no better is not known; the difference, some 12 ± 7 Elo over two runs, is itself small, and it counted for 1 where the first counts for 0.67.

## What strong engines do that we do not

The owner's question (2026-12-27): are there ideas to take from engines of other games? Read: the current sources of Stockfish (chess; [search](https://github.com/official-stockfish/Stockfish/blob/master/src/search.cpp), [network](https://github.com/official-stockfish/Stockfish/blob/master/src/nnue/network.cpp)) and KataGo's page on [its methods](https://github.com/lightvector/KataGo/blob/master/docs/KataGoMethods.md) (Go). The gains quoted are theirs, in their games.

**Three not tried here, in the order to try them:**

1. *Weights of the network tuned by games.* Stockfish has moved the last weights of its trained networks at random, a little and all at once, and kept what wins games ([2021](https://m.nextchessmove.com/dev-builds/2807dcfab671bfc7a1bea79f5639dbbd505703ad), [2024](https://m.nextchessmove.com/dev-builds/sf14/5d81071953bd304e57613140b694b03a8241eac9)). It needs no measure on recorded plans, which has just misled us. Here: groups of the output's weights as settings of a study of games. Against it: moving the weights of the hand-made formula so never carried over (E186, E210). *Running:* the 8 weights of the large network's output and the 14 of the small one's, each at 75% or 125% at random for each side of each game, with the first correction counting 0.67 or 1, and the longer at 0.67 (seed 4433, branch `claude/ice-and-fire-e226-weights`).
2. *A correction learned during the game.* Both keep, by kind of position, how far the search's result fell from the network's first word, and take a share of it off the next scores of that kind; KataGo gives it 30 to 60 Elo. Ours corrects only the small network by the large one. Two signs that there is something to learn: at turn 7 the search finds 23 points more than the network, and before a large loss it already puts the position below. **Measured, and dropped:** in 1.35 million positions of the same games, the gap between a side's search and the network says nothing of the gap at its next turn (it explains 0.1% of it on turns 7 to 12, 0.2% later), and does not help foretell the result (loss 0.0000). The gap of the opponent's search just before does (6 to 12%), but the bot does not see it, and it is the same for all our plans.
3. *An output for each kind of position.* Stockfish picks its last layers among 192 by the pieces left. By turn alone, it gave little here (E223). By kind (gold to spend, fronts in contact or not) was not tried; it costs few characters and no time.

**Already here in another form:** the order of the tries by their last gains, and the best of them kept (its history tables, KataGo's optimistic policy); the reply that refuted the last plan first; the cells that each side can take as inputs (Stockfish 18's threats), and the pairs of neighbours, which the correction above reads.

**Tried here without gain:** the cells' future owner as a second thing to predict (KataGo; E223), more weight to the positions that surprise the search (KataGo; about -30, E225), scores doubted where the networks disagree (E222, E225), the best cut to come added to a score (E224; chess engines play the captures out before they trust the network).

## More ready-made actions

The owner's question (2026-12-27): can the groups of commands offered as one action be improved? Offering more of today's kinds gives nothing (E224; 20 cuts instead of 14, E225). Two kinds were not tried for our own plans: a cut with a tower that guards it, and a unit's move followed by a cut. A tower cannot stand on the cut's path, where each cell holds a unit just trained (the owner's remark; `RULES.md`, BUILD): only on a free cell that was ours, beside the path.

Measured on 165 games of the bot against itself (branch `claude/ice-and-fire-e226-weights`, commit d015ff0, `CG_GROUPS=1` with the mode `playouts`; 900 tries a turn at most, 3,578 turns from turn 6 on, intervals by game). Once the turn's search has ended, each kind of start is scored, a beam goes on from the best two, and the plan is judged against the same memory and replies searched afresh:

| Two more beams from | Tries | Points added to the plan played, over all turns | A plan better by 10 points |
|---|---|---|---|
| The plan played without one command (today's mends) | 68 | +2.7 ± 0.4 | 8.0% |
| A single action | 360 | +2.7 ± 0.4 | 7.5% |
| A unit's move, then a cut | 178 | +2.2 ± 0.4 | 5.5% |
| A cut alone | 202 | +1.9 ± 0.3 | 5.8% |
| A cut and a tower beside it | 90 | +0.6 ± 0.1 | 2.0% |

A cut has a free cell of ours beside it, and 15 gold left for the tower, in 41% of the turns; with the tower, the plan beats both the plan played and the cut alone by 0.2 points on average. **Neither kind finds as much as today's mends for the same tries: both dropped, with no game played.** That mends still add points does not mean more of them would win games: more tries once out of ideas gave nothing (study 5, E225).

## The last weights of the networks, moved by games

Run 52094231123 (branch `claude/ice-and-fire-e226-weights`, commit 42a1169, seed 4433): 87,275 games between settings drawn at random, equal time. Each of the 22 output weights of the two networks at 75% or 125% of its value, and the correction in four ways:

| Correction, and what it counts beside the mean | Elo over the first training at 2/3 |
|---|---|
| None | -10.9 ± 4.6 |
| First training, 1 | -27.3 ± 4.6 |
| Longer training, 2/3 | **+9.8 ± 4.6** |

**The better correction does play better, once it counts 2/3:** about +21 over none. It had lost at 1, which costs the first one 38 Elo too: this explains most of what the section above left open.

The weights, Elo from 75% to 125%, each ± 3.3. Large network: +3.7, -0.4, +0.2, -2.8, -0.2, +5.5, +1.2, +4.6. Small one: -5.0, -1.3, +1.0, -1.7, +2.6, +3.9, +4.1, +1.3, +0.4, +1.6, +2.1, +1.8, -0.7, -1.7. Together they differ from 0 by more than chance (chi-squared 56 for 22 weights, expected 22 ± 7), but for each alone some 40% of its square is noise.

**Next, on new games** (run 52099417523, commit 64d1f2b, seed 4434, 28 shards): the weights moved together along these numbers, by three lengths; the three corrections again; what the correction counts, by phase of the game; and the settings that may have moved with it (the formula's share, the large network's, the margin of the first network's guesses).

## No output for each kind of position

The third idea taken from other engines, checked on 359,230 positions of turns 4 to 16 (half of those of `old-0` and `new-6`: runs 51991509635 and 52085991360). The score with its correction, scaled and shifted by turn and seat, was given a scale and a shift of its own for four kinds of position within each turn; fitted on half of the starts, read on the other. For comparison, the correction itself takes 0.0048 ± 0.0004 off the loss.

| Kinds by | Loss |
|---|---|
| How far the other side is from our HQ (its margin) | -0.0005 ± 0.0002 |
| How far we are from its HQ | -0.0003 ± 0.0001 |
| Its cells that we can take, ours that it can take, the most it can lose to a cut, its gold | -0.0001 each |
| Our gold, both incomes, cells in contact, units, towers, free cells, how sure the score is | within ± 0.0001 of 0 |
| All of them together | -0.0009 ± 0.0003 |

The scores are as right for each kind of position as for the others: dropped.

**Smaller corrections** (run 52079040082): 16 units a cell and 16 or 32 after, 24 and 16, 32 and 32, 150 minutes each: 0.4389, 0.4392, 0.4388 and 0.4383 on the positions kept aside, against 0.4373 for the one in the bot (110 minutes) and 0.4468 without. None takes its place. The bot's shape trained for 240 minutes: 0.4372, so more training brings nothing either.

## The correction confirmed, and what it counts by phase

Run 52099417523 (commit 64d1f2b, seed 4434): 109,881 games between settings drawn at random, equal time. Elo over the setting of the bot with the longer correction at 2/3, its last weights unmoved:

| Setting | Value (the bot's) | Elo, each ± 3.6 (± 4.1 for the last weights) |
|---|---|---|
| Correction | none (longer training) | -22.2 |
| | first training | -16.0 |
| Its weight, turns 1 to 6 | 0.40, 0.90 (0.67) | -0.9, +1.5 |
| Turns 7 to 12 | 0.40, 0.90 (0.67) | **+5.3**, -5.4 |
| Turns 13 on | 0.40, 0.90 (0.67) | -1.4, -6.4 |
| The formula's share, to turn 8 | 60, 100 (80) | -2.0, -1.6 |
| After turn 8 | 15, 40 (25) | -9.5, +3.1 |
| Margin of the first network's guesses | 20, 34 (26) | -3.0, -0.6 |
| The large network counts | 1.4, 3 (2) | +3.4, -1.0 |
| The last weights, moved | 25%, 50%, 80% of the way | +5.1, -6.9, -19.2 |

**The longer correction gains about 21 Elo over none in both runs.** Between turns 7 and 12 it should count less.

**The moved last weights are dropped.** The first run's effects do not carry over: far along them the bot gets worse, and the +5.1 of the shortest step is the best of three. That step also makes the rule that leaves replies out miss the worst one more often: on 8,355 plans of 120 maps, the score with replies left out is the exact one for 89.0% instead of 93.5%, and a unit test (`the_replies_left_out_seldom_change_the_worst`) fails for it. A wider margin for that rule (36 or 45 points instead of 30) wins back only part: 89.9% and 91.1%.

**Screened over v054** (run 52106382722, 4,000 pairs each; branch `claude/ice-and-fire-e226-bot`): `n`, the correction at 2/3 (52b7cd0); `a`, at 0.67, 0.4 and 0.6 by phase (4122b43); `b`, `a` with 35% of the formula after turn 8 and the large network counting 1.6 (75b87c7), values between those tried, each within the noise alone.

| Bot | Elo over v054, 4,000 pairs |
|---|---|
| `n` | +21.6 [+14.2, +29.0] |
| `a` | **+39.0 [+31.6, +46.4]** |
| `b` | +37.5 [+30.1, +44.9] |

Counting less of the correction on turns 7 to 12 is worth more here (+17 ± 10) than in the study (+5 ± 4); being the best of three, `a` may owe part of it to luck. The two changes of `b` add nothing.

**Next** (run 52108960479, branch `claude/ice-and-fire-e226-weights`, commit d503709, seed 4435, 33 shards), around `a`, which it plays at its default settings (the same 200 choices of the speed bank): the weight of the correction and of the formula in seven phases, that of the large network and the credit for removed units in three.

**Result: every weight is at its best.** 126,466 games, each value ± 3.3 Elo: none of the 40 other values gains more than +1.7, and most lose, by up to 5.9. So `a` stays as it is, and the weights are not studied again until a network changes.

**The small network and its correction alone, tested again** (run 52117438741, commit fe633b3, seed 4436, 21 shards). Without the large network, that pair foresaw results better than v054's two and lost 37 to 48 Elo, but its correction counted 1, which costs the other corrections 38. It now plays `a` at 0.4 to 0.95 up to turn 6, 0.25 to 0.65 up to turn 12 and 0.35 to 0.85 after, with the formula at 25 or 45% after turn 8; a try takes some 27% less time than `a`'s on the speed bank. The same study leaves `a`'s correction out when the last one, faded, already puts the score out of the bounds. 
**It loses 49.4 ± 3.4 Elo to `a`** (81,477 games), at any of these weights (-2.1 to +0.7 beside the middle ones), and leaving the correction out gives nothing (+0.2 and +1.2 ± 4.2). So the weight was not what lost: a score that foresees results better, in less time, plays far worse without the large network. Its four longer trainings (run 52117350081) are stopped.

**Where more time pays** (run 52126015698, commit 7153e0b, seed 4437, 26 shards). 40% more time is worth some 40 Elo, yet the climbs often end before their time and leave the rest to the short games. Played on the speed bank in the reverse order, the three short games choose another plan in 27% of the turns: the first ones start colder. The study gives 40% more time to all or to the short games alone, and tries the reverse order, 35 or 65% of a round's time to the opponent, three rounds, the mean of both corrections, and a correction of 20 or 40 points at most. Its setting `inner` is about the opponent's whole search by mistake: the share of its time spent on climbs.

76,108 games:

| Setting | Bot `a` | Tried | Elo over `a` |
|---|---|---|---|
| 40% more time | no | to all, to the short games alone | **+42.4, +31.3** (± 4.3) |
| Corrections | one | the mean of two | **-16.0 ± 3.5** |
| Most points of the correction | none | 20, 40 | **-19.8**, -5.4 (± 4.3) |
| The opponent's share of a round's time | 50% | 35%, 65% | -7.3, +1.3 (± 4.3) |
| Climbs' share of the opponent's whole search | 60% | 35%, 85% | -3.3, -0.3 (± 4.3) |
| Order of the short games | best first | best last | -3.8 ± 3.5 |
| Rounds of the short games | 2 | 3 | -7.2 ± 3.5 |

**Three quarters of what more time brings comes from the short games.** So a search within them that costs less, or starts better, is the way to gain without more time. That is the next study (run 52132344586, branch `claude/ice-and-fire-e226-weights`, commit 0795cde, seed 4438, 24 shards). Within the short games alone it tries one climb of the opponent's instead of two, one cut offered instead of two, half the cuts among the macro actions, half those of our first step, tighter or wider limits on which replies are asked and which plans are dropped, and the climbs' share. It also tries 26 or 38% of the turn for the short games, and each game's answers in the two others (`cross`).

**What the correction can see** (run 52105747090, branch `claude/ice-and-fire-e226-conv`, commit a1c2cc0): five trainings, judged by the loss on the positions kept aside before any game: cells within two steps (13), the 5 by 5 around (25), the sums of our half of the map apart from the other's, two steps and halves together, and today's shape again. At the end, all but the first on slower machines, against 0.4373 for the bot's shape trained 110 minutes, 0.4372 trained 240, and 0.4468 for the networks alone:

| What a cell reads | Steps | Loss aside | On turns up to 9 |
|---|---:|---:|---:|
| Within two steps | 113,996 | 0.4374 | 0.4571 |
| Its neighbours, again | 79,627 | 0.4384 | 0.4569 |
| Its neighbours, halves apart | 71,650 | 0.4383 | 0.4575 |
| The 5 by 5 around | 74,459 | 0.4386 | 0.4576 |
| Within two steps, halves apart | 48,911 | 0.4387 | 0.4568 |

Seeing farther adds nothing that shows: the layer has what it can take from these positions. **What it is taught** comes next (run 52132203231, same branch, commit 4b7a319), since a lower loss did not always make a better bot: which of two games from the same start, turn and side was won (half of each step), the result without the search's odds, both mixed, turns 5 to 14 alone, a stronger decay, and the newest games only.

120 minutes each; the last column is the loss of telling, of two positions of the same start, turn and side, which game was won (0.3580 for the networks alone):

| What it is taught | Steps | Loss aside | Which was won |
|---|---:|---:|---:|
| Which was won, for half of each step | 61,600 | 0.4392 | 0.3240 |
| The same, counting three times | 90,294 | 0.4394 | 0.3235 |
| The result, without the search's odds | 60,533 | 0.4391 | 0.3244 |
| The mean of the result and the odds | 65,608 | 0.4456 | 0.3284 |
| Ten times the weight decay | 62,204 | 0.4401 | 0.3254 |
| Turns 5 to 14 alone (pairs of those turns, 0.3534 for the networks) | 53,144 | 0.4425 | 0.3222 |
| The newest games alone (other positions aside, 0.4633 and 0.3799 for the networks) | 80,635 | 0.4557 | 0.3483 |

**No target foresees better, even which of two games is won, when taught just that.** What the layer can say of these positions is learnt whatever the question. Since foreseeing and playing have disagreed before, four of them play: the second, the fourth and the last two (run 52148931069, branch `claude/ice-and-fire-e226-weights`, commit e1b9bc4, seed 4440, 21 shards), from the bot whose short games share their answers, with a few settings of these games tried again beside.

75,630 games, Elo over the correction in the bot:

| Taught | Elo |
|---|---|
| Which of two games was won, counting three times | -9.3 ± 5.5 |
| The mean of the result and the odds | -22.2 ± 5.5 |
| Turns 5 to 14 alone | -13.8 ± 5.6 |
| The newest games alone | -21.4 ± 5.6 |

**The bot's own correction is the best of the five.** It has also seen three times as many positions (198 million) as those four on the slower machines of that day (54 to 92 million), so the targets themselves are not told apart by this. In the same games: a win chance of 50 or 120 points instead of 80, +3.7 and -0.8 (± 4.3); one or three rounds instead of two, -9.8 and -1.5 (± 4.3); half the cuts among the macro actions within the short games, -0.8 ± 3.5; a margin of 30 instead of 15 there, +0.7 ± 3.5.

The bot's shape trained for 240 minutes (0.4372, run 52079040082) and its recipe again (0.4384, run 52105747090) play next.

## Each short game's answer tried in the others

Run 52132344586: 86,370 games between settings drawn at random, equal time.

| Setting of the short games | Bot `a` | Tried | Elo over `a` |
|---|---|---|---|
| Each answer found tried in the other games | no | yes | **+23.8 ± 4.0** |
| The same, and the opponent's answers count in each plan's own score | no | yes | **+26.1 ± 4.0** |
| Climbs of the opponent's within them | 2 | 1 | **-38.7 ± 3.3** |
| Cuts it is offered within them | 2 | 1 | -3.4 ± 3.3 |
| Cuts among its macro actions within them | 8 | 4 | +2.2 ± 3.3 |
| Cuts of our first step within them | 14 | 7 | -2.0 ± 3.3 |
| Margin of the replies left out within them | 30 | 15, 60 | -3.7, -2.9 (± 4.0) |
| Margin of the plans left without replies of their own | 15 | 5, 30 | +0.5, +1.9 (± 4.0) |
| Climbs' share of a search | 60% | 35%, 85% | -3.2, -5.2 (± 4.0) |
| Share of the turn | 32% | 26%, 38% | -0.6, -5.9 (± 4.0) |

**What gains is comparing the plans on equal terms.** The three plans end in positions that are nearly the same, but each was followed by a search of its own, which finds one answer or another by chance: a plan looked better when the opponent's search had only missed the answer that it found against its neighbour. Now, once the three searches of a side are done, each game takes the best of all their answers, scored against all the replies they know: some 18 more tries a turn. Making the searches cheaper gains nothing: they need all they do.

**In the bot** (59b7d6d on `claude/ice-and-fire-e226-bot`, 92,221 characters): it chooses as the study's setting does on 199 of the speed bank's 201 positions, the two others following from the order in which the networks are asked.

**Next** (run 52140932119, branch `claude/ice-and-fire-e226-weights`, commit c140136, seed 4439, 27 shards), from this bot: 4 or 5 plans compared, plans farther apart, 40% of the turn, what each score weighs, the answers of one side alone tried in the other games, each search in two halves with the answers shared between them, our next turn starting from the shared answers, and a fourth plan taking the place of one that the new answers put below it (one turn in five).

96,257 games, over the bot whose short games share their answers:

| Setting | Bot | Tried | Elo over it |
|---|---|---|---|
| Answers shared | both sides' | the opponent's alone, ours alone | **-7.7, -31.5** (± 3.8) |
| Each search in two halves, answers shared between | no | yes | **-19.1 ± 3.1** |
| Plans compared | 3 | 4, 5 | -0.5, **-7.4** (± 3.8) |
| Least cells between them | any | 5 | -1.1 ± 3.1 |
| Share of the turn | 32% | 40% | -3.4 ± 3.1 |
| Weight of the plan's own score | 0.75 | 0.45, 1.2 | +1.1, +1.6 (± 3.8) |
| Weight of our search's | 0.3 | 0.15, 0.5 | -2.2, -3.2 (± 3.8) |
| A fourth plan in the place of a refuted one | no | yes | -1.5 ± 3.1 |
| Our next turn starts from the shared answers | no | yes | +0.4 ± 3.1 |

**The gain holds on new games, and nearly all of it is the opponent's answers.** On the speed bank, sharing changes the opponent's answer to a plan in 28% of cases and ours in 16%. The other settings stay.

**Next** (branch `claude/ice-and-fire-e226-weights`, commit 640de96): more of the time for the opponent's searches, a plan dropped once the opponent's answers put it 4 or 10 points of win chance below the best, our own turn searched in the best game alone, and more answers tried in each game: the second-best ones of each search, and the worst replies known to each plan.

**A little faster:** the correction finds what a cell holds from the bitboards' bits that flip, not from 18 bitboards for each cell that changed; same 201 answers on the speed bank.

**Played against v054** (run 52149161905, commit 59b7d6d, 4,000 pairs, no fault): **+65.3 [+57.9, +72.7]**, against +39.0 [+31.6, +46.4] for `a`.

**The main search does not have the same flaw.** It finds some 54 replies a turn at the median and remembers the 20 that hurt most. Tried on the three plans that it compares, the forgotten ones lower 2% of them, and put another plan first in 0.5% of 196 turns of the speed bank.

**The opponent answers before ours are searched.** Given our answers, its score of a plan moves in 35% of the short games (by 20 points on average over all) and its best answer changes in 11%. That is a study of its own.

**None of the four ways to make more of the answers gains** (run 52150312786, 106,501 games, seed 4441):

| Setting | Bot | Tried | Elo over it |
|---|---|---|---|
| Share of a round's time for the opponent, % | 50 | 62, 38 | +0.1, -2.6 (± 3.6) |
| A plan dropped this far below the best after the opponent's turn, points of win chance | never | 4, 10 | +3.3, +0.9 (± 3.6) |
| Our own turn searched | in each game | in the best game alone | **-16.4 ± 3.0** |
| Second-best answers of each search tried too | 0 | 2, 5 | -0.4, -0.1 (± 3.6) |
| Worst known replies of each plan tried too | 0 | 1, 3 | +2.8, -1.1 (± 3.6) |

**The trained corrections compared on the same 450,000 positions** (log loss of the result, over the bot's correction, each scaled by turn on half of the starts and read on the other): the 240-minute training -0.0003 ± 0.0003, the one with two more layers -0.0008 ± 0.0003, the ones taught in other ways +0.0016 to +0.0025, against 0.0093 for having a correction at all. The mean of the bot's and the 240-minute one: -0.0007 ± 0.0001, for twice the time. No training in hand foresees clearly better at the same cost.

**Mending a plan that the answers hurt wins little back.** The opponent's answers lower the best of the three plans in 28% of 175 turns of the speed bank, by 31 points on average then. The best plan mended against them wins back 1.7 points with 10% of the turn's tries, and 8.8 with as many tries as the turn. It plays in the study that runs (52159062591, seed 4443), with the 240-minute correction, 4 points of `race`, one more known reply, a win chance of 50 points and other lengths of the short games' searches.

**A search of a short game can start from what the one before found one turn down:** the opponent's search remembers our replies to it, and ours starts from the best of them. With the same tries, our answers are better by 8.2 ± 5.9, 11.0 ± 7.1 and 7.1 ± 7.5 points in the three games, for 2% more work. It plays next.

**Four of the correction's 16 second units say nothing** (outputs of at most 0.01): without them, the same 201 answers, 288 characters less and 0.4% less work.

**The opponent answers again once our answers are known: +7.0 ± 4.1** (run 52157099714, 83,686 games, seed 4442):

| Setting | Bot | Tried | Elo over it |
|---|---|---|---|
| The opponent's answer chosen again, against our answers too | no | yes; and our score after another answer is the opponent's | **+7.0**, +4.0 (± 4.1) |
| Weight of the opponent's search | 0.7 | 0.45, 1 | +0.8, -2.1 (± 4.1) |
| Weight of ours | 0.3 | 0.15, 0.5 | -0.8, +2.6 (± 4.1) |
| Climbs that look for a reply, within the short games | 2 | 3 | -1.9 ± 3.3 |
| Cuts offered to a reply there | 2 | 3 | -1.4 ± 3.3 |

The best of eight, so it plays again on new games, with a third way: the game goes on from the new answer, our best known answer to it tried against all replies known. On the speed bank 62 games are answered otherwise; our score after them is lower in 45 and higher in 17: the line that was scored before flattered the plan. Less than 1% more work.

**A plan mended against the answers gains a little, a correction trained for 240 minutes loses** (run 52159062591, 108,422 games, seed 4443; "both" adds the study where the setting was first tried):

| Setting | Bot | Tried | Elo over it | Both |
|---|---|---|---|---|
| The best plan mended when the answers hurt it, share of the time left, % | 0 | 10 | **+3.5 ± 2.9** | |
| Correction trained for | 110 minutes | 240 minutes | **-5.3 ± 2.9** | |
| Worst known replies of each plan tried too | 0 | 1 | +2.3 ± 2.9 | +2.5 ± 2.3 |
| A plan dropped this far below the best, points of win chance | never | 4 | +1.8 ± 2.9 | +2.4 ± 2.3 |
| Points for a win chance of 73% | 80 | 50 | +1.6 ± 2.9 | +2.2 ± 2.5 |
| When a search of a short game may stop, % of its time | 60 | 45, 80 | -1.5, -1.7 (± 3.6) | |

The longer training foresaw the recorded games as well or better and plays worse, so the loss aside does not rank corrections this close. The three small hints were picked as the best of their first study, which flatters the pooled figures. Mending gains more than the points it wins back on the speed bank suggested.

**Searches that start from the replies found one turn down gain nothing** (run 52165020218, 76,773 games, seed 4444): -0.4 ± 4.3 for the first search of a turn, -0.9 ± 4.3 for all. What they find better alone, the answers shared between the games bring anyway. 26% of the turn for the short games instead of 32%: -2.5 ± 3.5.

**On new games the second answer gains less** (run 52166915947, 95,158 games, seed 4445; "both" pools it with the study where it was first tried):

| Setting | Tried | Elo over the bot | Both |
|---|---|---|---|
| The opponent answers again | the score alone; the game goes on from there | +1.9, +3.3 (± 3.8) | +4.3 ± 2.8 for the first |
| Searches start from the replies found one turn down | the first of a turn; all | +3.9, +4.7 (± 3.8) | +2.0, +2.2 (± 2.8) |
| Weight of our search 0.5 instead of 0.3 | yes | -0.5 ± 3.1 | +0.6 ± 2.5 |

Each is worth 2 to 4 Elo at most, at the edge of what a study tells. Taken so far: the second answer, the game going on from there, and the mended plan (branch `claude/ice-and-fire-e226-bot`, commit ca9f1a7: 145 tests pass, same choices as the study's settings on 198 of 201 positions).

**Next:** the mended plan with other shares of the time (run 52173014740, seed 4446), and eight settings of the main search, chosen before the correction and the shared answers were there (seed 4447).

**The mended plan again, and the small hints a third time** (run 52173014740, 76,028 games, seed 4446); the last column pools every study of a setting, without the first where that one picked it:

| Setting | Bot | Tried | Elo over it | Pooled |
|---|---|---|---|---|
| Share of the time left to mend, % | 0 | 10, 20 | +3.8, +2.1 (± 4.3) | **+3.6 ± 2.4** for 10 |
| Points lost before a plan is mended | 1 | 10 | -1.6 ± 3.5 | |
| A plan dropped this far below the best, points of win chance | never | 4 | +4.0 ± 3.5 | **+2.7 ± 2.2** |
| Points for a win chance of 73% | 80 | 50 | +2.0 ± 3.5 | +1.8 ± 2.2 |
| Worst known replies of each plan tried too | 0 | 1 | +0.3 ± 3.5 | +1.5 ± 2.2 |
| After the opponent's second answer | the score alone | the game goes on from there | -2.6 ± 3.5 | -0.8 ± 2.6 |

**d** (branch `claude/ice-and-fire-e226-bot`, commit ea5491c; 93,798 characters) takes all of them, the last as the score alone: the second answer, the mended plan, plans dropped, the sharper win chance, the worst known replies. A plan is dropped 6 points of win chance below the best: the 4 points of the study, counted with 80 points of score, are about 6 with the sharper win chance; 6 itself was only played in d. Same choices as the studies' settings on 193 of 201 positions. Its games against v054 are run 52181339603. Five gains of 2 to 4 Elo, only two of them clear of zero, so less than their sum is to be expected.

**d over v054: +77.0 [+69.4, +84.6]** (run 52181339603, 4,000 pairs, no fault of its own, one timeout of v054). Submitted on the owner's word before its SPRT (submission 42128525, SHA-256 c6b99c929aee372363729df6216de577a5098df30a17efa9c036bf70891815af), after two test games against the default bot, won without a timeout.

**The main search's settings still fit** (run 52175015776, 102,865 games, seed 4447; ± 3.0 with two values, 3.7 with three):

| Setting | Bot | Tried | Elo over it |
|---|---|---|---|
| One climb in so many attacks the best plan | 8 | 5, 16 | -3.2, +3.1 |
| Near tie, points | 12 | 6, 20 | -3.1, -0.3 |
| Replies left out when this far above the worst | 30 | 20, 45 | -0.1, +1.1 |
| Plans this far below the best left without a reply search | 15 | 8, 25 | -0.1, -0.1 |
| One climb in so many mends | 2 | 3 | +0.7 |
| Partial plans that a beam keeps | 2 | 3 | -1.0 |
| Last gain below which the opponent's climb leaves an action out | -40 | -20 | -0.6 |
| Replies remembered | 20 | 14 | -1.1 |

They were chosen before the correction and the shared answers, and none is worth moving.

---
id: E224
date: 2026-12-25
pull_request: none
parent: ice-and-fire-v052
hypothesis: "Networks that also learn the positions the search asks about, and how those of one search compare, with the search's settings tuned again around them, beat `ice-and-fire-v052`."
short: "Networks that learn what the search asks, and settings tuned again around them, beat `ice-and-fire-v052`"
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

E223 ended with a bot limited by how it judges turns: ten times the time brings it 30 Elo, and a far wider search rarely finds a better turn. So this entry works on what the networks learn first, then on the settings of the search.

Errors are those of E223: on pairs of plans of one turn, sets n0 and n40, lower is better. The large network of v052, q53: 0.4501, 0.4511.

## The networks learn what the search asks

So far a network learns the positions that games go through. The search asks it something else: what a turn is worth after each of hundreds of plans, most of which no game follows, and only how those compare matters. Two changes, each with a flag:

- `playouts --leaves 1` of the bot writes, for each search of its games, 16 of the positions it asked the score of. They have no result: only networks already trained say what they are worth.
- `fit --leaves SHARE --apart WEIGHT` makes that share of a step's positions such leaves, and adds the loss of how the 16 of a search compare, without what they are all off by.

Five trainings that differ in nothing else (run 51833953104: 256 units from one side, 27,500 steps, seed 71, taught by q51, q52 and q53; the leaves of 1.7 million searches, run 51825343198):

| Training | n0 | n40 |
|---|---|---|
| Control | 0.4545 | 0.4548 |
| 30% of leaves | 0.4545 | 0.4552 |
| 30% of leaves, how they compare counting 4 times | 0.4540 | 0.4549 |
| 60% of leaves, how they compare counting 4 times | 0.4546 | 0.4553 |
| The newer bot's games alone in place of the older ones | 0.4542 | 0.4557 |

All within what the seed alone changes (about 0.001). **Dropped:** as with more games, what these networks lack is not positions to learn from. The flags stay, off by default.

## Twice the parts in the cells' weights

A network's weights for each bitboard and cell are sums of 8 products. With 16 (run 51820523301; 256 units, taught, 27,500 steps): 0.4547, 0.4541, against 0.4555, 0.4555 with 8. A gain about as small as what the seed changes, for twice the characters: dropped.

## Networks taught by the large ones do not pass them

Batch 17 of E223 (run 51817108706): taught by q52, q53, tf6 and wb1 with a share of the results, 55,000 steps, half of a full training.

| Network | n0 | n40 |
|---|---|---|
| 512 units, the games of q52 | 0.4517 | 0.4513 |
| 512 units, half of these games (E223's correction) | 0.4510 | 0.4517 |
| the mean of these two | 0.4505 | 0.4507 |
| 256 units | 0.4522 | 0.4529 |
| *q52, a teacher, trained in full on results alone* | *0.4501* | *0.4500* |

Teaching saves time, not error: these stop just short of their teachers. Half of the games does as well as all of them, and the networks stay 12 points off what their teachers say: what they lack is the means to represent it, not games.

**How much could distilling bring?** The owner's question (2026-12-25): train a much larger network, then teach a small one with it. Before training one, its ceiling is measured in games: a bot with the mean of q51, q52 and q53 at full precision (error 0.4487, 0.4487, against v052's 0.4499, 0.4508; 146,600 characters, too slow and too large for CodinGame) plays v052 at the same number of tries, 800 a turn. What it wins is what a perfect student of these three would win.

## Networks that see both sides

The first layer reads the position as the side to act sees it, and a second time as the other side does, with the same weights (`--both`): twice the units for a few more weights in the second layer. Taught, 55,000 steps (batch 18 of E223, run 51816388365), against the same training from one side:

| 256 units | n0 | n40 |
|---|---|---|
| From one side (xb2) | 0.4533 | 0.4537 |
| **From both sides** | **0.4513** | **0.4512** |

A gain of 0.002, about what going from 256 to 512 units gave. The other three of the batch are not taught (they learn from the search's scores and the results alone); error on n0 and n40, beside trainings of E223 with the same steps and weight decay:

| Not taught | From one side | From both sides |
|---|---|---|
| 128 units, 27,500 steps | 0.4611, 0.4617 | **0.4574, 0.4592** |
| 256 units, 27,500 steps | 0.4589, 0.4596 | **0.4576, 0.4577** |
| 256 units, 110,000 steps, decay 0.03 (bf0) | | **0.4496, 0.4500** |
| 512 units, 110,000 steps, decay 0.03 (q52) | 0.4501, 0.4500 | in training |

So 256 units that see both sides judge as well as 512 that see one (q53, v052's large network: 0.4501, 0.4511), for half the weights of the first layer. With wb1, v052's small network (0.4529, 0.4535 alone), bf0 is at 0.4494, 0.4499, and q53 at 0.4499, 0.4508. Two bots of it with wb1, over v052, 2,000 pairs each: **va** keeps its 128 pairs (78,731 characters, a try 4 to 8% longer), **vb** 96 of them, packed more coarsely (74,867 characters, about as fast).

In v052, a large network of 512 units that sees both sides makes a try 18% longer than q53 does (measured with q53 itself and weights of 0 for the other side), which should cost some 7 Elo. Two of them are being trained in full (`e224-both.txt`): one on results alone, one taught by q51, q52 and q53.

## The search's settings, all drawn at once

91,101 games of v052's bot at CodinGame's time, each side drawing each of 32 settings at random (branch `claude/ice-and-fire-e223-factors`, run 51823851649). The Elo of a value over the bot's own, all settings fitted together, each ± 3.9 (95%). Of 58 values tried, some three would leave that range by luck alone.

| Setting | v052 | Lower | Higher |
|---|---|---|---|
| **Share of the hand-made evaluation after turn 8** | 40% | **25%: +11.8** | 60%: -20.6 |
| The same until turn 8 | 80% | 50%: +0.1 | 120%: +0.1 |
| Turns a line looks ahead | 4 | 2: +4.7 | 6: -8.4 |
| Cuts tried at the first step | 8 | 4: -0.3 | 14: +4.0 |
| Cuts tried at the other steps | 4 | 2: +1.1 | 7: +4.3 |
| Replies remembered | 20 | 14: -2.3, 9: -8.4 | |
| Climbs of the opponent for its replies | 2 | 1: -8.6 | 3: -4.9 |
| Share of the time for climbs | 75% | 50%: -1.9 | 95%: -21.6 |
| A plan mended every so many climbs | 2 | | 3: -7.2, never: -44.8 |

The rest is level or worse than v052's value, and the terms of the hand-made evaluation are each at their best as they are. 40% more time is worth 13.0 ± 3.2: a slower, better network is cheap. Better networks need less of the hand-made evaluation, and the trend goes on past the values tried, so five bots play v052, 2,000 pairs each: 25% (**hl25**), 12% (**hl12**) and none (**hl0**) after turn 8, none in the whole game (**hz**, 2,500 characters less), and **hs**, hl25 with a line of 2 turns, 14 cuts at the first step and 7 at the others.

## Seven bots over v052

Run 51834422252, 2,000 pairs each, new maps; one timeout each of hl12 and vb, four of v052:

| Bot | Change | Elo over v052 [95%] |
|---|---|---|
| **va** | bf0, all its pairs, in place of q53 | **+10.9 [+0.5, +21.4]** |
| **vb** | bf0, 96 of its 128 pairs, packed more coarsely | **+10.9 [+0.5, +21.4]** |
| hl25 | the hand-made evaluation at 25% after turn 8 | +4.2 [-5.5, +13.8] |
| hs | hl25, a line of 2 turns, more cuts tried | -2.1 [-12.0, +7.8] |
| hl12 | at 12% | -13.9 [-23.5, -4.4] |
| hl0 | at nothing after turn 8 | -23.0 [-32.5, -13.5] |
| hz | no hand-made evaluation at all | -42.4 [-53.1, -31.9] |

- **Networks that see both sides play better too**, with 6,000 to 10,000 characters less than v052. The two results are equal by chance: the bots, the machines and the faults differ. vb's room allows a larger network or one more.
- **The hand-made evaluation still earns its place.** Its best share is near 25 to 40%, not under: the trend of the settings' study does not go on. 25% is kept for the next bot with new networks, to be tried there again.
- **The three small gains do not add up** (hs under hl25, within the noise): dropped.

## Should the position say where the time goes?

The owner's question (2026-12-25): could a network, or rules, plan the search from the position, for instance more on our turn or more on the opponent's replies? On 3,823 turns of 262 self-play games (branch `claude/ice-and-fire-e224-ways`), the same position was searched six ways, twice each. Each plan was then judged by a search of the opponent's of 150 ms, one for each time. Win chance a turn over v052's way, in %:

| Way | Gain | Another plan |
|---|---|---|
| Placebo (a weight changed by 2%) | -0.07 [-0.18, +0.04] | 43% |
| More on our plans (95% of the time, weak plans dropped sooner) | -0.55 [-0.74, -0.37] | 56% |
| More on the replies (3 climbs, 6 cuts) | -0.06 [-0.20, +0.07] | 56% |
| More on the look-ahead (half the time) | +0.01 [-0.11, +0.11] | 38% |
| Twice the time | **-0.11 [-0.26, +0.04]** | 53% |
| The best of the four at 45 ms, told by one judge, valued by the other | +0.42 [+0.32, +0.54] | |
| The same with the placebo alone: chance | +0.02 [-0.02, +0.07] | |
| Told by a model of the position (trees on 13 numbers), on games it did not see | -0.04 [-0.15, +0.06] | 81% |

The position does not say which way is best. The ways do find plans of different worth, so choosing among the plans found looked like the thing to learn. But the judge fails a test: it does not see that twice the time finds better plans, though 40% more time is worth 13.0 ± 3.2 Elo in games. What it sees may not be strength, and nothing is to be taught by it before a judge passes.

**Which judge sees that more time helps?** The plans found in 11, 22, 45, 90 and 180 ms, each valued by five judges: searches of the opponent's of 150 and 600 ms, 8 games of 6 half-turns, 6 of 12, and 6 whole games, all of 6 ms a turn. 1,313 turns of 117 games (mode `judges`), gain a turn over the plan of 45 ms, in %:

| Judge | 11 ms | 22 ms | 90 ms | 180 ms |
|---|---|---|---|---|
| Search of 150 ms | -1.31 [-1.80, -0.79] | -0.37 [-0.71, +0.03] | +0.08 [-0.30, +0.46] | +0.19 [-0.26, +0.60] |
| Search of 600 ms | -1.35 [-1.91, -0.84] | -0.35 [-0.74, +0.09] | +0.06 [-0.35, +0.47] | +0.26 [-0.14, +0.66] |
| Games of 6 half-turns | -1.76 [-2.86, -0.68] | -0.44 [-1.23, +0.33] | +0.41 [-0.44, +1.34] | +0.14 [-0.72, +1.11] |
| Games of 12 half-turns | -1.09 [-2.44, +0.29] | -0.69 [-1.65, +0.38] | +1.00 [-0.12, +2.11] | +0.98 [-0.29, +2.19] |
| Whole games | -1.42 [-2.85, +0.13] | -0.67 [-1.80, +0.48] | +0.61 [-0.60, +1.83] | +0.58 [-0.65, +1.75] |

Every judge sees that 11 ms are too few. Past 45 ms the searches see almost nothing and the longer games perhaps a gain, but each interval holds 0. A larger measure decides (run 51840657018).

## A second judge of the plans

A search ends with some 40 plans and plays the one with the best worst reply, or the best look-ahead. It knows more of each: every reply's value, what a pass brings, how the networks disagree, what the plan is made of. The six best plans of about 50,000 turns are being valued by games of 12 half-turns, three for each of two judges (branch `claude/ice-and-fire-e224-choices`, mode `choices`). If a model of these numbers chooses better than the search on games it did not see, it goes into a bot.

## The losses of v052 on CodinGame

`codingame-surprise` on the 160 ranking games, judged by v052's own search: 143 of 1,786 normal plies (8.0%) end 50 points or more below the worst reply modeled, 39 (2.2%) lose ten cells or more as foreseen, 2 threats on our HQ were not foreseen. The scale of the score changed with the networks, so the row does not compare with those of older releases.

Of the 34 losses, about nine are collapses in one reply, at turns 7 to 14, that joins moves and trainings; the others slide from about turn 12. A wider model of replies has never paid (E064, E102, E125), so nothing is tried on it. Against zasmu the score of turns 10 and 11 promises 59% of wins and 44% came, over 29 games: to be read again with more.

---
id: E224
date: 2026-12-25
pull_request: "#545"
parent: ice-and-fire-v052
hypothesis: "Networks that judge the positions the search asks about better, and a search tuned again around them, beat `ice-and-fire-v052`."
short: "Short games that choose the plan, a network that sees both sides and spare time spent attacking our best plan beat `ice-and-fire-v052`"
change: "The three best plans compared by short games in place of the deep step; a small network (128 units) asked first, then one of 256 units that sees both sides, both in whole numbers; less time for the same search; replies searched from the worst known one, and the best plan attacked in the time left; 11,628 characters less than v052."
release: ice-and-fire-v053
sprt: accepted
elo: +87.2 [+58.1, +117.6]
pairs: 240
full_time: +87.2 [+58.1, +117.6]
screening: "y2 +93.6 [+86.8, +100.5] over 5,000 pairs, then +90.5 [+85.0, +95.9] over 8,000 (judgement)"
decision: promoted
cg_rank: "Legend, 1st of 107 (1st of 959 overall), score 39.65, ranking ended 2026-12-26: submitted through the API on the owner's approval (submission 42113696, SHA-256 902e282a4c1fc80daec8dc12160065465b5039cd99e712f987bce9dcfe417fa1); 128 of its 160 ranking games won"
---

## In short

- **The bot: y2.** *Short games choose the plan:* the three best plans are each followed by a search of the opponent's turn, then one of ours, for up to two rounds, in 32% of the time. *Two networks,* sm128 (128 units, 48 of its 64 pairs) asked first, then bf0 (256 units that see both sides, 96 of its 128 pairs), both in whole numbers.
- **How these were trained:** the first lines of `games/ice-and-fire/trainer/batches/e224-small.txt` (sm128, run 51860111684, 50 million positions, 30 of them from the newer games of run 51782327350) and of `e223-twins18.txt` (bf0, run 51816388365, 44 million, none of them newer).
- **What gained,** each over v052: the wide network that sees both sides (+11), the short games (+38), the small first network (to about +48), less time for the same search (to about +72), then the worst known reply first, the best plan attacked in the time left and three settings (+91, judged).
- **What did not gain in games:** what tells results better (the best cut to come, networks for the first turns, the networks without the hand-made formula); a second output in place of that formula; other ways to climb; fewer replies searched. *Dropped before any game:* learning the positions the search asks about (the error did not move) and planning the time from the position.
- **On method:** settings all drawn at random in 75,000 games tell gains of 5 to 10 Elo apart, some 20 settings at a time; a screening tells one or two bots apart at that cost.

*Read below in order of time:* each section says what was known then.

## What was known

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

**How much could distilling bring?** The owner's question (2026-12-25): train a much larger network, then teach a small one with it. Before training one, its ceiling is measured in games: a bot with the mean of q51, q52 and q53 at full precision (error 0.4487, 0.4487, against v052's 0.4499, 0.4508; 146,600 characters, too slow and too large for CodinGame) plays v052 at the same number of tries, 800 a turn. What it wins is what a perfect student of these three would win. **+8.9 [+0.5, +17.3], 3,000 pairs, no fault.** So a perfect student of three networks of 512 units brings some 9 Elo: the error of a network that the bot can hold is no longer what costs most, and no very large teacher is trained for now.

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

In v052, a large network of 512 units that sees both sides makes a try 18% longer than q53 does (measured with q53 itself and weights of 0 for the other side), which should cost some 7 Elo. Two of them were trained in full (`e224-both.txt`, on the branch `claude/ice-and-fire-e224-fits` as the next batch): one on results alone, one taught by q51, q52 and q53.

Smaller ones (`e224-both2.txt`, run 51833857794): 128 units on results alone, in full, 0.4519 and 0.4530 (n0 and n40), and taught 0.4522 and 0.4527, both under the 256 units of one side that v052 asks first (0.4529 and 0.4535). Pairs, whole:

| First, then second | n0 | n40 |
|---|---|---|
| wb1, q53 (v052) | 0.4499 | 0.4508 |
| wb1, bf0 (va) | 0.4494 | 0.4499 |
| 128 of both sides, bf0 (we) | 0.4493 | 0.4500 |
| 128 of both sides, q53 (wf) | 0.4492 | 0.4504 |
| **bf0, q53 (wc)** | **0.4482** | **0.4489** |
| **bf0, q52 (wd)** | **0.4483** | **0.4485** |

A pair of wc's kind errs as little as the best three of before. A try takes it 24% longer than v052's, 11% for we and wf. The 1,024 units of one side, in full: 0.4491 and 0.4481 alone, against 0.4501 and 0.4511 for the 512 of q53: twice the units for little.

**They play worse all the same** (run 51853641115, 2,000 pairs each, the hand-made evaluation at 25% after turn 8, faults 3 of wc's against 1):

| Bot | Elo over v052 [95%] |
|---|---|
| wd | -3.1 [-13.5, +7.3] |
| wc | -9.0 [-19.5, +1.4] |
| we | -20.9 [-31.3, -10.5] |
| wf | -23.7 [-34.2, -13.2] |

All four ask a network of both sides first, which no bot did before; va and vb, which gain, ask wb1 first. It is not a mistake in the code: with the two networks always asked, first and second can be exchanged without a move changing (12 games of each of two pairs). The time explains 4 to 8 points. At equal tries (800) they lose nothing: we over va25 +5.4 [-9.8, +20.7], 900 pairs; the same two pairs, both networks always asked, -8.9 [-26.2, +8.2], 700 pairs. So it is the time or chance. Timed on three of GitHub's machines (run 51859665272), over v052's bot at equal tries: va25 +2 to +3%, vb25 -4 to -6%, we +10 to +13%, wf +11 to +13%, wc and wd +26 to +27%, which does not explain more than those 4 to 8 points.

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

**With the hand-made evaluation at 25% after turn 8** (run 51846475840, 2,000 pairs each, new maps, no fault): **vb25 +16.3 [+5.9, +26.8]**, va25 +6.8 [-3.5, +17.0]. Whole or trimmed, the network that sees both sides brings about 10; nothing says yet that 25% adds to it.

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

**Which judge sees that more time helps?** The plans found in 11, 22, 45, 90 and 180 ms, each valued by five judges: searches of the opponent's of 150 and 600 ms, 8 games of 6 half-turns, 6 of 12, and 6 whole games, all of 6 ms a turn. 5,629 turns of 518 games (mode `judges`, run 51840657018, stopped once this was clear), gain a turn over the plan of 45 ms, in %:

| Judge | 11 ms | 22 ms | 90 ms | 180 ms |
|---|---|---|---|---|
| Search of 150 ms | -1.39 [-1.63, -1.16] | -0.49 [-0.64, -0.33] | +0.21 [+0.05, +0.35] | +0.17 [+0.01, +0.33] |
| Search of 600 ms | -1.38 [-1.63, -1.13] | -0.50 [-0.66, -0.33] | +0.15 [+0.00, +0.32] | +0.16 [+0.01, +0.31] |
| Games of 6 half-turns | -1.25 [-1.76, -0.77] | -0.62 [-1.04, -0.24] | +0.48 [+0.08, +0.88] | +0.73 [+0.27, +1.18] |
| Games of 12 half-turns | -1.75 [-2.38, -1.14] | -0.78 [-1.33, -0.26] | +0.36 [-0.17, +0.88] | +0.53 [-0.02, +1.07] |
| Whole games | -1.49 [-2.18, -0.73] | -0.76 [-1.32, -0.18] | +0.69 [+0.09, +1.26] | +0.72 [+0.09, +1.30] |

All five order the times as games do. So the longer search was a fair judge after all: it had too few turns above to see so small a gain. Games see perhaps more of it, at three times the noise.

## A second judge of the plans

A search ends with some 40 plans and plays the one with the best worst reply, or the best look-ahead. It knows more of each: every reply's value, what a pass brings, how the networks disagree, what the plan is made of. The six best plans of about 50,000 turns are being valued by games of 12 half-turns, three for each of two judges (branch `claude/ice-and-fire-e224-choices`, mode `choices`). If a model of these numbers chooses better than the search on games it did not see, it goes into a bot.

On 21,423 turns of 1,501 games (run 51841512422, stopped there), win chance a turn over the plan played, in %:

| Who chooses among the six plans | Gain |
|---|---|
| A linear model of these numbers, when it sees 1% or more | +0.13 [+0.04, +0.23], the best of 4 thresholds |
| Boosted trees, the same | +0.05 [-0.06, +0.14] |
| **Three of the games, valued by the other three** | **+8.34 [+7.99, +8.70]** |

The search's own numbers hold nearly nothing more. Games played on hold a great deal, or seem to: those that choose and those that value are played by the same bot from the same position, so they may only share what that bot happens to do next, which another opponent would not. In games: the same bot, choosing among its six plans by games of a few tries a turn played on from each (`ROLL=GAMES,TRIES,HALF-TURNS`, branch `claude/ice-and-fire-e224-roll`), against v052 at 800 tries for both. It takes 0.3 s a turn at the median, so this too is a ceiling.

| Games a plan, tries a turn, half-turns | Elo over v052 [95%] | Pairs |
|---|---|---|
| **4 games, 150 tries, 4 half-turns** | **+102.5 [+87.4, +118.0]** | 1,060 |
| 4 games, 150 tries, 12 half-turns | +45.4 [+17.8, +73.7] | 300 |
| 1 game, 150 tries, 12 half-turns | +38.6 [+26.5, +50.8] | 1,520 |
| 4 games, 50 tries, 12 half-turns | -30.2 [-42.1, -18.4] | 1,660 |

Run 51846276806, stopped after its first eight parts, and 300 pairs here. Short games by a good search beat longer ones, and games by a poor one mislead.

**These numbers flatter the games: they were given their time on top.** The control, run too late: v052 itself gains +55.1 [+7.7, +104.6] at 1,600 tries, +75.6 [+19.6, +135.8] and +76.5 [+15.0, +143.1] at 2,400, +88.7 [+23.4, +160.9] at 5,000 (60 or 70 pairs each). Beside the time taken, against v052 at 800 tries (runs 51846276806 and 51849035643, the second stopped halfway):

| Bot | Time over v052's | Elo [95%] |
|---|---|---|
| v052, 1,600 tries | 1.7 | +55 |
| v052, 2,400 tries | 2.3 to 2.4 | +76 |
| v052, 5,000 tries | 3.9 | +89 |
| 1 game of 1 half-turn, 150 tries, 6 plans | 2.0 | +104.1 [+90.1, +118.5] |
| 1 game of 2 | 2.4 | +110.6 [+99.2, +122.1] |
| **1 game of 1, 300 tries** | 2.8 | **+159.4 [+145.0, +174.3]** |
| 4 games of 0 | 3.0 | +100.2 [+85.4, +115.4] |
| 4 games of 1 | 4.8 | +130.2 [+116.0, +144.9] |
| 2 games of 4 | 5.7 | +94.5 [+74.3, +115.4] |
| 4 games of 2 | 6.8 | +119.9 [+98.6, +142.1] |

At equal time they lead v052 when both have nearly three times CodinGame's: v052 stops gaining, they do not. Against v049, which has other networks, 1 game of 2 half-turns on 3 plans takes +294.6 [+263.8, +329.8] where v052 takes +226.3 [+197.8, +257.6] on the same maps: some of the gain, not all, comes from an opponent that thinks alike.

**In the bot's own 45 ms** (branch `claude/ice-and-fire-e224-non312` and five others, run 51850401471): the climbs stop earlier, and the games take the place of the deep step of E119. The first search of a game starts from the worst reply already found for that plan, the others from what the nearest game found. 1,000 pairs each, no fault:

| Plans, half-turns, share of the time | Elo over v052 [95%] |
|---|---|
| **4 plans, 1 half-turn, 45%** | **+11.5 [-3.1, +26.1]** |
| 3 plans, 2 half-turns, 30% | -16.7 [-31.6, -1.8] |
| 3 plans, 2 half-turns, 45% | -20.9 [-35.8, -6.0] |
| 3 plans, 2 half-turns, 60% | -57.5 [-72.7, -42.5] |
| 3 plans, 4 half-turns, 55% | -104.9 [-121.3, -88.8] |
| 6 plans, 2 half-turns, 60% | -155.1 [-172.6, -138.4] |

The time is what lacks: each half-turn more takes it from the searches of the others. The shortest game that still holds a search of the opponent's and one of ours is the one to tune: games that draw 25 settings at random at equal time, the deep step of v052 among them (branch `claude/ice-and-fire-e224-tune`, run 51852703452, stopped at half: 53,370 games). Elo over the value of the bot of that run, all fitted together:

| Setting | Value | Others |
|---|---|---|
| Share of the time | 45% | 20%: +12.0 ± 6.4, 32%: +9.9 ± 6.4, 60%: -25.5 ± 6.4 |
| Plans | 3 | 2: -2.3 ± 6.7, 4: -6.2 ± 6.7, 6: -40.1 ± 6.7 |
| Half-turns | 1 | none: +9.1 ± 7.3, 2: -22.1 ± 6.4, 3: -43.7 ± 6.4 |
| Games of each plan | 1 | 2: -14.6 ± 4.5 |
| The plan's own score beside the game's | 0% | 50%: +10.6 ± 5.5, 100%: +11.8 ± 5.5 |
| The search before the last in the value | 0% | 30%: +14.3 ± 6.1, 50%: +15.5 ± 6.1 |
| 40% more time | | +45.4 ± 4.2, against +13.0 ± 3.2 for v052 |

The searches in the games lose nothing with less (one climb of the opponent's +4.8 ± 4.2, half the tries of a reply +4.1 ± 5.1). Together, 20 or 32% of the time, 50% of the plan's own score and 30% of the search before the last: **+54 to +56 ± 11 over the deep step at equal time**, the first half of the games having given +50 to +54.

**In games, at CodinGame's time** (run 51857508000, 2,000 pairs each, new maps, 2 timeouts against 1), with 50% of the plan's score and 30% of the search before the last, and no plan mended within the games:

| Bot | Elo over v052 [95%] |
|---|---|
| **h1**: 3 plans, 1 half-turn, 32% of the time, the networks of vb25 | **+38.2 [+27.8, +48.7]** |
| **g1**: the same, the networks of v052 | **+33.5 [+23.1, +43.9]** |
| g3: 4 plans, the opponent's search alone, 25% | +26.5 [+15.8, +37.2] |
| g2: 4 plans, 1 half-turn, 25% | +19.8 [+9.5, +30.2] |

The best of E224 so far, and the first gain of the search since E223. A second round of random settings follows (run 51859754193): plans far behind left after the opponent's search, a margin for the search's choice, the first network alone in the games, the replies known already given to our search in them.

Half of the second round (50,059 games) finds nothing more: every setting of the first is within its interval of the best, but for less time in the games (10%: +7.0 ± 6.5, 17%: +4.2 ± 6.5, 33%: -4.8 ± 6.5, over 25%), and the new ones bring nothing (the first network alone in the games +1.8 ± 4.6, plans 8 points behind left +4.0 ± 6.6, a margin of 25 points for the search's choice -13.8 ± 5.7).

## Smaller networks to be asked first

Since 40% more time is worth +45 to a bot with short games, a first network that costs less may gain, even if it tells a little less.

**Choosing the units.** The packer keeps the pairs of units with the largest variance times weights, one by one, and replaces the others by their means. Of wb1's 128 pairs, 42 never change on 12,000 positions, so that 88 lose nothing. For fewer, choosing the pairs together (leaving out, at each step, the pair that the others replace best) and fitting the second layer again by least squares (nothing else is trained) is much better. Points off the full network, on positions of other games:

| Pairs kept | wb1, as today | wb1, chosen together | bf0, as today | bf0, chosen together |
|---|---|---|---|---|
| 96 | 0 | 0 | 3.9 | 3.2 |
| 72 | 9.3 | 6.9 | 20.4 | 13.5 |
| 64 | 16.4 | 9.6 | 28.4 | 17.0 |
| 48 | 48.9 | 16.3 | 43.2 | 24.5 |
| 40 | 63.8 | 19.5 | - | - |

The error on the results, over that of wb1 (0.4529 on n0, 0.4535 on n40): 48 pairs +0.0117 and +0.0104 as today, +0.0062 and +0.0047 chosen together. **A network trained small is better still for its size:** 64 units (32 pairs), taught by the large ones, 0.4585 and 0.4592 (run 51860111684), as good as wb1 cut to 48 pairs.

**In a bot,** beside bf0 with 96 pairs, with the short games (h1's):

| Bot | First network | Error of the pair, n0 and n40 | Time at equal tries |
|---|---|---|---|
| h1 | wb1, 88 pairs | 0.4495, 0.4499 | |
| h8 | wb1, 64 pairs chosen together | 0.4502, 0.4508 | -4 to -6% |
| h7 | wb1, 48 pairs chosen together | 0.4512, 0.4516 | -10% |
| h6 | 64 units, 32 pairs | 0.4516, 0.4521 | -12 to -13% |

**Played** (run 51865306601, 2,000 pairs each over v052; a timeout each of h1 and h7, two of v052):

| Bot | Elo over v052 [95%] |
|---|---|
| h8 | +46.3 [+35.9, +56.8] |
| h6 | +43.7 [+33.1, +54.3] |
| k6 | +38.4 [+28.0, +48.8] |
| h1 | +37.5 [+27.0, +48.0] |
| k7 | +25.1 [+14.4, +35.8] |
| h7 | +19.1 [+8.7, +29.6] |

h1 repeats its +38.2. h8 and h6 are ahead of it by less than the noise; h7, wb1 cut to 48 pairs, is behind. Less time in the short games (k6 and k7) brings nothing.

**More small networks,** taught by the same large ones (run 51860111684), beside bf0 with 96 pairs:

| First network | Error of the pair, n0 and n40 | Time at equal tries, over h1's |
|---|---|---|
| 128 units, all of its 56 pairs that change | 0.4501, 0.4502 | |
| the same, 48 pairs chosen together (i3) | 0.4503, 0.4504 | -12 to -13% |
| the same, 40 pairs chosen together | 0.4513, 0.4509 | -10 to -14% |
| 64 units that see both sides, 32 pairs | 0.4503, 0.4514 | -2 to -3% |

i3 costs what h7 does and tells more: a small network trained as such, then cut a little, is the best first network so far.

Under test in games, over v052 on the same maps, with k6 and k7: h6 and h7 with 18% of the time in the short games instead of 32%.

## Other ways to climb

The owner asked (2026-12-25) whether something other than a greedy climb would do better. Measured before any game: on 75 positions from turn 6 of six recorded games, each way gets the same time and the same replies (those the turn's search found); the score is the plan's worst reply, differences cut at 60 points.

| Way, 12 ms | Points over today's [95%] |
|---|---|
| Beam search, 4 partial plans, then 8 | -8.1 ± 4.9 |
| Simulated annealing (add, remove, exchange) | -7.2 ± 4.9 |
| Restarts alone, no mending | -5.5 ± 3.3 |
| Two good plans joined, one climb in two | about -3 |
| Mending, then one to three commands out at random, from the 2 best plans | +2.0 ± 1.8 (better in 19%, worse in 4%) |

Today's way ends about 10 points under the best plan known (8 with 36 ms: it runs out of first actions and of commands to take out, and stops). E127 had found better-scored plans the same way with no gain in games: they beat the few replies known. The short games now search the opponent's turn after the plans they compare.

**The worst reply softened** (`-s ln sum exp(-v / s)`), so that answering one of two threats as bad counts: a first measure gave +5 to +6 points at 5 ms, and was wrong: today's way always ran first, with cold caches. With the caches warmed, the ways in random order and three runs each, it is below today's: over 6 points -3.7 ± 2.5 at 2.5 ms, -1.8 ± 2.5 at 5 ms, -1.6 ± 2.5 at 12 ms; against replies searched afresh, -2.4 ± 3.8, -1.0 ± 4.1 and +0.5 ± 3.3. Dropped, with no game. In the same run the random removals are at +1.6 ± 2.4 over today's at 12 ms, and nothing at 2.5 and 5 ms.

**The cuts offered** (the owner's question), measured the same way, over 8 at a climb's first step and 4 at the next ones, of at most 7 trainings; at 12 ms, then with replies searched afresh:

| Offered | 12 ms | Fresh replies |
|---|---|---|
| 4 then 4 | +1.5 ± 1.7 | +3.0 ± 2.6 |
| 2 then 2 | -1.1 ± 3.6 | +0.4 ± 3.9 |
| none | -5.3 ± 4.0 | -0.9 ± 4.8 |
| 16 then 8 | -0.6 ± 2.1 | +2.0 ± 2.5 |
| up to 12 trainings | +1.3 ± 2.8 | +1.2 ± 1.7 |
| up to 5 trainings | -1.3 ± 2.2 | -0.7 ± 2.5 |

At 2.5 and 5 ms, all but none, and 2 then 2, are level. In 4% of the turns the finder has a cut of more than 7 trainings. The best plan holds one of the cuts found in 19 of 75 turns: one of the 4 best in 14, the 5th to 8th in 2, a later one in 3.

**The opponent's cuts ranked by the networks** instead of the formula: of 60 turns with cuts, the worst of 12 cuts is worse than every reply found today in 2%. The opponent's climbs find them already. Dropped.

**The plans that the short games compare are nearly the same:** at the median the second differs from the first by one command exchanged, and in 40 to 50% of the turns both others do.

**Played** (run 51870040072, 3,000 pairs each over v052; timeouts: f5 1, r2 2, v052 1 against r2), from h1 but for i3:

| Bot | What changes | Elo over v052 [95%] |
|---|---|---|
| i3 | the small first network above (128 units, 48 pairs) | +42.6 [+34.0, +51.3] |
| c4 | 4 cuts at the first step, then 4 | +33.2 [+24.6, +41.9] |
| f3 | each plan compared differs from the better ones by 3 commands or more | +30.0 [+21.4, +38.6] |
| r2 | random removals, up to 400 climbs instead of 56 | +28.1 [+19.4, +36.8] |
| f5 | as f3, by 5 commands | +24.8 [+16.1, +33.6] |

h1 had +38.2 and +37.5 over v052. None of the four changes of the search gains; f5 and r2 are behind. i3 is level with h6 and h8.

**What a greedy climb cannot see, from the code** (the owner asked for a theoretical look first, 2026-12-26). All five were then measured (below); none gains.

1. *The actions offered were chosen with the hand-made evaluation.* No training on our own cells (E045), only the mine spots farthest from the enemy (E141), only towers that lower a threat (E026), each training at the lowest level that may enter. Each was judged before the networks (E218); what is never offered can never be found, however good the climb.
2. *Gold is a budget, and the climb takes the largest gain first, whatever it costs.* A gain of 12 for 30 gold comes before two of 8 for 10 gold each. The known remedy for a greedy choice under a budget is to run it also by gain per cost and keep the better. Never tried here: E127's splits forced the spending, E109 ordered it by a table. Climbs that charge each gold spent a price, another at each restart, would also give plans that differ more to the short games.
3. *Two actions that gain only together* are found only when offered as one (cuts, a step and a tower). A step that lets another unit of ours take the cell left is not offered.
4. *Climbs that meet again.* The next action depends only on the state, the replies and the last gains, so a climb that reaches a state seen with the same replies mostly ends at the same end: of about 40 plans a turn, 31 ends differ. Such a climb can stop there.
5. *The last step of every climb tries all that is left* to show that nothing gains: with about 27 tries a climb and 28 to 42 actions at the root, most tries go there. After a mend, only the actions near what changed need trying again.

**Measured,** each way with 12 ms and the same replies, against those replies, then against replies searched afresh; caches warmed, ways in random order. First on the 75 positions:

| Offered besides today's actions | Known replies | Fresh replies |
|---|---|---|
| trainings on our own cells | -2.8 ± 2.7 | |
| all our mine spots | -0.2 ± 0.5 | |
| towers without the filter | -1.9 ± 2.4 | |
| one level higher than needed | -1.5 ± 2.3 | |
| a step, then a training on the cell left | +0.2 ± 1.7 | -3.3 ± 3.2 |
| all of them | -2.8 ± 3.7 | |

Then on 582 positions, from turn 6 of 24 recorded games of h1:

| Way | Known replies | Fresh replies |
|---|---|---|
| Random removals | -0.2 ± 0.8 | +0.8 ± 1.0 |
| Climbs that charge each gold spent 0.5, 1 and -0.5 points | -0.1 ± 0.7 | -0.1 ± 1.0 |
| The same with 0.5 and 1 | 0.0 ± 0.6 | +1.0 ± 1.0 |
| Both | -0.3 ± 0.9 | +0.4 ± 1.0 |
| A climb that meets a state already explored stops | +0.2 ± 0.7 | -0.3 ± 0.9 |
| The last step leaves out the actions whose last gain is below -40 | -3.5 ± 1.3 | -3.4 ± 1.5 |
| The same below -10 | -5.7 ± 1.5 | -4.0 ± 1.7 |
| Each step looks at all the actions, not only those that may beat the best so far | -1.3 ± 1.2 | +0.5 ± 1.5 |
| Each step takes the first action that gains half of the best last gain | -1.3 ± 1.0 | -0.6 ± 1.4 |

The +2.0 of the random removals on 75 positions was luck. 43% of a turn's tries are in the last steps of climbs and 13% follow a position already met, but neither is waste: an action that lost 40 points early in a climb often gains later. The climb is at a local best; more is to be had from what scores the plans than from how they are climbed.

**Two networks of 512 units that see both sides** (run 51831245585) ran out of their time at 88,000 of 110,000 steps and left nothing; not run again, since 1,024 units of one side tell little more than 256 of both.

## What the hand-made evaluation is for

The networks tell results better without it (i3's pair: 0.4503 and 0.4504 without, 0.4539 and 0.4543 with 40%), on the plans that the search proposes with a network alone too, yet the bot without it loses 42 Elo. Either it guides the climb (it answers to every cell, where a network taught on results may hardly move), or it corrects the choice (the search picks what its evaluation overrates). Five bots from h1 over v052 say which: it counts in the climbs of both sides only (pc), in the choice of the plan and in the damage of the replies only (pj), not in the opponent's climbs (pu), nowhere (pn), everywhere (p0, which plays as h1 does, 612 turns).

**One more output on the first layer can stand for it** (the owner's question, 2026-12-26). A linear output fitted by least squares on the first layer's units, on 21,000 positions of one file and measured on 12,000 of another:

| Network, and what is read | All positions: share of the variance told | Between plans of one turn |
|---|---|---|
| bf0, its score alone | 0.910 | 0.528 |
| bf0, its first layer | 0.974 | 0.891 |
| 128 units (i3's), its score alone | 0.916 | 0.578 |
| 128 units (i3's), its first layer | 0.971 | 0.883 |

So the first layer holds the formula, and the layers after it lose half of what tells two plans apart. Such an output takes 107 weights on i3's first network, in place of some 2,500 characters and part of 7 to 9% of the time. It could then be fitted on something better than the formula.

**Written as a bot** (j1, i3 with such an output in place of the formula): fitted on what i3's own searches ask, 243,573 scores, one set of weights until turn 8 and one after. Within a turn it tells 95% of the formula's variance at turns 1 to 8, 87% at 9 to 15 and 72% later, and is off by 7.8 points once at its share of 25%. The bot is 1,831 characters shorter and takes the same time (-3% to +1%).

**Played** (run 51871910553, 2,000 pairs each over v052; timeouts: pn 1, v052 2 against pc):

| Bot | Where the formula counts | Elo over v052 [95%] |
|---|---|---|
| p0 | everywhere, as in h1 | +36.6 [+26.0, +47.3] |
| pc | in the climbs of both sides only | +9.9 [-0.7, +20.5] |
| pj | in the choice of the plan and the damage of the replies only | +3.6 [-6.8, +14.1] |
| pn | nowhere | -12.7 [-23.2, -2.2] |
| i3 | everywhere, with the small first network | +49.8 [+39.4, +60.4] |
| j1 | i3 with the second output in its place | +36.3 [+25.8, +46.8] |

So the formula does both: it guides the climbs and it corrects the choice: of its 49 Elo, the climbs alone bring 23 and the choice alone 16, each ± 15 (pu was not played). i3 repeats its +42.6: about +45 over 5,000 pairs. The second output does not do better than the formula it copies, and the characters it saves are not needed now: not taken.

## What the networks do not see

**A network judges a position without playing on.** On the first positions of n0 and n40 (66,795 with a result, 38,073 and 28,722), the score of the generator's search tells much beyond i3's two networks. The loss of the results is over that of the networks alone, each fitted on one file and measured on the other:

| Told besides the networks' mean | n0 to n40 | n40 to n0 |
|---|---|---|
| the score of a whole search | -0.0205 ± 0.0023 | -0.0205 ± 0.0019 |
| the side to act climbs once, no reply (30 scores) | -0.0056 ± 0.0019 | -0.0046 ± 0.0017 |
| the best of passing and its 3 best cuts, by the networks (4 scores) | -0.0029 ± 0.0013 | -0.0034 ± 0.0013 |
| **the worth of its best cut, by a formula (under 1 µs)** | -0.0026 ± 0.0008 | -0.0020 ± 0.0007 |
| the other side's best cut, after its income | -0.0002 ± 0.0002 | +0.0001 ± 0.0003 |
| land reached first, room to move, room to train | -0.0002 to +0.0001 | |
| the hand-made formula | -0.0004 ± 0.0003 | -0.0004 ± 0.0002 |

(The climb and the 3 cuts on half of the positions.) What separates our networks is 0.001 to 0.005, so most of what is left to gain is in what the next turns bring, not in the board as it stands. The search's score differs from what the networks lead to expect by 36 points (standard deviation): the climb of the side to act tells 20% of that, the rest is in the replies.

**The best cut to come:** cuts of at most 3 trainings that the side to act can pay for, worth 36 points for the root of the cells cut off less 1.5 a gold. Asked again by what the networks think of each cut, by a cost for each cut, by the units, the buildings and the income, the formula tells no more (-0.0025 to -0.0030). Nor does a small layer or trees that also read the 11 numbers (-0.0018 to -0.0033): adding it to the score is enough, and no network has to be trained again.

| Bot, from i3 | When the cut is looked for | Time at equal tries |
|---|---|---|
| m2 | always, by the cut finder | +74% |
| m1 | when both networks are asked, by the cut finder | +24% |
| m4 | when it can change what the first network settles, by a search of its own, 4 times faster | +22% |
| m7 | as m4, at most 2 trainings | +4 to +14% |
| m5 | when both networks are asked, by the same search | +6 to +9% |

**Played** (run 51871910553, 2,000 pairs each over v052, a timeout of v052 against m1): m1 -33.3 [-44.0, -22.6] and m2 -58.9 [-69.8, -48.2], where i3 has +49.8. At 12 Elo for a tenth of the time, m1's 24% costs some 30 Elo of its 83 and m2's 74% some 70 to 90 of its 109: the cut itself plays worse, though it tells results better. m4, m5 and m7 were stopped before they played.

**What tells results better can play worse:** the hand-made formula and the cut to come both say so. A likely reason for the cut: a leaf comes after a reply that was found for another plan, so nothing there answers the threat that this plan has just made. Points for a cut still to come then reward threats that a real opponent would parry, and putting the cut off. Under test in games, over v052, from the clean bot (x3, below):

| Bot | What changes |
|---|---|
| t2, t5 | 2 or 5 points for each active cell that the plan takes from the opponent now |
| tg | 2 points for that, and 2 for each active cell that we gain |
| d25, d50 | a quarter or half of what the two networks differ by is taken off the score of the side that searches: a plan that only one of them likes is doubtful |
| co | the cut to come counts in the opponent's searches alone, so that its replies parry it |
| cm, cs | 30% or 70% of our cut to come is taken off in our own searches |
| cx | co and cm together |

**Played** (runs 51874398042 and 51876072440, 2,000 pairs each; timeouts: cm 1, co 1, v052 1 against cm and 2 against co):

| Bot | Elo over v052 [95%] |
|---|---|
| **x3** | **+54.5 [+43.8, +65.3]** |
| tg | +51.8 [+41.3, +62.4] |
| t2 | +50.0 [+39.5, +60.6] |
| d25 | +40.5 [+30.1, +51.0] |
| t5 | +39.4 [+28.9, +50.0] |
| cm | +33.8 [+23.1, +44.6] |
| co | +11.5 [+1.0, +22.0] |
| d50 | +11.1 [+0.7, +21.6] |
| cx | +5.4 [-5.1, +15.9] |
| cs | +3.3 [-7.2, +13.8] |

None gains. The cut to come loses however it is counted, and is dropped; so are the points for land taken now and the doubt where the networks differ. x3 is i3 in cleaner code: together about +48 over 7,000 pairs.

**The clean bot:** i3 with the short games written for the release (one game a plan, no switch left) and the deep step they replace taken out. It answers as i3 does on 522 turns of 12 games, in 68,472 characters instead of 71,614.

## Less time for the same search

What scores the plans is at a local best, and the climbs too, so what is left is time: 40% more of it brings 28 to 45 Elo, about 12 for a tenth.

**The networks in whole numbers (n8).** The two networks took 41% of the bot's time. Their first layer now adds 16-bit numbers, and the second keeps the 12 pairs of outputs, of 16, that count (the others weigh under 0.005): 33%, and the whole search takes 7 to 8% less time at equal tries. The scores stay within the 0.1 point that the tests allow.

**The cut finder's cache (u1).** It was keyed by the whole position, so an action far from the opponent's land made it search again. Its key is now what the finder reads: the opponent's land and what stands there, our cells next to it, our cells cut off, and between which two amounts of gold the answer is the same. Same answers, 4% less time.

**The boards rewritten (u3).** In 14 pairs among the 51 boards, one lies in the other, so a cell that changes often changes in both. The larger is now read without the smaller, with weights changed to match: 31.9 cells change a score instead of 38.6, for the same outputs. 1.4% less time.

**Replies far from the worst are left out (s20).** A try is scored by the worst of up to 20 replies, and three times in four the worst stays the same one from an action to the next. On 54,131 tries that beat the best so far, a rule was weighed against asking all 15 replies held on average: leave out a reply that was, before the action, more than some margin above the worst reply so far, unless it enters a cell next to one that the action changes.

| Margin | Replies asked | Score too high | by more than 10 points |
|---|---|---|---|
| 0 | 9.3 | 1.4% | 0.5% |
| **20** | **10.6** | **0.7%** | **0.3%** |
| 40 | 11.6 | 0.5% | 0.2% |
| 0, whatever the action changes | 5.3 | 6.0% | 3.2% |

With no margin the search takes 7 to 8% less time, with 20 points 6 to 7%.

**The scores remembered in 8 bytes each.** The two tables of scores took 5% of the time in look-ups alone, being too large for the processor's near cache. An entry now takes 8 bytes instead of 24: 32 bits that stand for the position, and the score. Same answers on 12 games, 2 to 3% less time. Twice or four times as many entries gain nothing.

**One search for all the numbers of cuts.** The cut finder was asked for the best 3, 4 or 8 cuts of a position, and searched for each number. The best 3 are the first 3 of the best 8, so one search now serves all: same answers, 1% less time.

**Sizes.** The networks cannot be cut further, measured by the distance to the whole networks' outputs (points, after a refit): 96 pairs of the wide one are 3.0 off, 88 7.1, 80 10.2, 72 13.5; 48 pairs of the small one 4.4, 40 15.2.

**Rounding.** Weights in steps of 0.00125 instead of about 0.0025 take 4,300 characters more and no time, and bring the bot's networks from 4.5 and 6.2 points off the whole ones to 3.0 and 4.4.

Tried and left out:

| What | Time |
|---|---|
| Keep the first layer of the climb's current plan too, and three positions a place, as starting points | -1 to -2.6% more, for three times the memory |
| Take the kept position nearest by land rather than the last one | none |
| Compute the hand-made formula only when it can change the answer (half of its calls) | none |
| Flood the larger side of a joint from its far end in the formula's cut (7% of the time) | 0 to +0.9% |
| Keep the walk that finds the joints, by land | +5.5% |
| Walk once the cut finder's chains that take the same cells and end on the same one | 1% of the chains, not written |
| After a plan, leave out the opponent's actions that lost by 15 points or more after the nearest plan before, away from what differs: 12 tries instead of 21 in its first step | -1.7% |
| Compile the file in one piece instead of the compiler's 16 | nothing |
| List the words of the boards that changed before reading their cells | none (+6.8% with the words copied) |
| Flood what a joint cuts off, rather than the rest | none |
| Ask the wide network less often in the opponent's searches: within 10 points, within 0, never | none, none, -4.7% |
| Rank the tries by the reply asked first, and ask the others for the most promising alone (5% fewer scores, the same choice) | none |

**Played** (runs 51878888105 and 51880782014, 3,000 pairs each over v052; timeouts: 2 of uc, 1 of v052):

| Bot | What it is | Elo over v052 [95%] |
|---|---|---|
| ws | u1, each turn starts from the plan and the replies of the nearest of the last turn's short games | +64.2 [+55.4, +73.0] |
| q16 | n8, the second network asked within 16 points instead of 20 | +60.6 [+51.8, +69.4] |
| q28 | n8, within 28 points | +60.6 [+51.9, +69.3] |
| **u1** | the cut finder's cache | **+58.8 [+50.2, +67.5]** |
| uc | u1, the finder never trains on land that its own chain has cut off (-2% time) | +56.3 [+47.7, +65.0] |
| q12 | n8, within 12 points | +54.3 [+45.6, +63.0] |
| **n8** | the networks in whole numbers | **+51.8 [+43.0, +60.6]** |
| wm | as ws, the replies alone | +48.5 [+39.8, +57.2] |

Then u3 and the replies left out (run 51882397444, 3,000 pairs each over v052; timeouts: 1 of s0, 1 of v052):

| Bot | Margin | Elo over v052 [95%] |
|---|---|---|
| **s20** | 20 points | **+72.1 [+63.4, +81.0]** |
| u3 | all replies asked | +66.3 [+57.8, +75.0] |
| s0 | 0 | +59.8 [+51.2, +68.4] |

s20 becomes the bot. Its lead on u3 is what 6 to 7% of the time should bring, and is within the noise.

The margin within which the second network is asked does not matter, and stays at 20. Together these bots are at about +57. None is told apart from its control by its own games.

Nothing else outside the networks takes more than 7%. Several threads are no way out: a bot on CodinGame has one processor (forum topics 191391 and 22616).

## Networks of their own for the first turns

A network that goes on learning from turns 1 to 9 alone (27,500 steps, run 51880405759) tells their results better, on both test sets. Cut to the bot's sizes, which loses nothing, against the bot's pair:

| Turns | The bot's pair | The same, trained on for turns 1 to 9 |
|---|---|---|
| 2 to 4 | 0.5092, 0.5134 | 0.5056, 0.5100 |
| 5 and 6 | 0.5476, 0.5425 | 0.5453, 0.5417 |
| 7 and 8 | 0.5340, 0.5366 | 0.5282, 0.5328 |

Teaching them by four other networks adds nothing. **Played** until turn 8 in s20 (run 51884902137, 3,000 pairs each over v052, a timeout of v052):

| Bot | Networks until turn 8 | Elo over v052 [95%] |
|---|---|---|
| s20 | the bot's | +72.1 [+63.4, +81.0] |
| e4 | both of their own | +57.6 [+49.0, +66.3] |
| e3 | the wide one of its own | +57.0 [+48.4, +65.7] |
| e5 | as e4, and half of the hand-made formula instead of 80% | +47.3 [+38.6, +56.0] |

They bring nothing, for 24,000 characters: dropped, and the longer trainings stopped (run 51886065309). It is the third time in this experiment that what tells results better does not play better, after the formula and the cut to come.

## Which turns gain from more time

Each side draws the time of its turns, by phase (run 51886145183, 78,417 games of the bot of the settings' study, before "Less time for the same search"):

| Turns | Time | Elo |
|---|---|---|
| 1 | a tenth | +4.5 ± 3.5 |
| 2 to 6 | 4 times | +8.8 ± 3.5 |
| **7 to 14** | **1.4 times** | **+30.6 ± 3.5** |
| 15 on | 1.4 times | +14.8 ± 3.5 |

40% more time in all turns is worth about 50, and most of it is made in turns 7 to 14, where the front lines meet. What the first turns leave unused is worth little there: four times the time brings less than 9.

## The time left over in the first turns

At turns 2 to 5 the plans run out after 5 to 15 ms of the 41, and the rest was not used. The short games can go on for more rounds of both sides' turns while each search has 1.5 ms. **Played**, from s0 (run 51883607557, 3,000 pairs each over v052, a timeout of v052):

| Bot | Rounds at most | Elo over v052 [95%] |
|---|---|---|
| o2 | 2 | +73.3 [+64.7, +82.1] |
| so | 6, and each turn starts from the last turn's nearest short game | +64.1 [+55.3, +72.9] |
| o3 | 6 | +61.6 [+53.0, +70.2] |
| s0 | 1 | +59.8 [+51.2, +68.4] |

Two rounds were played again, on new maps (run 51887757120, 5,000 pairs each over v052; timeouts: 1 of b0, 1 of b2, 2 of v052), all with the shared cut search:

| Bot | What it is | Elo over v052 [95%] |
|---|---|---|
| b2 | b1, and each turn starts from the last turn's nearest short game | +73.6 [+66.8, +80.4] |
| b0 | s20 | +72.3 [+65.6, +79.1] |
| b1 | two rounds | +70.1 [+63.3, +76.9] |

The gain of o2 was luck. Both are left out here, then taken back after "The settings again" below.

## The settings again

Every side of every game draws 22 settings at random (run 51891421697, 74,773 games, from b2; the bot's own value half of the time), all fitted together. Elo over the bot's own value, each ± 3.5 to 4.4:

| Setting | Bot's | Others |
|---|---|---|
| 40% more time | | +34.2 |
| Rounds of the short games | 2 | 1: -4.3, 3: -6.4 |
| Start from the last turn's short games | yes | no: -6.4 |
| Networks in finer steps | no | yes: +0.4 |
| Hand-made formula until turn 8 | 80% | 60%: -0.8, 110%: +1.1 |
| Turn it changes at | 8 | 5: -5.6, 11: -9.0 |
| Formula after | 25% | 12%: -10.0, 40%: -2.4 |
| Margin of the second network | 20 | 12: -1.6, 30: -0.9 |
| Margin of the replies left out | 20 | 10: -4.5, 40: -2.0 |
| Replies remembered | 20 | 14: -0.2, 30: +0.9 |
| Climbs for each reply search | 2 | 1: -7.0, 3: -4.2 |
| Cuts in it | 3 | 2: +2.3, 5: -1.2 |
| Cuts offered at our first step | 8 | 5: -3.6, 14: +4.8 |
| Replies left unsearched below the best by | 30 | 15: +2.3, 50: +2.3 |
| One climb mends in every | 2 | 3: -5.7 |
| Near tie, points | 7 | 3: -6.5, 12: +3.6 |
| Credit for units removed | 25% | 12%: -1.3, 40%: -2.1 |
| Actions tried later from turn | 7 | 4: -0.9, 13: -6.2 |
| Plans compared by short games | 3 | 2: -14.6, 4: +2.0 |
| Their share of the time | 32% | 24%: -2.6, 42%: -1.9 |
| Weight of the plan's own score | 50% | 30%: +2.1, 75%: +4.6 |
| Weight of the opponent's search | 30% | 50%: +4.1 |

The bot is at its best, or within the noise of it, everywhere. Of 38 values compared, one or two gains of 4 to 5 are expected by luck alone, so they are to be shown again: the two weights and the wider near tie are, together, in y2 below; 14 cuts is in a later study (run 51901996919). The start from the last turn gains here and gained 5 over u1, so it is taken back, with its second round. The finer networks are dropped.

## The replies: worse ones, not fewer

The search of the opponent's replies to each new plan takes 40% of the time: its best cuts, then two climbs of its turn, each from nothing. Ways to make it cheaper, and one to make it look further:

- *The worst known reply first.* The first climb goes on from the reply of the memory that hurts this plan most.
- *Stop at a refutation.* No second climb once a reply leaves the plan no better than the best plan so far. With the first change, 16% less time at equal climbs.
- *A bar that follows the memory.* The best plan's score, with which new plans are compared, is read again when a new reply may have lowered it.
- *Attack the best plan in the time left.* The climbs of a turn often end before their time, for want of a first action not tried yet or at 56 climbs:

| Turns | Climbs' time, ms | Of | Turns that end early |
|---|---|---|---|
| 2 to 6 | 1.0 | 26.6 | 100% |
| 7 and 8 | 7.5 | 26.6 | 100% |
| 9 to 14 | 21.0 | 26.5 | 56% |
| 15 to 25 | 24.4 | 26.5 | 39% |

(CodinGame's milliseconds, six recorded games.) There, the worst reply to the best plan is searched further: without each of its commands in turn, climbing on from there, as mending does for our plans; or from the next worst replies. When the plan falls by more than 3 points, the climbs start over against the reply found.

**Drawn at random** (run 51895792210, 73,404 games, from b2; each ± 3.6 to 4.4):

| Setting | Elo |
|---|---|
| **The best plan attacked from its worst reply less one command** | **+13.2** |
| The same from the next worst replies | +3.1 |
| Both in the short games' searches too | -1.4 |
| At most 120 climbs, not 56 | +0.3 |
| The worst known reply first | +5.1; +10.3 ± 6.0 without the stop |
| The same as one more climb | -0.4 |
| Stop at a refutation | -4.3; -13.9 ± 10.1 more with the worst known reply first |
| Stop at one that leaves 15 points less | +0.6 |
| Stop before the climbs when a cut refutes | +1.9 |
| The bar that follows the memory | -2.3 |
| Replies cut short searched in full for the plan played | +1.9 |
| 14 replies remembered, not 20 | -0.5 |
| Climbs a search, 1 or 3, not 2 | -1.6, -3.3 |
| Cuts of at most 5 trainings after the first step | -4.0 |
| One round of short games, not 2 | -0.9 |
| 40% more time | +37.3 |

A refuted plan still teaches replies, which is worth more than the time it takes. The attack lowers the best plan only 0.2 times a turn at most, and is the largest gain of the search since the short games: when the plan about to be played has an answer not seen, finding it counts. So the worst known reply comes first, nothing stops the search of the replies, and the best plan is attacked, with up to 120 climbs (y1).

An earlier study (run 51892864549, 27,644 games, each ± 6 to 7) found nothing sure: a stop at a refutation +3.1, at 15 points less +6.3, after the cuts +5.1; our climbs mend two times in three +0.6, three in four +1.9; cuts of at most 5 trainings -1.6, of 4 -0.2; the opponent's last pass without the actions below -20 +3.0, below -80 +1.0; the wide network asked in the opponent's searches only when the small one is at the bounds -7.2, never -2.2.

**Played** (run 51900582421, 5,000 pairs each over v052; timeouts: 2 of y1, 1 of v052 against y2):

| Bot | What it is | Elo over v052 [95%] |
|---|---|---|
| **y2** | y1, the plan's own score at 75%, the opponent's search at 50%, near ties within 12 points | **+93.6 [+86.8, +100.5]** |
| y1 | b2, the worst known reply first, the best plan attacked, 120 climbs | +80.3 [+73.5, +87.1] |

y1 is 7 ± 10 over b2, played in another run, where the study gave its changes 18: its gain is not shown by these games alone. y2 is 13 ± 10 over y1, about what its three settings gained in "The settings again" (4.6, 4.1 and 3.6). y2 is the bot.

**Judged** over 8,000 pairs on maps of its own (ADR 0073, run 51902249647): y2 has **+90.5 [+85.0, +95.9]** over v052, with one timeout in 16,000 games. The goal was +80. The SPRT (run 51906177795) accepts it as `ice-and-fire-v053`, with no fault in 480 games.

**Against older releases** (ADR 0073, decision 2; run 51906244163, 4,000 pairs each on the same maps): over `ice-and-fire-v051`, v053 has +194.0 [+185.3, +202.9] and v052 +88.2 [+80.4, +96.0]. Over `ice-and-fire-v050` (run 51911920713, the same number): v053 +269.5 [+259.6, +279.8], v052 +177.2 [+168.8, +185.8]. The gain shows there whole.

## The losses of v052 on CodinGame

`codingame-surprise` on the 160 ranking games, judged by v052's own search: 143 of 1,786 normal plies (8.0%) end 50 points or more below the worst reply modeled, 39 (2.2%) lose ten cells or more as foreseen, 2 threats on our HQ were not foreseen. The scale of the score changed with the networks, so the row does not compare with those of older releases.

Of the 34 losses, about nine are collapses in one reply, at turns 7 to 14, that joins moves and trainings; the others slide from about turn 12. A wider model of replies has never paid (E064, E102, E125), so nothing is tried on it. Against zasmu the score of turns 10 and 11 promises 59% of wins and 44% came, over 29 games: to be read again with more.

## v053 on CodinGame

1st of 107 in Legend, score 39.65, 3.1 points above the second. It lost 32 of its 160 ranking games: 11 of 25 to zasmu, 8 of 20 to testing_llm, 5 of 27 to ArturBieniek, 5 of 29 to Yizhi1026, 2 of 18 to Miek93 and 1 of 2 to N3l. As the first player it won 56 of 71, as the second 72 of 89.

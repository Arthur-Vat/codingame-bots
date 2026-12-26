---
id: E225
date: 2026-12-26
pull_request: "#548"
parent: ice-and-fire-v053
hypothesis: "A search that is less greedy, with networks trained on the bot's own games, beats `ice-and-fire-v053`."
short: "Beam searches that keep two plans a step, and networks trained on the bot's own games, beat `ice-and-fire-v053`"
change: "One beam search early in the turn, and beams in place of the climbs that mend the best plan; a large network trained on with teachers, which counts twice, and a first network trained for its place; a margin of the first guess that follows what changed; settings of the search tuned again; the opponent's whole search against our best plan, once out of ideas."
release: ice-and-fire-v054
sprt: accepted
elo: +82.6 [+52.7, +113.8]
pairs: 240
full_time: +82.6 [+52.7, +113.8]
screening: "p1 +94.7 [+89.3, +100.3] over 8,000 pairs (judgement)"
decision: promoted
cg_rank: "Legend, 1st of 108 (1st of 960 overall), score 40.82, ranking ended 2026-12-26: submitted through the API on the owner's approval (submission 42119650, SHA-256 306ba6dc1135082605ad968f3bdefcf77b22d855ced3f85766e183092012d170); 131 of its 160 ranking games won"
---

## In short

- **The bot: p1,** which is *mc* and one search more. *Beams:* after two climbs, one beam search keeps the two best partial plans of each step instead of the best one; the best plan is also mended by such beams, one command taken out at a time. *Two better networks,* both trained on the bot's own games: tau2 (256 units that see both sides, 96 of its 128 pairs), which counts twice, and a first network of 128 units (56 of its 64 pairs) that does without the cuts. *The margin of the first guess* follows how many cells changed hands since the large network last answered. *Smaller ones:* the best plan attacked during the climbs, 14 cuts offered instead of 8, 2 in the replies instead of 3, plans 15 points below the best left without a reply search, 70% for the opponent's search in the short games. *Once out of ideas,* it searches the opponent's turn against its best plan for 5% of the turn, as if that turn were its own.
- **How the networks were trained:** tau2 is line 2 of `games/ice-and-fire/trainer/batches/e225-taught.txt` (run 51931148255), which goes on from line 1 of `e225-games.txt` (g1, run 51914308847); the first network is line 2 of `e225-tiny.txt` (run 51950639293). Lines are counted from 0. The batches of the trainings that gained nothing (`e225-first.txt`, `e225-cut.txt`, `e225-cut2.txt`, `e225-pairs.txt`) are only on the branch `claude/ice-and-fire-e225-fits`, archived with the experiment's other branches.
- **What gained,** each over v053: the search's settings (+15), networks of newer games (to about +28), going on from a trained network with teachers (to about +40), the large one counting twice (to about +49), a first network made to go first (+58), one beam a turn (+76), mends by beams (mc: +88, then +84), the opponent's whole search (p1: +95).
- **What did not gain in games:** learning which plan wins (two networks trained so lose 20), a third run of games, networks taught by the search's scores, larger, smaller or two-sided first networks, the large network cut further, guesses in the opponent's climbs, a score that doubts where the networks disagree, beams in the replies (-30), in the short games (-16) or in place of all climbs (-50).
- **On method:** the greedy step was the limit, not the actions offered, as E224 had thought; a loss measured on recorded plans does not rank networks that are close.
- **The judgement:** +94.7 [+89.3, +100.3] over v053 in 8,000 pairs (run 52015847035, commit ba1d4300f), for a goal of +80. mc had +84.1 [+78.7, +89.5] (run 51987141638), whose interval held the goal: it was not released. Its SPRT accepted it at +82.6 [+52.7, +113.8] after 240 pairs (run 52019014901), without a fault on either side.
- **Known limits:** `ice-and-fire-trainer pack` has no `--no-cuts`, so the pairs of the first network left out were chosen with the real cuts, which it never reads in the bot. A guess kept from other bounds is trusted by its turn and value alone (`settles`), not by what changed since. The opponent's whole search may leave a plan with one searched reply (last section). All three are in the bot that was judged.

*Read below in order of time:* each section says what was known then.

## Where it starts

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

## The first stack

**Played** (run 51913010036, 5,000 pairs each over v053; timeouts: 2 of each, 1 of v053 against z2):

| Bot | Elo over v053 [95%] |
|---|---|
| **z2** | **+15.4 [+9.0, +21.7]** |
| z2n, z2 without the attack during the climbs | +7.6 [+1.4, +13.9] |

The attack's 8 ± 9 fits the 8.7 ± 3.2 of the two studies. z2 is the base of what follows.

## The hand-made evaluation only when it counts

It takes 9% of a turn's instructions, and is asked with every score. But the search only needs to know on which side of its bounds a score is, and the evaluation changes little between two plans met by the same reply: by 5 points on average after turn 8, 12 before. So the last one of the same reply now stands for it when the first network's guess is then 35 points or more out of the bounds (20 for that network, 15 more); the threats on the HQs are always asked. About 4 scores in 10 do without it, one in 300 of which is on the wrong side. With 5 points more instead of 15, a score that leaves replies out was the exact worst in 89% of a test's cases, against 94% before and 93% with 15.

At equal tries, z2 takes 3.7% less time (**z3**), some 3 or 4 Elo if time is worth what the studies say. Not played alone.

## Which replies are kept, and three other ideas

The memory keeps the 20 replies that did most damage to the plan each was found for, whichever that plan. Four ideas nobody had tried, drawn with the other settings (branch `claude/ice-and-fire-e225-study2`, run 51914394676, 86,727 games, from z2), each ± 3.3 to 4.1:

| Setting | z2's | Others |
|---|---|---|
| 40% more time | | **+44.3** |
| Places of the memory kept for the replies worst for the best plan | none | 8: +2.3, all 20: -12.0 |
| Tries ordered by the last gain and by what each reply said of it | no | yes: +0.4 |
| The best plan given one more action that leaves its worst reply as it is and helps against the others | no | yes: -2.5 |
| Plans of the short games at least so many cells apart | any | 5: +2.7, 12: -26.2 (often fewer than three plans are left) |
| Points that make a win chance in the short games | 80 | 50: +2.9, 120: -0.7 |
| Share of the time in the short games | 32% | 25%: -3.6, 40%: -2.8 |
| Weight of the opponent's search | 70% | 90%: -8.3 |
| Weight of the plan's own score | 75% | 100%: +1.2 |
| Replies remembered | 20 | 14: 0.0, 26: -0.4 |
| Cuts in the reply search | 2 | 1: -0.8 |
| Replies left unsearched below the best by | 15 | 8: +0.5 |
| Near tie, points | 12 | 20: -4.1 |
| A plan mended every so many climbs | 2 | 3: -3.7 |
| Points above the worst that leave a reply out | 20 | 40: +0.8 |
| Best plan attacked every so many climbs | 8 | never: -0.6, 5: -0.6 |
| Steps of an attack | 3 | 1: +1.5, 8: 0.0 |

**None gains: the search is at its best** for these networks, as every setting tried in the three studies says. Over the three, the attack during the climbs is worth about 5 ± 3. What is left is time, and networks that know more.

## The network's own code

The networks take 38% of the time. Several ways to do the same sums were timed on 2026-12-26 at equal tries, one form of each checked to give the same answers. None was faster, so the code stays as it is (the third to the fifth were timed while another job used the machine, so their figures are rougher):

| Way | Time |
|---|---|
| Two or three last positions kept, the nearest copied and changed | +3.7%, +5.9% |
| Two last positions kept, one of them changed in place | +5.6 to +9.7% |
| The changes added to 16 or 48 units at a time | +16.8%, +3.0% |
| Bitboards that did not change skipped first (two forms) | +0.7 to +1.0% |
| Cells that joined and left read bitboard by bitboard | +9.6% |
| The largest cut found from the cut's side | +0.6% |

One row of weights a cell for all bitboards at once would read 34.4 rows a score; the bot reads about as many (30 to 34 in four games) since its bitboards were rewritten to change less (E224).

The large network is asked for about 38% of the scores. With a small one that guessed the mean perfectly it would be 19%, which would save half of its time: perhaps a tenth of the whole, by an estimate, not a measure. A small network trained only to guess the large one was not tried.

## Networks of the newer games

Judged on 252,589 positions of z3's own games that no network has seen (loss of the result, a fit for each turn; differences ± twice their standard error):

| Networks | Against sm128 and bf0 (0.4549) |
|---|---|
| bf0 | +0.0007 ± 0.0004 |
| sm128 | +0.0046 ± 0.0004 |
| The same training on the newer games alone (28 million positions, run 51914308847, line 3) | +0.0037 ± 0.0006 |
| **That one and bf0** | **-0.0005 ± 0.0003** |

Line 0 of that batch gave sm128 again, byte for byte: sm128 had learned from both runs of games.

As they sit in a bot, cut and rounded, against the bot's pair (0.4555):

| Pair | Loss |
|---|---|
| The bot's networks rounded to 0.00125 instead of 0.003 and 0.002 (zr) | -0.0004 ± 0.0002 |
| The same, and the new small network with 48 pairs (9.8 points off the whole one) | -0.0003 ± 0.0004 |
| **The same with 56 pairs** (2.6 points off: its other 8 never change; **zg**, 1.6% more time) | **-0.0010 ± 0.0003** |

Over v053, 5,000 pairs each (run 51923496023), no fault in the variants:

| Variant | Elo over v053 [95%] |
|---|---|
| zg | +16.6 [+10.1, +23.0] |
| zr | +5.0 [-1.4, +11.4] |
| z3 | +2.4 [-3.9, +8.8] |

The new small network gains (zg over zr or z3). z3 itself is a surprise: z2 had +15.4 [+9.0, +21.7], and z3 only skips the hand-made evaluation when the last one of the same reply seems enough.

## The skipped evaluation, taken back

That shortcut had been checked on its own errors, not on all that follows from them: a score that is not exact is also kept and read again. Measured on 6 games at 1,500 tries a turn, against the exact score of one such answer in five:

| Bot | Not exact and on the wrong side of its bounds, in a thousand | Typical error of these scores, in points |
|---|---|---|
| z2, before the shortcut | 3.3 | 12 |
| z3 | 7.0 | 21 |
| zg | 5.8 | 20 |
| zg without the shortcut (**zh**) | 3.5 | 12 |

So it saves 3% of the time and doubles the wrong answers. In games that shows no loss (run 51925821971, 5,000 pairs each over v053, no fault):

| Variant | Elo over v053 [95%] |
|---|---|
| zi: zh, and the cuts found for the large network only (below) | +18.4 [+11.9, +24.8] |
| zg again (+15.4 ± 4.6 with the first time) | +14.2 [+7.7, +20.7] |
| zh | +12.7 [+6.2, +19.2] |

So the shortcut does not explain z3's +2.4, which chance may have lowered: zr, the same bot with its networks rounded finer, had +5.0. The branch goes on from zi, without the shortcut.

The bot keeps 12 of the 16 pairs of each second layer, and a check of its debug build failed on zg's: a 13th weighs 0.0078 where 0.005 is allowed. On the unseen positions it changes nothing (0.0000), and the packer now takes such pairs away itself, their mean in the bias, so that the network measured is the one that plays.

## The cuts found only for the large network

The most a side can lose to one cut is two of the eleven numbers that both networks read, and takes 7% of the time to find. The small one can do without: with 10 for both, about their mean, zg's pair loses 0.0004 ± 0.0001, all of it after turn 9, with no new training. So the first network reads that constant, and the cuts are found when the large one is asked, for about 4 scores in 10: **3.6% less time** than zg (**z5**, branch `claude/ice-and-fire-e225-z5`). The next small networks are trained that way (`--no-cuts true`, branch `claude/ice-and-fire-e225-fits`).

## When the first network is sure

The large network is asked when the first one's guess is within a margin of the bounds, 20 points at every turn since E222. On 191,706 scores of 12 games (300 tries a turn, zi), the guess is off by at most, 95 times in a hundred:

| Turns | 4-5 | 6-7 | 8-9 | 10-11 | 12-14 | 15-18 | 19-25 |
|---|---|---|---|---|---|---|---|
| Points | 8 | 10 | 14 | 17 | 23 | 31 | 38 |

and by more when the guess is far from 0 (14 points under 10, 36 over 200). With a margin of the turn plus a 32nd of the guess, at most 40, the large one is asked for 43.6% of these scores instead of 48.7%, for the same points lost to wrong answers (0.0265 a score). In whole searches (6 games, 1,500 tries): 1.3% less time, and 0.023 points lost a score instead of 0.033, though more answers are wrong by little (6.2 in a thousand against 4.9). In the branch; too small to be screened alone.

Also tried: the scores and the ratings kept in tables of another size than 2^14 slots, at equal tries: 2^12 +2.2% time, 2^13 -1.0%, 2^15 +1.2%, 2^16 +6.4%, 2^18 +8.9%. Kept as they are.

## The large network of the newer games

Line 2 of `e225-games.txt` (**g2**: 256 units that see both sides, on the 28 million positions of run 51782327350 alone), on the unseen positions, against bf0 (0.4556):

| Networks, whole | Loss |
|---|---|
| g2 | -0.0007 ± 0.0010 |
| bf0 and the small one of the same games, zi's pair | -0.0012 ± 0.0005 |
| g2 and the small one | -0.0014 ± 0.0008 |
| **bf0 and g2** | **-0.0031 ± 0.0005** |
| The three of run 51801075662 (512 units), bf0 and g2 | -0.0036 ± 0.0005 |

Alone it judges as bf0 does, but the two do not make the same mistakes. Two ways to use that:

- **Both in the bot,** the second asked only when the small one and the first do not settle the score (**two4**, 97,506 characters, within the limit): 21% more time at equal tries.
- **One taught by the mean of the best** (`e225-taught.txt`, run 51931148255): 256 units that see both sides, from nothing with the results' share at 3 or at 9, or going on from g1 (below) for 40,000 steps. E224 found that taught networks of one side stop short of their teachers; none that sees both sides was taught to the end.

Line 1 of the same batch (**g1**, the 48 million positions of runs 51714087674 and 51782327350) came last: -0.0016 ± 0.0009 against bf0, the best alone. The mean of bf0, g1 and g2 is at -0.0040 ± 0.0006, as that of six with the three of 512 units, so these three are the teachers. Of g1's 128 pairs about 92 count: with 96, 112 or 128 it judges the same, with 88 +0.0002.

**In games** (run 51929108829, 5,000 pairs each over v053; timeouts: one of g2a, one of v053 against each of the two others):

| Variant | Elo over v053 [95%] |
|---|---|
| **g2a: g2 in place of bf0** | **+26.9 [+20.3, +33.4]** |
| k1: zi, and the margin that follows the turn (below) | +13.2 [+6.6, +19.8] |
| two4: bf0 then g2 | +12.4 [+5.9, +19.0] |

g2 brings some 12 over bf0 (the five bots that hold bf0 and the new small network average +15.0 ± 2.9), more than its loss on z3's games foretold. With g1 in its place (**g1a**, run 51931354039, 5,000 pairs, one timeout of ours): **+27.6 [+21.0, +34.2]**, the same. Two large networks give it all back in time. The margin shows no gain and no loss.

## Games of its own bot

z3's bot played 544,604 training games (run 51918889224: 15.5 million positions, half of the games from CodinGame's positions). Four networks learn from them (`e225-own.txt`): 256 units that see both sides, on these games with those of run 51782327350, and on these alone; a small one taught as sm128 was; and a small one taught by bf0 alone, to guess it better and ask for it less.

The two small ones (run 51925197696), packed with 56 pairs, beside g1, against the small one of zg without the cuts: taught as sm128 was (**o2**) **-0.0009 ± 0.0003**, taught by bf0 alone +0.0008 ± 0.0004, dropped. With twice the weight for the large network the pair of g1 and o2 gains 0.0003 ± 0.0001 more: left, since the guess of the small one would then be further off.

## Replies left out with the new networks

A try leaves out the replies that the plan before it kept more than 20 points above the worst, when nothing near them changes (`FAR`, E224). A test asks that the score then found be the exact worst in more than 90% of 555 cases, and within 10 points in more than 97%. With o2 asked first it fails: 496 with g1, 489 to 500 with g2 (the bot before: 515 to 528), 552 of 555 within 10 points. The margin for the large network does not matter (15, 20, 25 or the turn's: 496 to 499); the replies left out do: 502, 506 and 520 exact with 25, 30 and 40 points. So `FAR` is 30 with these networks: 38% of the replies left out instead of 41%, for 1 to 3% more time (a noisy measure). E225's third study had no difference between 20 and 40 (+0.8 ± 3).

The second generation of games (branch `claude/ice-and-fire-e225-playouts2`, seed 226, 40 parts of 20 minutes) is played by g1o: the newer the games and the more of them, the better the networks so far.

## A sharper measure: which plan wins

The loss of the results on whole games hardly told g1 and g2 from bf0, and games did (+12). The search asks something else: which of several plans for one turn is best. The training games hold it: each start is played out from several plans of one search. Of ten parts of run 51918889224, 128,602 starts have plans that win and plans that lose; each network says which of two such plans wins (`plans.rs` on the branch `claude/ice-and-fire-e225-fits`: the cross-entropy, one slope a network, each start of weight 1; differences ± twice their standard error by start). None of these learned from these games:

| Networks, whole | Loss, against bf0 (0.3616) |
|---|---|
| **g2** | **-0.0037 ± 0.0007** |
| **g1** | **-0.0033 ± 0.0006** |
| q53 (512 units, one side) | -0.0008 ± 0.0006 |
| sm128 | +0.0025 ± 0.0006 |
| The small one of zg | +0.0029 ± 0.0006 |
| bf0, g1 and g2 | -0.0049 ± 0.0004 |

So g1 and g2 are as good as each other and better than bf0, as in games. As packed in the bots, against g1a's pair (0.3609):

| Networks, packed | Loss |
|---|---|
| g1 three times and zg's small one without the cuts | -0.0018 ± 0.0002 |
| g1 alone | -0.0026 ± 0.0003 |
| zg's small one without the cuts | +0.0073 ± 0.0003 |
| sm128, the small one of v053, with the cuts | +0.0109 ± 0.0005 |

**A small network too weak spoils the mean.** o2 learned from these games, so it is judged on others (seed 990001, 4,953 starts), against the same pair:

| Networks, packed | Loss |
|---|---|
| **g1 and o2** | **-0.0032 ± 0.0012** |
| g1 twice and o2 | -0.0034 ± 0.0012 |
| o2 alone | +0.0002 ± 0.0025 |

The taught small network alone compares plans as well as the whole pair of g1a, and an equal mean is right with it. **g1f** and **g2f** (o2 beside g1 or g2, `FAR` at 30) play v053 (run 51932501206).

Of the 12 pairs of the second layer that the bot computes, g1 uses 8: with 8 the answers are the same for 0.3% less time.

The screening (run 51932501206, 5,000 pairs each, no fault):

| Variant | Elo over ice-and-fire-v053 [95%] |
|---|---|
| **g1f** | **+34.2 [+27.6, +40.9]** |
| g2f | +22.3 [+15.7, +28.8] |

g1f has the best estimate so far, but g1 and g2 are equal on every measure and played equally with zg's small network (+27.6 and +26.9). The mean of the two bots with o2 is +28, and it was +27 without: **o2 brings little in games**, far less than its loss promised, and the gap between g1f and g2f is as much chance as strength.

## The weight of the hand-made evaluation, again

The networks are better than when its share was set (80% of a point's weight up to turn 8, 25% after), so a smaller share could now be right. Two variants of g1f (run 51938987617, 5,000 pairs each over v053, one timeout of ours each):

| Variant | Share up to turn 8, after | Elo over ice-and-fire-v053 [95%] |
|---|---|---|
| hl | 55, 12 | +30.9 [+24.3, +37.6] |
| g1f | 80, 25 | +34.2 [+27.6, +40.9] |
| hh | 105, 40 | +26.2 [+19.6, +32.8] |

The present share is as good as any: left.

## Going on from a trained network

Two of the networks of the batches above, beside o2, over v053 (run 51942181348, 5,000 pairs each; timeouts: one of t2f, two of n1f):

| Variant | Large network | Elo over ice-and-fire-v053 [95%] |
|---|---|---|
| **t2f** | g1, trained on for 40,000 steps, taught by bf0, g1 and g2 (run 51931148255, line 2) | **+39.6 [+33.1, +46.2]** |
| n1f | 256 units on the games of z3's bot alone (run 51925197696, line 1) | +29.7 [+23.1, +36.3] |

On the session's machine, 3,000 steps from g1 at a rate of 0.001 on ten parts of the same games, without teachers and in eight minutes of one core, judge as well as t2f's 40,000. Networks that go on from the same one can also be averaged weight by weight: the mean judges as the mean of their outputs does, at no cost in time (-0.0042 ± 0.0003 for the two, against -0.0028 and -0.0039 alone).

## A network that learns which plan wins

The measure of "which plan wins" can also be a goal. With `--duels 0.3 --duel 3` (branch `claude/ice-and-fire-e225-fits`), 30% of a step's positions come by two, the first positions of a game won and of a game lost from the same start, and the loss of telling them apart is added to the others.

**The judge had to be mended first.** The first tries were judged on seed 990001's 4,953 starts, where the pairs seemed to harm (+0.0020 ± 0.0019 over the control): too few starts. The ten parts of run 51932261716 have 140,911, but half of the games begin from CodinGame's positions, the same file for every run: two starts in three are on a map that the training has seen, where every network that learned from them looks better than it is (n1f's: -0.0042 against -0.0027 elsewhere). `SKIP=DATA` now leaves those maps out of `plans`.

Four trainings of 3,000 steps from g1 or o2, on ten parts of run 51918889224, on maps they never saw, against the control (differences ± twice their standard error, both runs' games in the two columns):

| Training | Games of run 51932261716 (45,221 starts) | The other parts of run 51918889224 (32,276 starts) |
|---|---|---|
| Pairs, 30% of the positions, weight 3 | -0.0017 | **-0.0015 ± 0.0008** |
| Pairs, 50% of the positions, weight 10 | +0.0010 | +0.0004 ± 0.0015 |

(The first column is the difference of two measures against g1, each ± 0.0009.) **The small network gains most:** 4,000 steps from o2 with pairs take it from +0.0088 ± 0.0007 to +0.0040 ± 0.0008 of the mean of the two. That mean gains 0.0020 ± 0.0003 from it, and 0.0027 ± 0.0004 with twice the weight for the large network.

**The dose.** Five of them from g1, on both sets of games together (77,497 starts on maps never seen), against the control: 15% of the positions at weight 6, -0.0019 ± 0.0004; 30% at 3, -0.0017 ± 0.0005; 30% at 1.5, -0.0014 ± 0.0004; 50% at 2, -0.0007 ± 0.0007; 50% at 10, +0.0007 ± 0.0010. A moderate dose helps, whichever it is; half of the positions is too many. All lose from turn 15 on.

**What the search says of the two plans** can take the place of who won (`--scored SHARE`), for the small network: +0.0005 ± 0.0001 for a half, +0.0014 ± 0.0003 for the whole, against results alone. It helps from turn 10 on (-0.0013 ± 0.0005 at turns 10 to 14) and harms before, where most is decided. Dropped.

Two bots play v053: **dbg**, both networks trained on pairs, and **dbh**, the same with the large one counting twice and margins a third wider. Five trainings on the 64 parts of both runs (`e225-pairs.txt`, run 51944530237) follow. At equal tries, dbg takes 0.8% more time than t2f and dbh 2.3%. They play in run 51945373028, 5,000 pairs each. A third, with the large one alone trained on pairs (run 51944631223), was stopped before its end to give them its machines.

**They play worse together, and no better alone.** Over v053 (runs 51945373028 and 51947353200; timeouts: two of dbf, none of dbh, one of each other):

| Bot | Large network | Small network | Pairs | Elo over ice-and-fire-v053 [95%] |
|---|---|---|---|---|
| dbg | trained on pairs | trained on pairs | 5,000 | +6.9 [+0.3, +13.6] |
| dbh | the same, counting twice | the same | 5,000 | +13.7 [+7.1, +20.3] |
| dbf | trained on pairs | o2 | 3,000 | +28.4 [+19.8, +37.0] |
| daf | the control, without pairs | o2 | 3,000 | +30.8 [+22.1, +39.5] |
| t2g | tau2 | trained on pairs | 3,000 | +31.9 [+23.4, +40.5] |
| *t2f, for comparison* | *tau2* | *o2* | *5,000* | *+39.6 [+33.1, +46.2]* |

One network trained on pairs plays as its control does; two of them cost some 20 Elo, though the measure put them first (-0.0057 against -0.0035 for one). The measure looks at the plans that a search kept; the search asks about all the others too. Perhaps two networks that learned the same pairs overrate the same plans: not tested. **Dropped, and the measure no longer decides between networks trained on what it measures.**

## The guess of the first network, and how far to trust it

The owner's question (2026-12-26): how does the bot know that the small network is sure? It does not: the margin follows the turn and the guess alone. Every score of 24 games at 300 tries a turn was logged for t2f with the large network's own answer (812,308 scores). The guess is the small network's output and the gap between it and the mean when both were last asked about the same reply of the memory, whatever the plan was then. 95 errors in a hundred are within:

| Cells with a bitboard changed since | 1-2 | 3-5 | 6-10 | 11-20 | 21-40 | more |
|---|---|---|---|---|---|---|
| The guess, points | 6 | 11 | 20 | 27 | 34 | 47 |
| The small network without the gap | 42 | 38 | 39 | 36 | 36 | 38 |
| The last full score, without any network | 28 | 51 | 96 | 142 | 206 | 349 |

So what changed since tells more than the turn. A margin fitted on it, with a gap that fades, asks the large network for 39.4% of the scores instead of 46.7%, for the same points lost to wrong answers (0.0124 a score; fitted on half of the games, judged on the other half). The last layer of the small network adds next to nothing (41.8% asked against 41.9% for a loss of 0.02, on dbg's scores, before the fading). Counting changes on all 51 bitboards takes back what it saves; on the two of active land, 40.4% are asked, with a margin of 2.2 x (2 + 0.2 x turn x root of the cells changed). **l22** is t2f with it: 1 to 2% less time at equal tries. **tnl** is the same with a first network of 64 units (run 51860111684, line 1), 2 to 6% less. The timings are rough: the machine was busy.

Both play v053, 5,000 pairs each. Three small networks without the cuts, of 32, 64 and 128 units, are to be trained for this place (`e225-tiny.txt`).

**Played** (run 51949299960, 5,000 pairs each over v053, a timeout of each of l22 and v053): **l22 +41.2 [+34.6, +47.8]**, tnl +16.8 [+10.3, +23.4]. l22 is level with t2f (+39.6), as its time foretold, and is the new base. The 64 units cost 24 ± 9: they guess nearly as well, but their output is half of the mean that the search plays for. Whether a tiny network that only guesses, and counts for less in the mean, does better is still to be seen.

## How much each network counts

Run 51951212836, 5,000 pairs each over v053 (two timeouts of v053 against each, none of ours):

| Bot | What changes in l22 | Elo over ice-and-fire-v053 [95%] |
|---|---|---|
| **l2w** | the large network counts twice in the mean, margins of the first guess 2.6 instead of 2.2 | **+49.4 [+42.8, +56.0]** |
| l1t | tau1 for the large network: 256 units taught from nothing, the results' share at 9 (run 51931148255, line 1) | +31.3 [+24.7, +37.9] |

dbh gained as much over dbg (+6.8) from the same change: together, some 7.5 ± 6.6. l2w is the new base. tau1 had the better measure of the two (-0.0024 ± 0.0004 against tau2's -0.0012 ± 0.0002, over g1's pair) and plays some 10 Elo worse: `plans.rs` does not rank networks this close.

**Four more** play v053, 4,000 pairs each (run 51954432094): **w4**, the large network counting four times; **wx**, the large one alone in the score, the small one only guessing it; **c2**, g1 trained on for 30,000 steps on the 64 parts of runs 51932261716 and 51918889224, without teachers (run 51944530237, line 0); **sc2**, the mean of the weights of c2's network and tau2. At equal tries w4 takes 3.3% more time than l2w, wx 4 to 5%, the others the same.

| Bot | Elo over v053, 4,000 pairs [95%] |
|---|---|
| c2 | +50.4 [+43.1, +57.7] |
| w4 | +48.4 [+41.0, +55.9] |
| sc2 | +45.3 [+37.9, +52.8] |
| wx | +34.3 [+26.9, +41.8] |

c2 and w4 are level with l2w (+49.4 [+42.8, +56.0]). The large network alone is about 15 Elo below: the small one adds something to the score, not only the guess. The next bots start from l2w or from c2.

## First networks made for the role

`e225-tiny.txt` (run 51950639293): 128, 64 and 32 units without the cuts, taught by own1, g1 and g2 beside the results, on the same 64 parts. Beside tau2 counting twice, all their pairs kept but for the 128 units' (56 of 64):

| Bot | First network | Pair's loss on seed 990001, over o2 alone | Time at equal tries, over l2w | Characters |
|---|---|---|---|---|
| l2w | o2, 128 units | -0.0050 ± 0.0022 | | 79,038 |
| s28 | 128 units | -0.0058 ± 0.0027 | +1.9% | 79,297 |
| s64 | 64 units | -0.0051 ± 0.0026 | -3.3% | 74,645 |
| s32 | 32 units | -0.0044 ± 0.0025 | -8.2% | 72,083 |

They play v053, 5,000 pairs each (run 51956321003):

| Bot | Elo over v053 [95%] |
|---|---|
| **s28** | **+58.2 [+51.6, +64.8]** |
| s64 | +47.7 [+41.0, +54.4] |
| s32 | +38.7 [+32.1, +45.3] |

The first network counts for a third of the score, and its quality tells more than its speed: s32 has 8% more tries and is 20 Elo below s28. s28 is the branch's bot from here. The loss on seed 990001 ranked the three rightly this time, by differences smaller than its intervals.

`e225-first.txt` trains three more, taught by c2's large network, tau2 and g2: 128 units again, 256 units, and 128 that see both sides.

Beside tau2 counting twice, as s28 but for the first network (loss on z3-a over s28's, time at equal tries):

| Bot | First network | Pairs kept | Line | Loss | Time | Characters |
|---|---|---|---|---|---|---|
| f28 | 128 units | 56 of 64 | 0 | -0.0001 ± 0.0007 | +0.7% | 79,126 |
| f56 | 256 units | 96 of 128 | 1 | -0.0012 ± 0.0008 | +7.6% | 85,665 |
| fb | 128 units that see both sides | 56 of 64 | 2 | -0.0005 ± 0.0009 | +11.4% | 79,396 |

5,000 pairs each over v053 (run 51975058292):

| Bot | Elo over v053 [95%] |
|---|---|
| *s28* | *+58.2 [+51.6, +64.8]* |
| f28 | +52.4 [+45.8, +59.0] |
| f56 | +49.6 [+43.1, +56.2] |
| fb | +41.8 [+35.1, +48.4] |

**None beats s28's.** The same size again gives the same strength within the noise; twice the units, or both sides, do not pay for their time. The first network stays as it is until new games teach it more.

## The margin with the new weights

The table of the margin's section counts the cells where any of the 51 bitboards changed; the bot counts those that changed hands, of which a few change many bitboards. By these, 95 errors in a hundred are within (24 games at 150 tries a turn, 480,000 scores a bot):

| Bot | 0 to 2 cells | 3-5 | 6-10 | 11-20 | more |
|---|---|---|---|---|---|
| l2w, the large network counting twice | 25 | 43 | 54 | 62 | 76 |
| s64, a first network of 64 units | 27 | 48 | 59 | 60 | 77 |
| s32, of 32 units | 30 | 55 | 71 | 71 | 96 |

The margin was fitted with the large network counting once. Counting twice, and with a smaller first network, the guesses miss by more for the same margin:

| `UNSURE` | l2w: asked, points lost a score | s64 | s32 |
|---|---|---|---|
| 1.8 | 32.8%, 0.053 | 33.0%, 0.064 | 32.7%, 0.091 |
| 2.6, today's | 36.8%, 0.034 | 37.0%, 0.043 | 36.6%, 0.063 |
| 3.5 | 41.2%, 0.021 | 41.5%, 0.028 | 41.0%, 0.043 |
| 5 | 48.0%, 0.011 | 48.7%, 0.016 | 48.0%, 0.023 |

Whether fewer wrong answers are worth more questions is for games to say (s8u below).

## Cheaper scores in the opponent's searches

Counted over 24 games at 600 climbs a turn, of the large network's 590,000 answers a third (192,000) go to the opponent's climbs, which only look for replies: our plans are then scored against these replies in full. There, a guess whose margin is at most `LOOSE` points now stands for the score:

| `LOOSE` | Large network's answers in the opponent's climbs | Time at equal tries, on c2 | On s32 |
|---|---|---|---|
| 0 | 192,176 | | -8.6% |
| 20 | 41,427 | -2.2% | -10.1% |
| no limit | 0 | -5.5% | -12.3% |

The bots first made for it, on c2 and s32, gave way to these when s28 came out ahead. They play v053, 4,000 pairs each: **s8c** (s28 with c2's large network), **s8a** (s28, no limit), **s8b** (both) and **s8u** (s8a with `UNSURE` at 4).

| Bot | Large network | Guesses in the opponent's climbs | Elo over v053, 4,000 pairs [95%] (run 51958390992) |
|---|---|---|---|
| *s28* | *tau2* | *no* | *+58.2 [+51.6, +64.8], 5,000 pairs* |
| s8a | tau2 | yes | +52.6 [+45.2, +60.2] |
| s8u | tau2 | yes, `UNSURE` 4 | +52.1 [+44.6, +59.5] |
| s8c | c2's | no | +48.3 [+41.0, +55.8] |
| s8b | c2's | yes | +43.5 [+36.1, +50.9] |

- **The guesses do not pay for the replies they miss:** -5.6 with tau2 and -4.8 with c2's large network, -5 ± 7 in all, though the bot has 5.5% more tries. Dropped.
- **tau2 goes better with the new small network** than c2's large one: +10 and +9, 9.5 ± 7 in all. With o2 the two were level.
- **The wider margin changes nothing** that shows. 2.6 stays.

s28 stays the branch's bot. All of these bots share its small network, and their mean, near +51, says that s28's own +58 may be partly luck.

## The large network cut, then trained on

The bot keeps 96 of the large network's 128 pairs, the others' weights shared out by least squares. `--keep` of the trainer cuts first and trains on, so that the pairs left make up for the others. `e225-cut.txt` and `e225-cut2.txt` go on from c2's large network for 30,000 steps on the 80 newest parts: 64 pairs with and without teachers (itself, tau2 and g2), 48 and 96 with them.

## The large network cut, then trained on: the bots

Each beside s28's small network, the large one counting twice. The loss is that of the pair on seed 990001's starts, over s28's:

| Bot | Pairs kept | Teachers | Run | Pair's loss | Time at equal tries | Characters |
|---|---|---|---|---|---|---|
| k64 | 64 | none | 51957581840/0 | -0.0006 ± 0.0017 | -5.9% | 73,605 |
| k6t | 64 | c2's large one, tau2, g2 | 51957581840/1 | -0.0008 ± 0.0013 | -1.1% | 73,451 |
| k4t | 48 | the same | 51958079578/0 | +0.0003 ± 0.0016 | -3.9% | 70,606 |
| k96 | 96 | itself, tau2, g2 | 51958079578/1 | -0.0022 ± 0.0011 | +2.0% | 79,288 |

Another network leads the search elsewhere, so the times also differ by what is searched: k64 and k6t compute the same sums. The four play v053, 4,000 pairs each. As for the loss, c2's large network, which plays some 9 Elo below tau2 here, has -0.0016 ± 0.0014 by the same measure: games decide.

Played (run 51966932187):

| Bot | Pairs of the large network | Elo over v053, 4,000 pairs [95%] |
|---|---|---|
| *s28* | *96, cut after its training (tau2)* | *+58.2 [+51.6, +64.8], 5,000 pairs* |
| k96 | 96 | +51.4 [+43.9, +58.8] |
| k6t | 64 | +42.5 [+35.1, +49.9] |
| k64 | 64 | +39.2 [+31.8, +46.6] |
| k4t | 48 | +38.8 [+31.6, +46.1] |

**Fewer pairs cost some 10 Elo against k96 and 15 to 20 against s28,** though the loss on the recorded starts called them level. All four go on from c2's large network, and none beats tau2: what follows starts from tau2 again. So a larger network may be worth its time after all: **t128** keeps all of tau2's 128 pairs (81,155 characters). With it play **b1** and **b3**, s28 with the large network counting once (`UNSURE` 2.2) and three times (3.0), since the small one is better than when the weight was set. 4,000 pairs each.

Played (run 51970917954):

| Bot | Large network | Elo over v053, 4,000 pairs [95%] |
|---|---|---|
| *s28* | *96 of its 128 pairs, counting twice* | *+58.2 [+51.6, +64.8], 5,000 pairs* |
| t128 | all 128 pairs, counting twice | +60.4 [+53.0, +67.8] |
| b1 | 96, counting once | +51.5 [+44.1, +59.0] |
| b3 | 96, counting three times | +50.3 [+42.9, +57.7] |

**The whole large network is level with s28** (+2 ± 10) for 3.3% more time and 1,900 more characters: what the last 32 pairs know pays for their time, no more. Once or three times is 7 to 8 ± 10 below twice, which stays.

## A doubt where the networks disagree

The search plays the plan that its score overrates most; two networks that disagree on a plan say where that may be. So the side that searches has a share of the gap between the mean and the small network's output taken off its score, whichever way the gap goes: 0.25 of it (**d25**) or half (**d50**), on s28. At a half, the score is the large network's when it is the lower of the two, and two thirds of the small one's otherwise. It costs no time. Both fail the test `a_score_is_the_opposite_for_the_other_seat`, by design: each side now doubts its own prospects. 4,000 pairs each over v053 (run 51964409209):

| Bot | Share of the gap | Elo over v053 [95%] |
|---|---|---|
| *s28* | *0* | *+58.2 [+51.6, +64.8], 5,000 pairs* |
| d25 | 0.25 | +57.4 [+50.0, +64.9] |
| d50 | 0.5 | +44.1 [+36.8, +51.4] |

A quarter changes nothing, a half costs some 14 ± 10: where the networks disagree is not where the score is too high. Dropped, and the test stays as it is.

## A beam among the climbs

A climb keeps one partial plan and takes its best action. Our climbs try about 20 actions at the first step and 14 at the later ones, but thanks to the last gains only 4 a step are scored, against 11 replies: 15 tries a climb, for 2.7 actions kept (24 recorded inputs, short games included). A beam keeps the few best partial plans of each step instead, whatever action they come from, and may go through one that scores a little below the best plan so far. It was used for the opening only.

Run once every 16 climbs, from the 5th, on the same inputs, its plan against the best of the turn so far, on the replies known:

| States kept | Points it may lose | Better | Level or the same | Worse | Tries |
|---|---|---|---|---|---|
| 3 | 0 | 23.6% | 50.6% | 25.8% | 173 |
| 4 | 10 | 27.4% | 52.2% | 20.3% | 233 |
| 8 | 10 | 26.8% | 52.2% | 21.0% | 321 |

What the same tries bring to more climbs was not measured, and a plan better on the replies known may fall to a new one, so games judge: **bm** (4 states, 10 points) and **bn** (3 states, none), on s28, with one beam a turn in place of the 9th climb. 4,000 pairs each over v053 (run 51973711348):

| Bot | Beam | Elo over v053 [95%] |
|---|---|---|
| *s28* | *none* | *+58.2 [+51.6, +64.8], 5,000 pairs* |
| **bn** | 3 states, none lost | **+76.0 [+68.4, +83.6]** |
| **bm** | 4 states, up to 10 points lost | **+75.6 [+68.0, +83.2]** |

**One beam a turn gains some 17 ± 10,** alike in both. In 264 turns of 12 recorded inputs at the bot's own time, bn's beam takes 1.0 ms and 288 tries, finds a better plan than the climbs before it in 35% of the turns, and its plan is the one played in 16%; the mends that go on from it are not counted there. E224's list of what a climb cannot see had put the blame on the actions offered, the gold and the restarts, none of which gained: what was missing was a first action that is not the best alone.

bn, the simpler, is the new base. A third study draws the beam's settings with a few others at random (`claude/ice-and-fire-e225-study3`, 24 parts): how often, after how many climbs, how many states, how many points it may lose, whether its gains teach the climbs, a beam after each new reply that breaks the best plan, one in the short games, and beams in place of the climbs that mend and of the opponent's climb from nothing.

**What it says** (run 51977392384, 73,882 games, each ± 3.6 to 5.1):

| Setting | bn's | Others |
|---|---|---|
| 40% more time | | +47.8 |
| **Mending by a beam, states kept** | none, a climb | **2: +11.9**, 3: +11.5 |
| Climbs before the beam of the turn | 8 | **2: +4.4**, 18: -7.0 |
| States that it keeps | 3 | 2: +3.6, 5: -3.3, 8: -14.1 |
| Points that it may lose | 0 | 10: -3.1, 30: -6.1 |
| Beams a turn | one | none: -4.6, every 24 climbs: -1.8, every 8: -4.1 |
| Its gains teach the climbs | no | yes: +1.7 |
| A beam once a reply breaks the best plan | no | yes: -0.6 |
| One in the searches of the short games | no | yes: -15.6 |
| The opponent's climb from nothing made a beam of 2 | no | yes: -30.0 |
| A plan mended every so many climbs | 2 | 3: -17.0 |
| Best plan attacked during the climbs | yes | no: -4.4 |
| Replies left unsearched below the best by | 15 | 30: -1.4 |
| Share of the time in the short games | 32% | 25%: +0.4, 40%: -6.2 |

**A beam that mends is worth more than the beam of the turn,** and partly does its work: when the climbs mend, no beam costs 12 ± 7; when beams mend, it costs nothing (+3 ± 7). Both together, the turn's early, are the best pair: +15.0 ± 6.8 over the climbs that mend with a late beam. A narrow beam that never goes below the best plan is best everywhere; the replies and the short games need their many cheap climbs. A plan mended less often costs so much that more often is worth a try.

Four bots on bn, 4,000 pairs each over v053: **mb**, mends by beams of 2 states and the turn's beam of 3 after 2 climbs; **mc**, that beam of 2 states too; **md**, mb with a mend at every climb from the fourth on, as long as the best plan has commands left to take out; **me**, mb with all other climbs but the first made beams of 2 states too.

Played (run 51982947220):

| Bot | Elo over v053, 4,000 pairs [95%] |
|---|---|
| *bn* | *+76.0 [+68.4, +83.6]* |
| md | +88.4 [+80.8, +96.0] |
| **mc** | **+87.8 [+80.2, +95.5]** |
| mb | +86.8 [+79.1, +94.5] |
| me | +36.7 [+29.3, +44.1] |

**Mending by beams gains some 12 more,** as the study said, in all three. The climbs from the start of the turn must stay climbs: made beams (me), they cost 50. Why was not looked into; climbs are many, each from another first action, and beams are fewer and may end alike. mc, whose beams are all alike, is the simplest and the new base.

## A third generation of games

s28 plays 40 parts of 20 minutes against itself (seed 227, branch `claude/ice-and-fire-e225-playouts3`, 8 machines), as g1o did for the second.

It gave 26.8 million positions, from 959,908 games (run 51961231901). `e225-third.txt` learns from the three runs together, 65% of their positions to fit in the memory (branch `claude/ice-and-fire-e225-fits`, run 51974962733), taught by tau2, c2's large network and g2. On z3-a, over s28's pair, and in games with bn's beam over v053 (run 51985054085, 4,000 pairs each):

| Bot | What was trained | Loss | Elo over v053 [95%] |
|---|---|---|---|
| *bn* | *nothing new* | | *+76.0 [+68.4, +83.6]* |
| t3k | tau2 cut to 96 pairs, 40,000 steps on | -0.0020 ± 0.0011 | +77.2 [+69.7, +84.9] |
| t3w | tau2 whole, 40,000 steps on | -0.0020 ± 0.0011 | +76.8 [+69.3, +84.4] |
| t3s | the first network, 40,000 steps on | -0.0003 ± 0.0003 | +73.0 [+65.4, +80.6] |
| t3n | a first network from nothing | -0.0004 ± 0.0008 | +70.0 [+62.4, +77.6] |

**No network gains from the third run of games.** Networks of this size, trained this way, seem to have learned what these games teach. The bot keeps tau2 and s28's first network.

## The search runs out of ideas

After its judgement mc is not released: the owner has the experiment go on until a judgement is wholly over +80 (2026-12-26).

Where mc's time goes was measured on the turns of 24 recorded games, here, at the full time and at half of it. The search ends before its time when no first action is left to climb from, the best plan has no command left to take out, and no reply hurts it more:

| Turns | Ended so, full time | Ended so, half the time | Share of its time used by then (full, half) |
|---|---:|---:|---:|
| 2 to 8 | 99% | 91% | 4%, 5% |
| 9 to 14 | 67% | 27% | 49%, 50% |
| 15 to 22 | 71% | 37% | 43%, 43% |
| 23 and after | 97% | 82% | 15%, 15% |

GitHub's runners play at 0.8 of the full time or so, by the runner. What is left goes to the short games, which then take 40 to 80% of the turn instead of 32%, and which gained nothing from more than two rounds (E224).

**A study asks what to try then** (`claude/ice-and-fire-e225-study5`, seed 343): beams from the best other plans without one command, from the best plan without two, wider beams from the turn's start, and a harder attack on the best plan (6 of the opponent's climbs instead of 2). With a few of each, the search tries 20 to 50% more plans at the same time a turn.

## Why the beams gain

**How the mends are best made** (`claude/ice-and-fire-e225-study4`, run 51988512319, seed 342, 69,434 games, each ± 3.7 with two values and 4.5 with three):

| Setting | mc's | Others |
|---|---|---|
| 40% more time | | +40.9 |
| A plan mended every so many climbs | 2 | 1: -4.3 |
| States kept by the mends | 2 | 1: -2.3, 3: +1.7 |
| States kept by the turn's beam | 2 | 1: +1.0, 3: 0.0 |
| What a mend takes out | one command | two in a row: +2.2, one and all after it: -20.7 |
| The runner-up mended every third time | no | yes: -1.7 |
| The turn's 14 cuts offered to the mends | no | yes: -2.5 |
| The forced climbs made beams | no | yes: -3.8 |
| Mends in the short games | no | yes: +1.5 |
| Cuts offered at the turn's start | 14 | 8: -5.1, 20: -0.6 |
| Best plan attacked every so many climbs | 8 | 5: -1.9, 14: +1.6 |
| Replies remembered | 20 | 14: -3.8, 26: -1.9 |
| Replies left out above the worst by | 30 | 20: -2.0, 45: +1.8 |
| Replies left unsearched below the best by | 15 | 8: -5.7 |
| Share of the time in the short games | 32% | 25%: -1.8 |
| Margin of the first guess, times ten | 26 | 20: -1.9, 34: -3.2 |

**Nothing gains: mc stands at the best of all these.**

**One state is as good as two:** both beams with one play +0.5 ± 8.2 beside both with two. A beam of one state is a climb that tries every action at every step, where our climbs stop at the first whose last gain is below the best so far. What the beams brought is thus that nothing is left out, not the second plan. That went unseen in the study before, whose climbs that mend were the lazy ones.

**A study of what the climbs leave out** follows (`claude/ice-and-fire-e225-study6`, run 51994241675, seed 344): actions tried though their last gain is a few points below the best so far, in the turn's climbs, the replies and the short games; some climbs that leave nothing out; beams that skip the actions that lost much; the command that costs least to lose taken out first.

*A mistake on the way:* a change of the analysis build made it judge a plan after every search, which slowed its games by 16% and changed some guesses. The study of the time left was stopped after five minutes and starts again; the training games of seed 228 (run 51991509635) go on, valid but fewer. At its first settings, each study now answers as mc on 8 of 8 recorded games.

## Are positions or cuts missing?

Asked by the owner. Both were measured on the 43,239 positions of real CodinGame games in `cg.bank.gz` (branch `claude/ice-and-fire-e225-playouts3`; 29,596 of our turns, 13,323 of zasmu's, 262 of Yizhi1026's, 58 of testing_llm's), half of our training games starting from them.

**The training positions.** Number by number (cells, units, towers, gold, income), real positions fall outside the middle 99% of the training's in 0 to 3% of cases, for 1% expected. Taken together they can be told apart: a classifier separates real from training positions with an AUC of 0.82 from turn 5 on, and 10.5% of the real ones are 10 times rarer in training. Those are late positions with 3 or 4 towers and 2 mines on each side, where the training has more cells open to a cut. The network's score tells the winner no worse there: at turns 9 to 14, AUC 0.95 for the rarest against 0.89 for the common ones. Those games may simply be more decided, and telling the winner is not the same as ranking plans. *The gap is in the opponents:* nearly all of zasmu, almost none of the others now at the top.

**Our cuts.** On 991 positions of turns 7 to 16, 2,000 tries against 8 times as many, each plan judged as ours: +3.2 ± 2.2 points with the same cuts, +4.1 ± 2.6 with 60 cuts of up to 10 trainings at the turn's start. The larger offer brings +0.9 ± 1.4. The opponent's real plan is better than ours by 10 points in 1.4% of the turns, and in 1 of the 80 where it took 6 cells or more. By our own network's judgement, we miss few cuts.

**The opponent's.** On 9,616 of its turns, a reply search from nothing (2 cuts and 2 climbs, without the replies the bot remembers during a turn) was compared with the real move:

| Real move | Turns | Worse for us than all we imagined, by 10 points | by 30 |
|---|---:|---:|---:|
| Any | 9,616 | 11.0% | 5.4% |
| Took 6 of our cells or more | 607 | 23.9% | 16.5% |

60 more cuts leave 99% of those large misses. Of 398 missed moves drawn at random, a beam finds one as bad (to 10 points) in 32%, 20 climbs in 44%, one or the other in 50%. The step that hurts most comes after two others at the median. Among the 53 that took 6 cells or more, the opponent's plan first goes back by 10 points in 40%, which no climb goes through, and a unit's move comes before that step in 64%: the cut finder knows trainings only. The full bot remembers up to 20 replies and attacks its best plan, so it misses less; in its real games, 7 to 8% of the replies still cost 50 points more than foreseen.

**Two ideas dropped after a measure.** *Cuts that begin with a unit's move:* offered as replies, they find 0 to 4% of the missed moves. *Training games in more styles:* on 3,967 real positions, the network is off the score of a search by 4 to 7% of a win where such positions are 3 times rarer in training, against 10% where they are common. So what is rare is not what it judges badly.


## The climbs leave little out (study 6)

71,647 games of settings drawn at random, over mc's (run 51994241675; ± 3.6, or 4.4 and 5.1 for settings of three and four values). 40% more time is worth +35.1. No value beats mc's:

| Setting | mc | Tried | Elo |
|---|---|---|---|
| Points under the best so far at which our climb still looks further (`slack`) | 0 | 4, 12, 40 | -4.5, -7.0, -7.7 |
| The same for the replies | 0 | 4, 12 | -6.0, -0.6 |
| The same in the short games | 0 | 4, 12 | -4.3, -4.8 |
| A climb in so many tries every action | never | 8th, 4th | +3.4, +0.4 |
| Last steps begin with the hint | no | yes | -4.5 |
| States a beam keeps | 2 | 1 | -3.0 |
| A beam skips actions so many points worse | never | 100, 30 | +2.0, -3.2 |
| Mends begin with the command whose loss costs least | no | yes | -7.4 |

## Would a stronger teacher teach more?

Asked by the owner. On 6,674 positions of turns 6 to 14, each of another CodinGame game: how well the winner is foreseen by the networks' score, alone or with the score of mc's search (cross-entropy, fitted on nine tenths and measured on the last; less is better).

| Foreseen by | Loss |
|---|---|
| The networks' score alone | 0.4596 |
| With that of a search of 300 tries | -0.0188 ± 0.0052 |
| With that of a search of 2,400 tries | -0.0199 ± 0.0054 |
| *The longer search against the shorter* | *-0.0011 ± 0.0030* |

**A search eight times longer hardly labels better:** the difference is not established, and is 0.004 at most. What the networks lack is what the first 300 tries find, 0.019, against 0.001 to 0.005 between our networks. They already learned from such scores and did not take it in: going from 256 to 512 units, or to 1,024, gave 0.001 to 0.002 (E223, E224), and the third run of games nothing. So neither a longer search nor more of the same games is the way.

**Learning from what the search says of a position** (`e225-hard.txt`, branch `claude/ice-and-fire-e225-fits`, run 52006659574): four trainings of 20,000 steps that go on from tau2, on mc's own games (run 51991509635) and those of s28. The teachers are the usual three networks. In mc, over v053 (run 52012584314, 4,000 pairs each):

| Bot | Share of the search's score in what is taught | Positions where the search and the teachers disagree most | Elo over v053 [95%] |
|---|---|---|---|
| h0 | none | as they come | +78.5 [+70.9, +86.2] |
| h1 | half | as they come | +86.5 [+79.0, +94.1] |
| h2 | half | half of each step | +55.3 [+47.8, +62.8] |
| h3 | all | half of each step | +49.9 [+42.5, +57.4] |

*mc has +87.8 and +84.1.* **None gains, and drawing more of the disputed positions costs about 30 Elo** (h2 against h1). Not looked into: such positions may be those where the search's own score is wrong, or their share may bend the network's scale. A half share of the search's score does no harm, and its gain over none (+8 ± 11) is not established. mc keeps its networks.

## How to search the opponent's reply

On the 9,569 opponent turns without an HQ at stake: what each search from nothing leaves unfound, against the worst reply that any of them, or the opponent, found. A *mend* takes one command out of the worst reply and climbs on.

| Search | Tries | Points left | Misses 10 points or more |
|---|---:|---:|---:|
| 2 climbs, the bot's | 61 | 10.2 | 23.7% |
| 1 climb, 1 mend | 56 | 10.0 | 23.2% |
| 1 climb, 2 mends | 67 | 8.7 | 20.2% |
| 3 climbs | 76 | 8.8 | 21.0% |
| 2 climbs, 3 mends | 90 | 6.9 | 16.2% |
| 4 climbs | 91 | 7.9 | 19.2% |
| 2 climbs, 6 mends | 113 | 5.6 | 12.1% |
| 8 climbs | 155 | 5.4 | 13.2% |
| 2 climbs, 6 mends by beams (another run) | 210 | 4.6 | 9.9% |

A mend finds more than a climb for the same tries, and the first commands are the ones to take out first. In the whole bot, the opponent's search of the short games then finds a reply 10 points worse than all those known, for the plan it would play, in 7% of turns 9 to 14 and 20% of turns 15 to 22 (24 recorded games): nothing keeps that reply today.

**Study 7** (`claude/ice-and-fire-e225-study7`, seed 345) plays: mends in place of a climb or beside, more or fewer cuts offered to the opponent, beams in the attack, the opponent's whole search against our best plan once out of ideas, and the replies of the short games kept for the last choice.

76,321 games (run 52009260043), 40% more time worth +36.5 ± 3.5:

| Setting | mc | Tried | Elo |
|---|---|---|---|
| Climbs of the opponent's | 2 | 1, 3 | **-61.8, -6.3** (± 4.3) |
| Its mends | 0 | 1, 2 | +3.2, **-8.1** |
| Cuts it is offered | 2 | 0, 4 | -1.0, -0.9 |
| Cuts among its macro actions | 8 | 4, 14 | -2.0, +1.4 |
| Attacks by beams | no | yes | -1.5 ± 3.5 |
| Its whole search against our best plan, once out of ideas, for 5% of the turn | no | but for the turns of an attack, always | **+8.5, +6.3** |
| Replies of the short games kept for the last choice | no | yes | +2.8 ± 3.5 |
| A race between the plans of the short games, margin | none | 10%, 4% | +3.9, +2.1 |

*Only the opponent's whole search gains.* It serves most where the usual replies are fewest (+14.5 ± 8.7 with one climb): beside mc's two climbs it is worth +5.3 ± 6.1, so the gain to expect from it in mc is about 5, not 8. More thorough replies find worse ones, as measured above, and cost as much as they give. The bot **p1** is mc with that search.

## A command more, first

A mend takes one command out and goes on: each costs a pass over all the actions. The other way round takes one pass for all: put one more action *first*, keep what the rules still accept of the plan, and go on from the best two of these (an *insertion*). The action takes the place of the commands that it leaves no gold or no unit for. On the same turns, for the replies, and on 7,475 of our turns against a memory that stays the same:

| Search | Tries, reply | Points left | Tries, plan | Points left |
|---|---:|---:|---:|---:|
| 2 climbs, 1 mend by a beam | 102 | 6.4 | 116 | 13.9 |
| 2 climbs, 1 insertion | 103 | 4.9 | 121 | 12.6 |
| 2 climbs, 6 mends by beams | 212 | 2.8 | 228 | 6.5 |
| 2 climbs, 1 insertion, 3 mends by beams | 200 | 2.3 | 224 | 6.9 |
| 2 climbs, 1 insertion, 5 mends by climbs | 168 | 2.5 | 205 | 7.0 |
| 2 climbs, 12 mends by beams | 254 | 2.1 | 274 | 5.0 |
| 2 climbs, 1 insertion, 5 mends by beams | 242 | 1.7 | 267 | 4.7 |

A clear gain for the replies, a small one for our plans, which mends by beams already serve. *Two plans crossed* (all of one, then what is still possible of the other) find nothing more: dropped. **Study 8** (`claude/ice-and-fire-e225-study8`, seed 346) plays insertions for our plans and for the replies of the attack, before study 7.

76,347 games (run 52004287160), 40% more time worth +37.2 ± 3.5: insertions in our plans lose (-7.6 and -6.4 ± 4.3, for one or two), those in the replies of the attack give nothing (+0.6, +0.5). Also: without the forced commands -11.8 ± 3.5, a mend every 3rd climb and not every 2nd -3.2 ± 3.5, an attack every 5th climb and not every 8th -1.2 ± 3.5. Dropped: mc stays as it is.

## More tries once out of ideas do not help (study 5)

68,644 games (run 51999322904), 40% more time worth +42.1 ± 3.7. Once the search has nothing left to climb, to mend or to attack, it goes on with other plans instead of leaving its time to the short games:

| Setting | mc | Tried | Elo |
|---|---|---|---|
| From which turn | never | 2, 9 | +0.3, -1.4 (± 4.5) |
| The best other plans without one command (how many) | 3 | 0, 8 | -4.0, -0.6 |
| The best plan without two commands | no | neighbours, any | -0.5, -0.6 |
| Wider beams from the turn's start, up to | 8 | none, 64 | -1.7, +1.9 |
| A harder attack, 6 climbs a reply | no | yes | -2.6 ± 3.7 |
| Until which share of the climbs' time | 100% | 60% | +0.1 ± 3.7 |
| Short games' share of the time | 32% | 25%, 20% | **-5.4, -7.0** |
| Rounds of the short games | 2 | 1 | -3.4 ± 3.7 |
| Plans they compare | 3 | 5 | **-9.0 ± 3.7** |

(The five kinds of tries count only when the first setting is on, for half of the games.) *What is left over is worth nothing to the climbs, and what the short games get counts:* five plans in the same time cost 9 Elo. So study 7 also plays a race: once the opponent's searches are done, a plan more than 4% or 10% of a win behind leaves its time to the others.

## The opponent's whole search, once out of ideas

In study 7 ("How to search the opponent's reply", above), this setting is worth +8.5 ± 4.3 when it is on but for the turns of an attack, and +5.3 ± 6.1 at mc's own values of the others.

**p1** takes it so. The search is the bot's own, for the other side, without short games, for 5% of the turn; it starts from the worst reply known to the plan, and its answer joins the replies remembered. When it lowers the plan by more than the usual margin, the climbs start over against it.

It was played once, as a judgement, with no screening before: +94.7 [+89.3, +100.3] over v053, no fault (run 52015847035, 8,000 pairs). Against mc's judgement, on other maps, that is +10.6 ± 7.7, which agrees with the study.

**For the next release,** from the review: a best plan whose replies were never searched (one far below the best when it was found) takes the whole search's answer as its only searched reply, and its other replies are not searched any more. Search them first. The share of 5% also deserves a named constant.

**Against an older release** (ADR 0073, decision 2; run 52017440652, 4,000 pairs each on the same maps): over `ice-and-fire-v052`, v054 has +168.6 [+160.4, +176.9] and v053 +90.0 [+82.4, +97.8]. The gain shows there too, a little smaller (+78.6 ± 11.3).

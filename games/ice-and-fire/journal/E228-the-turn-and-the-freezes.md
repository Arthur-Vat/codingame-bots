---
id: E228
date: 2026-12-31
pull_request: "#557"
parent: ice-and-fire-v056
hypothesis: "A threat on the HQ of the side to act is not half a loss, as the bot scored it since v001, but worth what the networks say; and a turn as long as the machine's freezes allow loses fewer games to time on CodinGame than 54 ms always."
short: "A threat on the HQ of the side to act no longer counted as half a loss, networks that learnt such positions, the hand-made formula weighed again and turns of 56 ms until the machine freezes, over `ice-and-fire-v056`"
change: "The 500,000 points that a threat on the HQ of the side to act took from the score are gone. An answer leaves at 56 ms while no freeze was seen in the game, 50 after one, 46 after more, for 54 always; a freeze that ends past 30 ms of a turn makes it answer at once. New networks also learn the threatened positions, from this bot's own games. The opponent's searches in the short games get 1.35 times ours; the formula's terms have new weights, and less of its pressure term after turn 8; a reply starts with 12 cuts offered, for 8."
release: ice-and-fire-v057
sprt: accepted
elo: +114.7 [+75.1, +157.5]
pairs: 160
full_time: +114.7 [+75.1, +157.5]
screening: "+86.0 [+80.7, +91.4] over 8,000 pairs, the judgement (ADR 0073, run 53096132136)"
decision: promoted
cg_rank: "Legend, 1st of 114 (1st of 965 overall), score 43.22, ranking ended 2027-01-01: submitted through the API on the owner's approval (submission 42168724, SHA-256 72d2cab9ab09f90f475e01295e1a1b81652b445f82ba7a8efb702d59bfd1b864); 138 of its 160 ranking games won"
---

## In short

- **The judgement: +86.0 [+80.7, +91.4] over v056,** in 8,000 pairs (run 53096132136), for a goal of +80. It answered late in 65 of 16,000 games, v056 in 37.
- **The bot: 9f86b9fd,** frozen as `ice-and-fire-v057` (SHA-256 72d2cab9ab09f90f475e01295e1a1b81652b445f82ba7a8efb702d59bfd1b864), 97,105 characters.
- **Over the older releases,** reported only, 4,000 pairs each: v055 +168.1 [+160.0, +176.4], where v056 has +86.8 [+79.3, +94.4] on the same maps (run 53097353715); v054 +235.4 [+226.5, +244.6], where v056 has +162.2 [+154.2, +170.5] (run 53098527881).
- **The SPRT accepted it** at +114.7 [+75.1, +157.5] after 160 pairs, without a fault on either side (run 53099663711, commit 3a4d27b7). The judgement, over 8,000 pairs, says the most.
- **The price of a threat on our HQ, found by a question of the owner's:** since v001 a position where the opponent could take our HQ if we passed lost 500,000 points. Such positions are won in 33 to 38% of the games. Without that price: **+73.2 [+66.3, +80.2]** over v056 (run 53026891475).
- **The owner's question,** 2026-12-31: "Could you try to optimize search time again to get closer to the limit? Reason about elo gain".
- **A longer turn for every game would lose Elo.** Time brings 87 Elo a doubling, so 58 ms for 54 brings some +8; but it loses more games to freezes, and each 1% of games lost to time costs some 10 Elo to a bot that wins 83% of them.
- **A turn that follows the freezes gains,** by the model below, at 56 ms: some +4 in a calm hour, +10 in an average one, +25 in a bad one. Estimates, not measured: the arena's machines hardly freeze.
- **In the arena, level with v056:** +2.0 [-2.7, +6.7] over 8,000 pairs at 57 ms (run 53009435463). It answered late in 76 of 16,000 games, v056 in 20.
- **Networks that also learn threatened positions,** from the new bot's games: +78 ± 5 over v056 in two runs of 4,000 pairs, for +69.0 [+62.0, +76.1] with v056's (runs 53051431663 and 53058641148).
- **56 ms for 57** since then: worth the same in the model, and further from the cut.
- **On CodinGame, 2027-01-01:** 20 test games before the submission, none lost to time; then submission 42168724, 138 of its 160 ranking games won, 1st of 114.
- **A third round of networks gains nothing in games,** though its loss is lower: -0.9 ± 2.4 Elo in 159,410 games. The bot keeps the second's.
- **Settings found by studies of 130,000 to 160,000 games:** the formula's terms half way to their best values (+5.2 ± 3.2), its pressure term at 60% after turn 8 (+3.3 ± 2.4), 12 cuts at the start of a reply (+3.3 ± 3.0), more of the opponent's time in the short games (+3.2 ± 1.7). Each is small, and the best of many: their sum is likely less.

## The goal

The owner, 2026-12-31: "The goal is still +80 elo from now on": +80 Elo over `ice-and-fire-v056` at the judgement (8,000 pairs, [ADR 0073](../../../docs/adr/0073-campaigns-judged-by-a-fixed-size-run.md)), several improvements stacked.

## A threat on our HQ is not half a loss

The search scores a position at the start of our turn, after the opponent's reply. Since v001, when the opponent could pay for a chain to our HQ if we passed, the score lost `WIN / 2`, 500,000 points. The owner asked on 2026-12-31, of a side under such a threat that won 17% of the time in self-play: "How is that possible? We should be able to detect it in 100% of the cases?" We do detect it; the price was wrong. It is our turn, and a tower, a unit or a cut often answers.

**What such positions are worth.** In training games made on this session's machine:

| Side to act | Positions | Won |
|---|---|---|
| Its HQ is threatened, old price | 1,682 (4.2%) | 37.9% ± 2.3 |
| The same, games with a price of 60 points | 2,577 (3.9%) | 32.7% ± 1.8 |
| It can take the other's HQ now | 188 and 345 | 95.2% ± 3.1, 96.8% ± 1.9 |
| Neither | 102,355 | 51% |

The networks had never learned the threatened ones, and yet foresee them best with nothing taken off: loss 0.362 at 0 points, 0.437 at 60, 1.44 at 300 (the 2,577 positions).

**What the old price did,** from the code:

- a plan that gains much but leaves a threat to answer came after any plan without one;
- the opponent's reply feared most was a mere threat, rather than the cut that costs us most;
- the short games took a threat for the end of the game.

**Games.** Each side's price drawn at random, on this session's machine at 56 ms, Elo over the old price:

| Points taken | First study, 3,362 games | Second, 4,005 games |
|---|---|---|
| 0 | | **+59 ± 24** |
| 30 | | +39 ± 24 |
| 60 | +44 ± 24 | +54 ± 25 |
| 100 | | +41 ± 24 |
| 150 | +19 ± 24 | |
| 400 | 0 ± 24 | |

Then on GitHub, over v056, 4,000 pairs each (run 53026891475), both with the turn of 56 ms and the networks' positions read in place:

| Bot | Elo |
|---|---|
| **Nothing taken** (commit dba8c360) | **+73.2 [+66.3, +80.2]** |
| 60 points (commit 73a9c5bd) | +53.9 [+47.1, +60.8] |

**How it stayed for so long.** The fit of the formula's weights ([E116](E116-weight-fit.md)) left it out as a rule, and every later study of the terms took that list. [E218](E218-learned-evaluation.md) kept it beside the networks as a rule, and the trainer left such positions out, so that no measure of the networks could show it. [E185](E185-win-first.md) saw it overrule races that we win, and mended that case. [E223](E223-after-the-networks.md) saw good plans thrown out by "false alarms" at -500,000, and gave the search more time to find the defence. The 47 measures of misjudged positions (E226) left them out too.

**What follows:**

- the trainer now learns these positions from their results, and reports their loss apart;
- every setting tuned beside the old price is tried again (study 4476);
- the other rule, +1,000 when the HQ can be taken now, agrees with the results above.

## What time costs

`ice-and-fire-v056` lost 4 of its 160 ranking games to time (2.5% [0.7, 6.3]), of 27 lost, at an hour that the check before the submission called calm. Its answers leave at 54.1 ms at the median, 56.0 at 99%.

The probes of [E227](E227-faster-and-its-own-games.md#when-codingame-cuts-an-answer) (80 games on CodinGame, 10,271 turns, every pause of the clock noted) say how freezes come:

- **In groups within a turn.** In the 10 ms after one of more than 4 ms ends, another of more than 6 comes at 20.7 a second (32 in 1.55 s), for 0.48 a second before any. Many start 1.0 or 4.0 ms after the last ended, as when a scheduler shares the core between two programs.
- **In groups within a game.** The first of a turn comes at 0.30 a second while the game has had none, 0.39 after one, 1.02 after four.
- **For 12.5 ms at the median,** 25.6 at 95%.
- **The first turn says little:** after one without a freeze (136 sides, 0.3 s in the probes) they come at 0.45 a second, after one with some (24 sides) at 0.61.

A simulation of games with these rates, lengths and groups, for a bot that wins 83% of its games; Elo over v056, on the ladder:

| Answers leave at | Very calm hour | Calm | Average | Bad |
|---|---|---|---|---|
| 54.2 ms, v056 (games lost to time) | 0.9% | 1.9% | 4.1% | 7.2% |
| 56 ms | +2.1 | -1.1 | -5.7 | |
| 58 ms | +3.8 | -3.1 | -12.8 | |
| 60 ms | +5.3 | -5.0 | -21.0 | |
| 54.2, at once after a freeze past 30 ms | +1.2 | +1.8 | +4.8 | +9.6 |
| **57 / 50 / 46 by freezes seen, and at once** | **+4.0** | **+3.7** | **+8.4** | **+23.2** |
| 60 / 50 / 46, and at once | +6.4 | +3.0 | +6.6 | +18.2 |
| 58 / 50 / 46, never at once | +3.4 | +1.7 | +3.4 | +14.8 |

- The model's losses to time in a calm hour (1.9%) are within the interval of the 160 games. In average hours, 4,985 older ranking games with their answers moved to 54.4 ms give 4.9%.
- **57 and not 58 or more:** those older games lose far more from 58 ms on than the model says (2.6% at 58 and 6.0% at 59 in quiet hours, for 0.7% at 54.4), since a few answers leave 1 or 2 ms late without a freeze.
- A length that follows the rate of freezes smoothly does no better than the three steps.

## How the bot sees a freeze

Every reading of the clock goes through one function, which counts a gap of more than 6 ms since the last one. The search reads it some 2,200 times a turn. On this session's machine the longest work between two readings took 2 to 3 ms, while the opponent answers again (`crossed`), so the clock is read there too: on CodinGame's slower processor it could have passed for a freeze. Noting freezes from 6 ms rather than 4 costs under 1 Elo in the model.

## In the arena

Run 53009435463 (commit 9a367f20, 8,000 pairs on 15 runners): **+2.0 [-2.7, +6.7]** over v056, for the +4 to +6 that 3 ms more should bring in games without freezes. It answered late in 76 of its 16,000 games, v056 in 20: some 0.35% more games lost, about 1 Elo of what is missing.

So the first length goes from 57 to 56 ms. The model run again with freezes noted from 6 ms, Elo over v056 (very calm, calm, average, bad hour):

| First length | Very calm | Calm | Average | Bad |
|---|---|---|---|---|
| 54.2 ms | +0.6 | +3.0 | +11.7 | +27.1 |
| 55 ms | +1.8 | +3.6 | +11.0 | +26.5 |
| **56 ms** | **+3.3** | **+3.8** | **+10.4** | **+25.4** |
| 57 ms | +4.5 | +4.0 | +9.4 | +24.0 |
| 58 ms | +5.4 | +4.2 | +8.4 | +23.2 |

Not played at 56 ms on its own: it is the base of the improvements that follow (ADR 0062, a gain below +15 waits).

**The rows' tables** now have room for 32,768 rows from the start, for 16,384 (E227's known limit): room not used costs nothing, and growing took 8 ms or more.

## v056's games on CodinGame

The [release's check](../research/codingame/surprise-by-release.md) on 159 of its ranking games, judged by its own search: large misses in 5.1% of the turns (v055: 5.5%), foreseen large removals in 2.6% (4.1%), HQ threats not foreseen in 0.2% (0.2%).

**The losses that come at once.** In about 10 of its 26 losses, the score was level or better and one turn later the HQ could not be saved. In self-play that is 10% of the losses (310 games). From 49 such positions, one turn before (score -39 at the median), played on by the bot itself:

| From there | Won |
|---|---|
| The plan that was played | 15% ± 6 |
| A new search of the same time | 21% ± 7 |
| 4 times the time | 24% ± 9 |
| 16 times | 24% ± 9 |

No search sees the loss coming: more time does not find it. Once the search says that the HQ is lost (303 turns of 432 games), one of 16 times the time finds a defence in 28% of them, which wins 7% of the games, against 3% for a new search of the same time.

**Wins missed:** in 0.2% of 1,928 turns from turn 7 on, a search of 8 times the time takes the HQ and the bot's does not. Rare.

## Where a try waits

On this session's machine, a score spends 38% of its cycles on arithmetic, 30% on data that is not in the first cache, 23% on code that is not, and 10% on wrong branches. Each score runs through some 42 KB of code, for a first cache of 32 KB.

- **AVX2,** which CodinGame's processor has: the same bot takes 0.926, 0.971 and 0.974 of the time on three machines (runs 53012544436, 53012541904, 53012538620). It would need `unsafe` and gain some 4 Elo: dropped.
- **Less inlining, or another optimization level,** to run through less code: slower.
- **CodinGame compiles at level 3:** the program played there on 2026-12-31 has the size of one made here at level 3, not at 2.
- **The last positions of each network read in place, not copied** (commit e1b2d504): the same answers on 200 positions, and a little faster.

## The gap between the networks, learned during the turn

The large network is asked only when the small one, plus a guess of the gap between the two, does not settle the score. The guess was the gap at the nearest position seen. Now each kind of cell that differs from it adds what such changes brought before, learned at each full question and forgotten at each turn (branch `claude/ice-and-fire-e228-gap`).

On 527,478 recorded questions, for the same points lost to wrong answers, the large network is asked for 23.4% of the scores, not 30.1%. In the bot that is only 1.6% of the time ([0.9, 2.4], run 53016853991): the questions left cost more each.

Run 53016851072, 4,000 pairs each over v056, all with E228's turn of 56 ms:

| Bot | Elo |
|---|---|
| The networks' positions read in place | +6.6 [-0.2, +13.4] |
| The same with the learned gap | -0.4 [-7.5, +6.6] |
| The same with the learned gap and a margin 1.6 times as wide | +4.9 [-2.3, +12.0] |

**No gain to see: the learned gap stays out** unless a study of its margins says otherwise.

## Where a turn's time goes, by the position

The owner, 2026-12-31: "could you optimize how the search is planned (between each step ours / opponent / and so on) based on the turn or the position?" Phases of the game had shown nothing (E227). Study 4475 (run 53019670315, commit 8f21a73a, 97,177 games, on the bot with the learned gap and the old price of a threat) draws rules by the position; Elo over none, ± 3 to 4.4:

| Rule | Elo |
|---|---|
| The short games get 7% more of the turn when the replies hurt more than usual, or 7% less | -2.3, -1.5 |
| The same when a side is well ahead | +0.4, +2.4 |
| The same when there are many actions | +1.2, -3.5 |
| The climbs end once the best plan has not risen for 30% or 45% of their time | **-9.1**, -2.9 |
| They go on for 8% of the turn when it rose near their end | -0.7 |
| One climb of the opponent's, for two, against a plan 1 or 6 points below the best | **-4.6**, -1.3 |
| No short game for a plan 15 or 40 points below the best | **-11.9**, -1.7 |
| **Up to 8 plans, for 5, when they are within 4 or 10 points of the best** | **+5.4**, +1.7 |
| The opponent's searches in the short games get 135% or 74% of ours | +1.9, -1.4 |
| More for them when the replies hurt more than usual, or less | +0.6, -0.1 |

**The even plan stands.** Only the plans compared when they are close may be worth a second look, the best of some 20 values: chance could give it. A turn 12% longer gives +13.7 ± 3.1 in the same games.

The margins of the learned gap, in the same study, bring nothing clear either (-0.2 to +4.5, ± 4.4): it stays out.

## A tiny estimator in place of the hand-made formula

The owner, 2026-12-31: "Instead of the handmade formula, is there a way to learn something from a very small estimator?" The formula hardly tells who wins but is worth some 49 Elo (E224), since it tells apart the plans of one turn. So this one learns that: which of two plans of a turn a deeper search prefers. It reads 17 measures of each side (gold, income, land, units, towers, mines, what the other can take, the worst cut and so on). Branch `claude/ice-and-fire-e228-tiny`; the bot against itself on this session's machine.

- **On the five plans that the short games compare** (7,151 turns, 26,760 plans), the measures say nothing of what the short games find: 0.3% of the differences, for 0.6% by the score alone.
- **On five plans drawn at random,** cut short at random (13,405 turns, 39,314 plans of 815 games), as the climbs meet them. The share of the differences told, on turns held out:

| Estimator | Turns 1 to 8 | From turn 9 |
|---|---|---|
| The networks alone | 17.2% | 14.5% |
| **With the formula, as in the bot** | **18.1%** | **15.6%** |
| With the formula at a fitted share | 18.0% | 15.6% |
| The networks and the measures, linear | 17.0% | 15.2% |
| The networks and 8 units on the measures | 16.0% | 13.6% |
| The networks, the formula and the measures | 17.4% | 16.1% (+0.5 ± 0.35) |

**Dropped:** no estimator does better than the formula, whose share is already the one that a fit gives. The best adds half a point of the differences late in the game and nothing early, for measures that cost time. The 8 units may want more turns than these; the linear ones do not suggest that there is much to find.

## The settings again, without the price of a threat

Every setting was tuned while the bot paid that price. Study 4476 (run 53037485514, commit 30e0ef99, 112,162 games, stopped at 33 parts of 55 since the rest would only sharpen what brings nothing) draws 27 of them on the bot without it. Elo over the bot's own value, ± 3.5, or ± 2.9 where one other value was tried:

| Setting | Bot's | Others tried |
|---|---|---|
| **The formula's pressure term** (what a side lacks to reach the other's HQ) | 100% | **half +6.9**, one and a half -18.2 |
| Price of a threat on our HQ, points | 0 | 20 -7.4, -20 -5.2 |
| What taking the HQ now adds, points | 1,000 | 200 +1.4, 500,000 -0.6 |
| The formula up to turn 8 | 80% | 50% -1.7, 110% -4.9 |
| The formula after turn 8 | 25% | 12% -2.2, 40% -12.2 |
| The correction | 100% | 60% -13.4, 150% -5.7 |
| The short games' share of the turn | 32% | 24% -1.7, 40% -5.5 |
| Plans compared | 5 | 4 -3.0, 7 -0.8; up to 8 when within 4 or 8 points, -0.7 and -0.7 |
| Rounds | 2 | 1 -4.4, 3 -0.3 |
| Weight of the last score | 30% | 0 -13.3, 60% -5.0 |
| How far behind a plan leaves the games | 6% | 3% -0.4, 12% -1.4 |
| The opponent's time in them, of ours | 100% | 135% +2.4 |
| Share of the time left that mends the best plan | 10% | 20% +2.7 |
| Replies too far to matter, points | 30 | 60 +1.0 |
| Climbs of a reply, turn | 2 | 3 -3.5 |
| Climbs of a reply, short games | 2 | 1 **-35.8**, 3 -0.9 |
| Cuts of a reply | 2 | 3 -2.0 |
| Replies remembered | 20 | 40 -3.4 |
| Last gain under which a reply's last pass leaves an action out | -40 | -80 -2.8 |
| Margin to leave a plan without replies, turn | 15 | 8 -5.8, 30 +0.5 |
| The same, short games | 15 | 5 -1.4, 30 +1.9 |
| Near ties | 12 | 0 -2.2, 24 -3.7 |
| Fall that starts the climbs again | 3 | 8 -1.2 |
| One climb in so many attacks | 8 | 4 -6.3 |
| Turn after which the first actions rarely chosen are tried last | 6 | 3 +2.2 |

- **The settings hold.** Only the pressure term moves, and it speaks of threats on the HQs as the price did: at 100% it was the best share while that price was paid (E227). A turn 12% longer gives +17.6 ± 2.9 in the same games.
- **The more plans when they are close,** which study 4475 gave +5.4 for, bring nothing here: that was chance.

Study 4477 (run 53045984887, commit b34dbeea, 69,657 games, stopped at 22 parts of 55 for the same reason) takes the pressure by phase, each other term of the formula, and 16 settings of the search never studied since the price went. Elo over the bot's own value, ± 4.5, or ± 3.7 where one other value was tried:

| Setting | Bot's | Others tried |
|---|---|---|
| Pressure up to turn 8 | 100% | half +0.5, nothing -7.2 |
| **Pressure after turn 8** | 100% | **half +7.7**, nothing +5.8 |
| Gold | 100% | half -0.4, one and a half -2.2 |
| Income | 100% | half -2.6, one and a half -12.3 |
| Cells | 100% | half -7.9, one and a half +1.4 |
| Cost of the units | 100% | half -9.8, one and a half -2.4 |
| **Strong units** | 100% | **nothing -19.3**, twice -6.5 |
| What the other can take | 100% | nothing +0.4, twice -8.2 |
| Way to the goal | 100% | nothing -14.8, twice +1.9 |
| Front | 100% | nothing -2.1, twice -0.4 |
| What taking the HQ now adds, points | 1,000 | 200 +2.5, 80 +3.7 |
| Credit for removed units | 25% | 12% +1.0, 45% +4.9 |
| Length of a reply's cuts | 7 | 6 +0.8 |
| Cuts offered: to a reply | 8 | 5 +6.1, 12 +4.7 |
| Cuts offered: at our root, then after it | 14, 4 | 9 +0.6, 22 +1.9; 2 +1.8, 7 +4.4 |
| Scores of a reply's climb | 300 | 200 -0.9, 450 0.0 |
| Climb at which the beam starts | 2 | 5 -2.2, never -8.5 |
| Plans that the beam keeps | 2 | 1 -8.2, 3 +4.0 |
| One climb in so many mends | 2 | 3 -7.1 |
| Points of an even chance, short games | 50 | 30 -1.0, 80 -2.3 |
| Weight of the plan's own score | 75% | 40% +0.5, 120% -4.3 |
| First answer's share | 1.5 | 1 -6.8, 2.2 -1.8 |
| Points lost for a mend | 1 | 4 -2.1 |
| Where the short games' climbs stop | 75% | 62% +2.5, 88% -1.9 |
| The opponent's time in the short games, of ours | 100% | 135% +4.9 |
| Share of the time left that mends the best plan | 10% | 20% -2.7 |
| Weight of the large network, for 1 of the small | 2 | 1.3 -2.7, 3.5 -3.0 |
| Margin of the small network's guess | 100% | 65% -3.3, 150% -1.5 |

- **Half the pressure, after turn 8 only:** a gain again, as in study 4476.
- **What the formula brings** comes from strong units, the way to the goal, the cost of the units and the cells. What the other can take, the front and the gold bring nothing to see.
- **The opponent's time at 135%** comes out ahead in three studies (+1.9, +2.4, +4.9): +3.0 ± 2.0 together, but picked among some 70 settings, so to be played before it is believed.
- Two other values beside the bot's both ahead (cuts offered to a reply) is what chance looks like. A turn 12% longer: +14.6 ± 3.7.

**Study 4478** (run 53053970237, commit ad5f9e17, 110,830 games, stopped at 33 parts of 55) asks again, on the networks of the second round (below), what came out ahead or looked useless; ± 2.9:

| Setting | Bot's | Other tried |
|---|---|---|
| Pressure after turn 8 | 100% | half +1.6 |
| **The opponent's time in the short games, of ours** | 100% | **135% +3.6** |
| What taking the HQ now adds, points | 1,000 | 200 +0.5 |
| Credit for removed units | 25% | 45% +0.2 |
| Cuts offered after the first action | 4 | 7 +1.6 |
| Plans that the beam keeps | 2 | 3 -1.1 |
| Where the short games' climbs stop | 75% | 62% -2.6 |
| Turn after which the first actions rarely chosen are tried last | 6 | 3 -0.1 |
| Margin to leave a plan without replies, short games | 15 | 30 +0.2 |
| Gold | 100% | nothing -6.5 |
| What the other can take | 100% | nothing -4.9 |
| Front | 100% | nothing +0.2 |

- **The opponent's time at 135% is in the bot:** three studies had it ahead, and this one, asked after them, has it too. Some +3 Elo.
- **Half the pressure stays out:** its gain does not hold beside the new networks.
- Gold and what the other can take do count; only the front brings nothing.

## Networks that learn threatened positions

Until now no network learned a position whose side to act has its HQ threatened, since the bot gave it half a loss. The trainer now learns them as the others (branch `claude/ice-and-fire-e228-train`).

**The new bot's games:** run 53028833021, seed 235: 1,499,411 games, 4,407,305 playouts, 40,458,866 positions.

**First round** (run 53027580834, on older bots' games, from the bot's networks): on positions of the session's own games, the large pair's loss against that of the bot's networks:

| Positions | Games with the old price | Games with a price of 60 points |
|---|---|---|
| Not threatened | -0.0011 ± 0.0003 | -0.0005 ± 0.0002 |
| Threatened | -0.0035 ± 0.0062 | **+0.0063 ± 0.0040, worse** |

They say 36.5% where 32.7% were won: older bots played such positions badly on both sides, so their games promise too much. The second round learns them from the new bot's games alone (`fit --threats`, run 53039600895).

The large ones end at an entropy of 0.437, a calibration slope of 0.98 and an error of 0.5%, 78.0% of the winners right; noise is 90% of a step's gradient at the end; 23% of the units never act.

**Second round** (run 53039600895: as the first, but threatened positions from the new bot's games alone), against the bot's networks, all of them averaged as the bot does:

| Positions | Games with the old price | Games with a price of 60 points |
|---|---|---|
| Not threatened | **-0.0022 ± 0.0005** | **-0.0017 ± 0.0004** |
| Threatened | -0.0055 ± 0.0046 | +0.0012 ± 0.0031 |

Twice the first round's gain on ordinary positions, and no longer worse on threatened ones. What the trainings report:

| Network | Loss on results | Threatened | Entropy | Slope | Calibration error | Noise in a step, at the end | Units that vary |
|---|---|---|---|---|---|---|---|
| Large, first half | 0.4546 | 0.3463 | 0.4413 | 1.00 | 0.35% | 91% | 71% |
| Large, second half | 0.4595 | 0.3534 | 0.4436 | 0.98 | 0.47% | 89% | |
| Small | 0.4676 | 0.3469 | 0.4453 | 1.01 | 0.37% | 70% | 91% |

Packed as before, they take 96,992 characters and cost no speed (commit f2c1cb89, branch `claude/ice-and-fire-e228-nets`).

**In games** over v056, 4,000 pairs each, at the new speed of record 0083 (run 53051431663):

| Bot | Elo |
|---|---|
| E228's, with v056's networks (commit 1c37f374) | +69.0 [+62.0, +76.1] |
| **With the second round's** (commit 1aa5ec7d) | **+83.4 [+76.0, +90.9]** |
| The same with half the pressure in every phase (commit 3bda0f75) | +75.3 [+67.8, +82.9] |

The networks bring +14 ± 10. Half the pressure, which gained in two studies on the old networks, comes out 8 ± 11 lower beside the new ones, and study 4478 on them gives it +1.6 ± 2.9: it stays out.

**A small network of 64 pairs, for 56:** 2.6 points off its full precision, for 5.0, but an answer takes 11% longer on this session's machine (63.0 ms for 56.5 at the same number of tries): some -13 Elo. Dropped without games.

**Simple measures add nothing there:** 17 of them (gold, income, distances to the HQ, units, free cells and towers near it) on 4,259 threatened positions leave the loss at 0.3729 ± 0.0045. What the search finds takes 0.044 off.

**Corrections from nothing, beside the bot's networks** (run 53037396116, 60 minutes, some 30,000 steps, three of them), their loss against that of the bot's own correction:

| Positions | Games with the old price | Games with a price of 60 points |
|---|---|---|
| Not threatened | +0.0021 to +0.0028 (± 0.0013) | +0.0003 to +0.0008 (± 0.0010) |
| Threatened | -0.0059 to -0.0044 (± 0.007) | **-0.0086 to -0.0077 (± 0.005)** |

Better where the HQ is threatened, no better elsewhere or a little worse. The bot's (run 52065218568 of E226) had 110 minutes on a faster machine, so the next ones begin from it: two beside the bot's networks (run 53047699541), three beside the second round's.

**Corrections that begin from the bot's, beside v056's networks** (run 53047699541, 45 minutes, two seeds that end alike), their loss against the bot's own correction, each beside the networks named:

| Positions | v056's networks, both sets of games | The second round's |
|---|---|---|
| Not threatened | +0.0006 ± 0.0008, **-0.0011 ± 0.0006** | +0.0003 ± 0.0008, **-0.0014 ± 0.0006** |
| Threatened | -0.0029 ± 0.0052, **-0.0086 ± 0.0037** | **-0.0070 ± 0.0052, -0.0127 ± 0.0037** |

Better than from nothing, and good beside the new networks too, which they never saw. Of their 16 second units, 4 still say nothing and are dropped, as in the bot's.

**Corrections that begin from the bot's, beside the second round's networks** (run 53049660820, 60 minutes, three seeds that end alike; their mean is no better), their loss beside those networks against the bot's correction: threatened -0.0076 ± 0.0088 and **-0.0183 ± 0.0060**, others +0.0007 ± 0.0010 and **-0.0012 ± 0.0007**.

**In games on this session's machine,** all with the second round's networks: one of the first pair (trained beside v056's) over the bot's correction, +9.3 [-5.9, +24.4] then -5.4 [-20.8, +10.0], 900 pairs each: **+1.9 [-8.9, +12.7]** together. The mean of the three trained beside them: **-1.7 [-12.5, +9.0]**, 1,800 pairs.

**Over v056,** 4,000 pairs each (run 53058641148), all with the second round's networks:

| Correction | Elo |
|---|---|
| The bot's (commit 1aa5ec7d) | +73.4 [+65.9, +81.0], and +83.4 before: **+78 ± 5** together |
| Trained beside v056's networks (commit f069b86f) | +80.5 [+73.0, +88.1] |
| Trained beside the second round's (commit 57556395) | +82.0 [+74.5, +89.6] |

With the games between them, the last is +1 ± 7 over the bot's and the other +2 ± 7: **no gain to see,** whatever their loss says. The second round's networks bring +9 ± 9 over v056's, for the +14 of the first look.

**A third round:** games by this bot with the opponent's time at 135% (run 53062664103, seed 236), then four large networks and two small ones, each on a quarter of six runs of games, going on from the second round's (study 53070237624). The bot's are the mean of the four and the mean of the two. On games that none of them learned from, the loss of the two together, over the second round's:

| Positions | Games with the old price | Games with a price of 60 points |
|---|---|---|
| Not threatened | **-0.0010 ± 0.0002** | **-0.0012 ± 0.0002** |
| Threatened | -0.0013 ± 0.0015 | **-0.0020 ± 0.0010** |

Half of what the second round brought. The mean of four is no better than the best of them alone. Own entropy 0.44, calibration error 0.3 to 0.4% (large) and 0.3 to 0.5% (small), winners right 78%; at the last step, 90% of a large one's gradient is noise, so more steps at that rate would teach it little. In the bot: 96,963 characters.

**In games, no gain to see:**

| Bot | Games | Elo |
|---|---|---|
| The third round's networks (commit e2da8ae5) | 4,000 pairs over v056 (run 53080283476) | +80.2 [+72.8, +87.6] |
| The same, over the second round's (commit 1f89af4f) | 1,200 pairs on the session's machine | -13.6 [-27.0, -0.3] |

The second round's bot is at +78 ± 5 over v056 without the opponent's time at 135%, which a study puts at +3. So the third round is level with the second, or a little under, whatever its loss says. The two rounds' scores differ by 2.8 points in the mean, and the mean of their weights loses as much as the mean of their losses. **Settled by the study 4481,** which draws the networks as a setting: the second round's +0.9 ± 2.4 Elo over the third's, in 159,410 games. So the bot keeps the second round's, and no fourth round is played: what the loss still gains is too little to show in games. The third round's list of trainings and its bot stay on the branches `claude/ice-and-fire-e228-train` (0e67d9f2) and `-nets3` (040897b2).

## The HQ taken by a step, then a chain

3 to 5% of the positions where a side can take the other's HQ now are lost by it. The bot looks for a unit's step onto the HQ, then for a chain of trainings; a unit that steps first, then a chain from where it stands, is found only if a climb happens to build it, and the replies to our plans lack it in the same way.

| 343 games of the candidate against itself, half the time of a turn | Turns | HQ taken at once | Games won |
|---|---|---|---|
| A chain alone takes it | 180 | 180 | 180 |
| **A step, then a chain** | 129 | 109 | 127 |

So 20 such wins were missed, and two of these games were lost: a few Elo at most. Two versions look for them in our turns, in the short games' and in the replies, and take half a win off a plan that leaves our HQ so:

| Version | Over the candidate (1,200 pairs on the session's machine) | Share of a turn spent looking: mean, one turn in a hundred |
|---|---|---|
| First (81a08006): only where the quick test of the networks says that the HQ can be taken | +8.1 [-4.6, +20.8] | 0.3%, 2.3% |
| Whole (87307ce1): also the chains that cut a tower off first, which that test does not see | **-16.8 [-29.0, -4.7]** | 1.8%, 15% |

- The whole version takes every such win (43 of 43 in 143 games), and is slower where the game is decided; by what time is worth, that costs it 2 or 3 Elo on average, not 17. What else separates the two is not known, and chance may be a good part of it, so **neither number stands alone.**

**Settled by the study 4480:** 132,839 games where each side draws its settings (run 53070318441), the step then the chain in our turns, in the replies, and for the plans that leave our HQ so. In Elo:

| Setting | Elo |
|---|---|
| In our turns, where the quick test says so | -1.0 ± 3.2 |
| In our turns, always | +0.3 ± 3.2 |
| In the replies | +1.1 ± 2.6 |
| Half a win off the plans that leave our HQ so | +0.4 ± 2.6 |

**Nothing to gain, nothing lost:** both matches above were chance, and the search finds these wins itself often enough. Left out.

## The formula's terms moved together

In the studies 4477 and 4478 no term of the formula gained enough to be told from chance, but most curves had their best a little off the bot's value. The study 4480 moves them together, half of the way and the whole way to these bests: income -16%, cells +35%, cost of the units +15%, strong units +25%, the opening's goal +65%.

| Setting of the study 4480 | Elo |
|---|---|
| **Half of the way** | **+5.2 ± 3.2** |
| The whole way | +2.7 ± 3.2 |
| The formula's share 65% for 80% up to turn 8; 18% for 25% after | -2.3 ± 2.6; -2.2 ± 2.6 |
| The correction at 120% | -3.0 ± 2.6 |
| The opponent's time in the short games 180% for 135% | +0.9 ± 2.6 |
| The large network three times the small one, for twice | -0.1 ± 2.6 |

The same study on the session's machine (15,036 games) says +4.1 ± 9.6 for half of the way. **Over v056: +87.0 [+79.4, +94.6]** in 4,000 pairs (run 53080283476), with the third round's networks (commit 040897b2). 33 games lost on time of 8,000, for v056's 12.

**A test fails with these weights:** `a_short_game_takes_the_better_answer_found_in_another`, now on 160 positions for 4. On one of them the same plan scores 369 with more replies known and 368 with fewer. Scored whole, it is 368 both times: the small network's guess puts aside a reply a little worse than the worst. The former networks do it on other positions (38 then 42, 11 then 12). With the second round's networks, which the bot keeps, the test passes as it was before, and is left so.

## The settings once more, around the new formula

Study 4481 (run 53081971219, 159,410 games), around the bot with the formula's terms half of the way:

| Setting | Elo |
|---|---|
| **The formula's pressure term at 60% after turn 8** | **+3.3 ± 2.4** (at 50% in the studies before: +7.7 ± 4.5, +1.6 ± 2.9) |
| **12 cuts offered at the start of the opponent's replies, for 8** | **+3.3 ± 3.0** (+4.7 ± 4.5 before) |
| 5 such cuts | -0.7 ± 3.0 |
| 7 cuts at the later steps of a climb, for 4 | -0.3 ± 2.4 |
| The formula's income 15% lower; cells 20%, cost 15%, strong units 15%, goal 30% higher, each alone | -1.4, -2.1, -0.7, -0.7, -2.1 (± 2.4) |
| The cells that can be taken at 60% | -3.2 ± 2.4 |
| The second round's networks, for the third's | +0.9 ± 2.4 |
| The correction trained again beside v056's networks; beside the second round's | +0.6 ± 3.0; -3.2 ± 2.9 |

The first two are in. Each term of the formula alone loses when it goes further, so the half way of the study 4480 was the right place. **The bot is now** commit 9f86b9fd (branch `claude/ice-and-fire-e228-final`): the second round's networks, the opponent's time at 135%, the formula's terms half of the way, less pressure after turn 8, 12 cuts at the start of a reply.

Study 4482 (run 53089334654, 169,196 games, ± 2.3 each), twelve settings around that bot. None gains, so it is the final one:

| Setting | Value | Tried | Elo |
|---|---|---|---|
| The opponent's searches for a reply in our turn's search | 2 | 1 | **-32.7** |
| Replies remembered | 20 | 14 | -5.4 |
| One climb in so many attacks our best plan | 8 | 14 | -5.0 |
| The formula's pressure term up to turn 8, % | 100 | 65 | +0.3 |
| The same after turn 8, % | 60 | 25 | +0.4 |
| Cuts offered at the start of a reply; the longest | 12; 7 | 18; 8 | +0.3; -1.3 |
| Cuts offered at the start of our turn; the longest | 14; 7 | 20; 8 | +0.1; -0.3 |
| Plans that a reply's search scores at most | 300 | 420 | +1.1 |
| A reply's action dropped when its last gain was below, points | -40 | -15 | +0.8 |
| Width of the beam | 2 | 3 | -0.1 |

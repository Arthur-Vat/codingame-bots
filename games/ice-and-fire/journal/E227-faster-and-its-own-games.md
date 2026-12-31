---
id: E227
date: 2026-12-30
pull_request: "#553"
parent: ice-and-fire-v055
hypothesis: "A faster search, networks trained on the released bot's own games and a longer turn beat `ice-and-fire-v055`."
short: "A faster search, networks trained on every generation of games and turns of 58 ms beat `ice-and-fire-v055`"
change: "The networks read each cell whole, by its kind, with whole numbers up to the last layer, and go on from the nearest position they saw; their weights come from every generation of games; five plans are compared by short games that share and mend their plans; a turn takes 58 ms for 45."
release: ice-and-fire-v056
sprt: accepted
elo: +79.5 [+47.9, +112.5]
pairs: 240
full_time: +79.5 [+47.9, +112.5]
screening: "+87.9 [+82.6, +93.2] over 8,000 pairs, the judgement (ADR 0073, run 52991633733)"
decision: promoted
cg_rank: "Legend, 1st of 114 (1st of 963 overall), score 42.64, ranking ended 2026-12-31: submitted through the API on the owner's approval (submission 42164473, SHA-256 f57edcef6c5d944605e6965ecb151704b39b493fd9827f6e2bef2d1eacf799b8); 133 of its 160 ranking games won"
---

## In short

- **The bot: 74adab02,** frozen as `ice-and-fire-v056` (SHA-256 f57edcef6c5d944605e6965ecb151704b39b493fd9827f6e2bef2d1eacf799b8).
- **Judged at +87.9 [+82.6, +93.2] over v055** in 8,000 pairs, for a goal of +80; 22 answers late in 16,000 games, v055's 2. Over the older releases, reported only, 4,000 pairs each: v054 +162.6 [+154.5, +170.8] (run 52998814396), v053 +240.7 [+231.4, +250.3] (run 52998838099).
- **The SPRT accepted it** at +79.5 [+47.9, +112.5] after 240 pairs, without a fault on either side (run 53001232338, commit ad67821b). The judgement, over 8,000 pairs, says the most.
- **Submitted on 2026-12-31** on the owner's approval (submission 42164473), at an hour without freezes: 28 test games of this very file between 16:16 and 16:50 UTC, none of 1,275 answers late, the longest at 60.6 ms.
- **What gained,** each step over v055: a faster search and five plans for three (+34.9 [+27.7, +42.0]); networks trained on every generation of games, and short games that start from each other's plans and mend them (+46.8 [+41.6, +52.0], 8,000 pairs in two runs); less work done twice (+53.8 [+46.5, +61.3]); 58 ms a turn for 45 (+96.0 [+88.5, +103.6]). The nearest positions add +3.3 [-1.7, +8.2] to that, played directly.
- **The longer turn is worth less on CodinGame.** Its machines freeze, the arena's hardly do: of the time's +40, some +15 to +25 should be left there. CodinGame cuts an answer at 62 to 66 ms; ours leave at some 54.
- **What did not gain:** networks with a lower loss on new games (one lost 5 Elo, twice), 28 of the search's constants and 27 settings by phase, a deep network asked once a turn, shortcuts that ask fewer scores, candidates scored in batches, the small network without the large one (-66).
- **Known limit:** the tables of the cells' rows start with room for 16,384 and double when full, which takes 8 ms or more. The review counted at most 11,179 in a game, over 24 games. The next release should reserve more.
- **On method:** time is worth some 87 Elo a doubling. A loss on recorded games does not rank networks this close, games do.

## The goal

The owner, 2026-12-30: +80 Elo over v055 at a judgement of 8,000 pairs (ADR 0073), several improvements stacked, then the SPRT and the submission.

*Read below in order of time:* each section says what was known then.

## v055's games on CodinGame

171 games of its ranking (submission 42128525), judged by a faster build of its own search: 19% lost, large misses 5.5% (v054: 4.5%), foreseen large removals 4.1% (3.8%), 4 HQ threats not foreseen (2). By opponent, won and lost: zasmu 32–3, testing_llm 27–3, ArturBieniek 21–7, tarriel 17–11, Miek93 16–8, Yizhi1026 8–0.

## A faster search

40% more time for the whole turn was worth +42 Elo in E226, so speed is the surest gain left. A profile of v055 gave a third of the time to the networks and the correction, and another tenth to finding what changed since the last position.

- **Whole numbers up to the last layer:** the second layer's weights are multiples of 1/64 and the units' values of 1/128, so that SSE2 multiplies and adds eight at a time.
- **Cells read whole:** a network used to add a row of weights for each fact true of a cell (whose land, which unit, who reaches it). All of a cell's facts now make one number, its kind, and the row of a kind in a cell is made once, the first time the search meets it: a change costs one subtraction and one addition instead of three or four of each. The correction does the same.
- **Aligned rows,** so that SSE2 adds them straight from memory, and one reading of the cells for both networks.
- **The last search of the short games keeps time** (E226's known limit): its answers are tried in the other games only while the turn lasts.

By counts of instructions and misses (cachegrind, 4 positions): 1.22 times as fast as v055. By the Speed workflow (run 52832786708), before the last step: 600 tries take 0.826 [0.821, 0.828] of v055's time, or 1.21 times as fast.

**What gained nothing:** another order of the tries (3% at most), weights laid out by cell first, finding the changed cells without branches, starting from the nearest of several kept positions, leaving the correction out when the score is settled, and computing the reach of the units that move only.

## Settings that cost time, on the faster bot

Tried before without gain, they may pay now that a try costs less. 92,918 games between settings drawn at random, equal time (run 52835754072, branch `claude/ice-and-fire-e227-study`, commit 0d4beb2, seed 4448; ± 3.2 with two values, 3.9 with three):

| Setting | Bot | Tried | Elo over it |
|---|---|---|---|
| Plans that the short games compare | 3 | 4 | **+9.1** |
| Rounds of these games at most | 2 | 3 | -0.4 |
| Share of the turn for them, % | 32 | 38 | -3.0 |
| Margin of the small network's guesses within them, % | 100 | 65, 40 | -2.2, -1.0 |
| The same elsewhere | 100 | 65 | -1.2 |
| The correction left out within them | no | yes | **-17.9** |
| Replies that their searches remember | 20 | 10 | -2.7 |
| Time of the first search of a round, the opponent's, % of an even share | 100 | 150, 200 | **+5.3**, +3.4 |
| The same for ours | 100 | 150 | +1.3 |
| Parts of the formula left out after turn 8: the relief for units that can be killed; the units that are stuck; both, and the walls | none | each of the three | +5.8, +4.3, **+5.5** (± 4.5) |

A fourth plan gave -0.5 ± 3.8 in E226, at v055's speed. The first search of a side finds what the others start from, so more time there serves them all. What the formula says of killable and stuck units and of walls, the networks know after turn 8.

## Networks trained on v055's games foresee better and play worse

The trainings are `games/ice-and-fire/trainer/batches/e227-new.txt` (run 52835689240), on v055's games and those of the bot before it, and short ones made by hand: four from tau2, of 4,000 steps on four parts of the games without teachers, averaged weight by weight (*w*), then four more from that mean (*y*). `ice-and-fire-trainer judge`, new here, compares them on the 1.5 million positions of v055's games that no training learns from:

| Large network | Loss | Own entropy | Calibration error | Ranking | Close positions in the right order |
|---|---|---|---|---|---|
| tau2, the bot's | 0.4572 | 0.4477 | 1.31% | 0.8621 | 83.09% |
| y | 0.4525 | 0.4408 | 1.40% | 0.8652 | 83.46% |
| **g01**, tau2 trained on for 40,000 steps, two such averaged | **0.4500** | 0.4464 | 0.38% | 0.8665 | 83.53% |
| g3, from nothing | 0.4503 | 0.4506 | 0.67% | 0.8664 | 83.53% |
| *The searches' own scores* | *0.5064, rescaled* | | | *0.8717* | *84.78%* |

In games between settings drawn at random (runs 52849877631, 20,266 games, stopped early, and 52853832641, 31,316 games; seeds 4449 and 4450), against the bot's networks:

| Networks | Elo |
|---|---|
| w for the large one | -14.8 ± 8.3 |
| y | -25.9 ± 8.3, then -26.7 ± 7.8 |
| g01 | -22.6 ± 7.8 |
| g2, tau1 trained on, packed 4.1 points off instead of 1.5 to 2 | **-92.2 ± 8.0** |
| Small ones trained on in the same ways, three | +2.2 ± 8.4, -6.5 ± 6.8, -7.4 ± 6.7 |
| *The correction left out* | *-47.7 ± 5.5* |

- **Nearly every measure says better, the games say worse,** by 15 to 27 Elo. As before (E225, E226), but never by so much: no loss on recorded games ranks these networks.
- **The correction is not the cause.** It was trained beside tau2, so it might have been wrong beside another: without it the new networks lose as much (-26.6 for y, -22.1 for g01).
- **The trainings are at the end of what they can do.** From tau2 or from nothing, all stop at 0.450. On the games learnt from, g01 is at 0.4490: it learned nothing by heart, so more games of this kind would bring 0.001 at most.
- **Batch and rate hardly count.** 256 units from nothing, 6 million positions each: 0.4841 with 4,096 positions a step at rate 0.003, 0.4861 at 0.006; 1,024 a step, 0.4833 at 0.0015 and 0.4855 at 0.003; 512 a step at 0.0015, 0.4846. Noise is 8% of a step's gradient at first and 80 to 90% at the end.
- **What g2 lost says that rounding may cost.** It lost some 70 Elo more than g01, was 4.1 points off once packed instead of 2.0, and comes from tau1, which played 10 below tau2 in E225. Finer weights for the bot's own networks are played next.


## Five plans, and finer weights that bring nothing

Run 52857836593 (branch `claude/ice-and-fire-e227-study`, seed 4451): 82,543 games between settings drawn at random, equal time, each over the first value.

| Setting | Values | Elo |
|---|---|---|
| Plans that the short games compare | 4, 5 | **+4.7 ± 3.4** |
| Up to 12 plans while the time left gives each search 2.2 ms | no, yes | -0.5 ± 3.3 |
| The formula after turn 8 without the relief, the stuck units and the walls | no, yes | +3.0 ± 3.4 |
| Time of the first search of a round, % of an even share | 100, 250 | -0.3 ± 3.4 |
| Large network rounded to finer steps than 0.001 | bot's, two finer | -1.3, -2.6 (± 4.1) |
| Small network rounded to finer steps than 0.0015 | bot's, two finer | +2.5, +1.1 (± 4.8) |
| The small network trained on, for 40,000 steps | bot's, g5z | **-10.3 ± 4.8** |
| The correction trained again on v055's games, beside the bot's networks (run 52835692867) | bot's, two trainings | **-6.5, -14.2** (± 4.1) |

- **Rounding is not what holds the networks back**, so g2's loss came from its training, not from its packing.
- **Every training on v055's games has now lost,** the correction's too. The bot keeps its networks.
- **In the bot:** five plans, half as much again for the opponent's first answer, and the three parts left out of the formula after turn 8: 95,742 characters. Run 52865065790 plays it against v055, speed included.

**Next** (run 52864794868, seed 4452): 5, 6 or 8 plans; the best 2, 3 or 4 alone played on once the opponent has answered; a plan dropped 3 or 4 points below the best instead of 6; 40% of the turn for these games.

**That bot over v055: +34.9 [+27.7, +42.0]** (run 52865065790, commit 1462c9c, 4,000 pairs, no fault).

## Each network's search finds its own mistakes

A network that foresees better and plays worse must be wrong where the games are decided. The search asks for thousands of positions and plays towards those that the network likes: among them, those that it likes too much. v055's games hold the mistakes that tau2's search finds, not those that the search of a new network will.

*Measured:* the bot with g01 in the place of tau2 played games of its own, from the same starts as the bot with tau2 (six minutes each on the session's machine, four at a time; no network learnt from either). Loss of the result:

| Network | tau2's games (302,802 positions) | g01's games (271,173) |
|---|---|---|
| tau2 | 0.4570 | 0.4596 |
| g01 | 0.4494 | 0.4556 |
| g3, from nothing on the games that g01 learnt | 0.4492 | 0.4552 |
| **What g01 gains over tau2** | **0.0076** | **0.0040** |
| The same in turns 1 to 6 | 0.0078 | 0.0008 |

- **Half of the gain is gone in the games that g01's own search makes, and nearly all of it in the first turns.** g3, a network of its own but of the same games, loses as much.
- **The old games are missed too.** On a run of the generation that tau2 learnt from (51918889224, 50,998 positions), g01 is level with tau2 (0.4268 against 0.4274), y behind (0.4298), and tau2 puts close positions in order better than both (84.73%, 84.64%, 84.50%).
- *Not measured:* that this is what costs 22 Elo. Only games will say.

This is a known trap of learning from one's own play: the remedy is to keep the positions of every generation, those of the newest networks included, and to learn from all of them ([Ross and others, 2011](https://arxiv.org/abs/1011.0686), DAgger). The corrections say the same: the bot's learnt from three generations; one taught the newest games alone lost 21.4 ± 5.6 (E226), and those taught the three newest lost 6.5 and 14.2.

**Next:**
- *Six generations at once,* one part in three of each: four networks (run 52866787764, `trainer/batches/e227-mix.txt` on branch `claude/ice-and-fire-e227-mix`; one learns the three oldest alone, to compare), and three corrections beside the bot's networks (run 52868719671).
- *Then games of the bots with the new networks,* and trainings on those too.

## Five plans stand, and three old terms go

*Study 52864794868* (58,137 games, seed 4452; Elo ± 95% against the bot's value of each setting):

| Setting | Bot | Tried |
|---|---|---|
| Plans compared | 5 | 6: +2.6 ± 4.9; 8: -2.6 ± 4.9 |
| Plans kept once the opponent has answered | all | 4: +1.2 ± 5.7; 3: -2.2 ± 5.6; 2: -3.3 ± 5.6 |
| Points of win chance below the best at which a plan is given up | 6 | 4: -3.5 ± 4.9; 3: -3.0 ± 4.9 |
| The short games' part of the turn | 32% | 40%: -4.8 ± 4.0 |
| The opponent's first answer, even shares of a round | 1.5 | 1: -3.8 ± 4.0 |
| The three late terms left out in every turn, not only after turn 8 | no | +1.5 ± 4.0 |

- **More plans, or a harsher selection among them, bring nothing more.** Best of the pairs: 6 plans of which 4 are kept, +10.6 ± 10.6, one among 26, so not established.
- **The longer first answer holds on a second study.**
- **The three terms leave the bot** (movers that can be taken first, level-1 units with nothing to take, tower walls): they earned nothing in any turn, and the file is 1,027 characters shorter (94,715).

**Next:** searches of the short games that start from what their neighbours found: gains of the actions kept from one to the next, the best of all the answers known as the start, and mends of their best plan (study at commit ceb434f).

## Networks of every generation

Run 52866787764 (`trainer/batches/e227-mix.txt`, branch `claude/ice-and-fire-e227-mix`): 40,000 steps from the bot's networks on the six runs of games, 47 to 49 million positions each. **m01** is the mean of the two large ones, one third of the games each; **o3** learnt the three oldest runs alone; **s6** is the small one. Loss of the result, on games that none of them learnt from, but for two parts of an old run that m01 and o3 may have read in part:

| Network | Games of the retrained networks (71,672 positions, run 52871087443) | An old run (50,998, run 51918889224) | Close positions in the right order: new, old |
|---|---|---|---|
| tau2, the bot's large one | 0.4607 | 0.4274 | 82.6%, 84.7% |
| g01, v055's games and the run before | **0.4564** | 0.4268 | 82.6%, 84.6% |
| **m01** | **0.4569** | **0.4252** | 82.6%, 84.9% |
| o3 | 0.4590 | 0.4259 | 82.6%, 84.8% |
| o2, the bot's small one | 0.4656 | 0.4330 | 82.1%, 84.5% |
| s6 | 0.4638 | 0.4329 | 82.1%, 84.5% |

- **m01 gains on both sides,** where g01 gained on the new games alone. Aside, on the mix of all runs, the large ones reach 0.4582 and 0.4584, with a calibration error of 0.5% and the entropy of their own guesses at 0.439 for a loss of 0.437 to 0.440: they are as sure as they should be.
- **The size of the network is the limit, not the steps:** the noise is 90% of a step's gradient at the end, and the mean of two trainings takes 0.0002 off.

**Next:**
- *In games* (run 52877419240, seed 4453): m01, o3 and s6 in the places of the bot's, with four settings of the short games' searches.
- *Trained on:* the four networks go on for 40,000 steps with the retrained networks' own games added (run 52877337639, `trainer/batches/e227-mix2.txt`).

## The first retrained network that gains, and searches that start from their neighbours

*Study 52877419240* (68,442 games, seed 4453, bot of the section above; Elo ± 95% over the first value):

| Setting | Values | Elo |
|---|---|---|
| Large network | tau2, **m01**, o3 | **+4.5 ± 4.5**, -3.7 ± 4.5 |
| Small network | o2, s6 | +2.2 ± 3.7 |
| A search of the short games starts from the best there of all the answers that the round found, not from its nearest neighbour's | no, **yes** | **+5.1 ± 3.7** |
| Its best plan mended every second climb | never, **from the third on**, from the first on | **+4.9 ± 4.5**, -5.7 ± 4.5 |
| The gains of its actions kept from its neighbour's | no, yes | -1.2 ± 3.7 |
| What the replies' actions gained kept within a search, then from one to the next too | no, yes | -3.9, -7.0 (± 4.5) |

- **Trained on every generation, a network no longer loses:** g01 lost 22.6 ± 7.8, m01 gains 4.5 ± 4.5. o3, which saw the three oldest runs alone, gains nothing, so what m01 has of value is the new games, once the old ones hold it.
- **A plan is worth sharing between the short games' positions, the gains of single actions are not.** With both the start and the mends: +11.6 ± 6.4 over neither. Each effect was picked among several, so less is to be expected.
- **In the bot:** m01 and s6, the shared start, the mends in the short games. 94,817 characters. Not yet played against v055.

**Next** (run 52883376930, seed 4454): the shared start for our own turn, from the last turn's short games; the second best plan climbed on too; the replies known to each search put together; mends one climb in three; a beam in the short games' searches.

## A second round of trainings, and where the time goes

*Trained on, with the retrained networks' own games added* (run 52877337639, seven runs, one part in three of each): **n01** goes on from m01's two halves, **s6b** from s6. Loss on games that no network learnt from, played on the session's machine by the bots with tau2 and with g01 (three sets), and on a part of an old run:

| Network | tau2's games (302,802 positions) | g01's (271,173) | g01's, small network too (846,178) | Old run (613,818) |
|---|---|---|---|---|
| tau2 | 0.4570 | 0.4596 | 0.4584 | 0.4376 |
| m01 | 0.4518 | 0.4562 | 0.4546 | 0.4363 |
| **n01** | **0.4515** | **0.4557** | **0.4541** | **0.4362** |
| o2, small | 0.4614 | 0.4645 | | |
| s6, small | 0.4580 | 0.4623 | 0.4608 | 0.4434 |
| s6b, small | 0.4577 | 0.4619 | 0.4604 | 0.4432 |

The second round takes 0.0001 to 0.0005 off everywhere, and calibration errors go from 1.2% (tau2) to 0.8%. The limit of networks of this size is near.

*The corrections of every generation* (run 52868719671, 110 minutes, beside tau2 and o2): on their own positions kept aside, the loss goes from 0.4703 to 0.4625, 0.4567 to 0.4497, 0.4498 to 0.442 (up to turn 9: 0.4835 to 0.4791, 0.471 to 0.4656, 0.4646 to 0.4602). The last 50 minutes took 0.0004 to 0.0006 off.

*Time used:* over 130 games of the bot against itself on the session's machine, the turn's clock when the search ends, of 45 ms with 4 kept aside:

| Game turn | Main search ends at, ms | Short games end at, ms | Turns with over 5 ms left |
|---|---|---|---|
| 2 | 0.6 | 3.6 | 100% |
| 3 to 5 | 2.3 | 22.3 | 71% |
| 6 to 8 | 13.9 | 39.8 | 9% |
| 9 to 17 | 22 to 23 | 39.7 to 41.0 | 4 to 13% |
| 18 to 26 | 16 to 21 | 38.0 to 39.6 | 13 to 19% |
| 27 on | 11.4 | 35.5 | 40% |

- **The time left over is in the first five turns,** where both searches run out of ideas. Twelve plans compared there, not five, gained nothing (study 4451).
- **From turn 6 on, nothing is left to take:** the main search stops 4 ms before its own limit on average and the short games take the rest.

**Next** (run 52885500826, seed 4455): n01 and s6b against m01 and s6; the three corrections against the bot's.

*Averaged with a third training* (o3 trained on, last of run 52877337639), n01 does not improve: 0.4517, 0.4561, 0.4544 on the first three sets above, against 0.4515, 0.4557, 0.4541.

**Study 4454: no other way to share plans gains** (run 52883376930, commit 06658d95, 66,301 games, each setting against the bot's):

| Setting | Elo |
|---|---|
| A turn's search also starts from the best of our plans in last turn's short games (`root`) | -0.2 ± 3.7 |
| A search of the short games climbs on the second-best plan known too (`second`) | -6.2 ± 3.7 |
| It knows all the replies that these plans were made against (`union`) | -2.5 ± 3.7 |
| No mends in it; one climb in three, for one in two | -2.7, +1.4 ± 4.6 |
| Its third climb is a beam | -5.2 ± 3.7 |
| tau2 again, for m01 | -3.8 ± 3.7 |
| o2 again, for s6 | +2.1 ± 3.7 |

- **m01 holds:** +4.5 ± 4.5 in study 4453 and +3.8 ± 3.7 here, on other games.
- **s6 is not established:** +2.2 ± 3.7, then -2.1 ± 3.7. Its lower loss (0.003) brings nothing that games show.
- **Mends in the short games stay at one climb in two;** one in three does as well.

**Next:** run 52889192404 (seed 4456, commit f3d2d52c), how the scores are mixed now that the networks changed; run 52889097171, corrections trained beside n01 and s6b.

**The older games are kept.** The positions of runs 51782327350, 51918889224, 51932261716, 51991509635 and 52085991360 expire from 2027-01-01 on. Run 52886962526 (branch `claude/ice-and-fire-e227-copy`) holds a copy of all 136 files until 2027-01-30, in 18 parts that each mix the five runs. Its artifacts are named as a playouts run's, so a training reads them with `runs=52886962526`.

## A lower loss that loses games

**Study 4455** (run 52885500826, commit f7684da9, 59,987 games), against m01, s6 and the bot's correction:

| Setting | Elo |
|---|---|
| **n01, for m01** | **-5.8 ± 3.9** |
| s6b, for s6 | +0.7 ± 3.9 |
| The first, second, third correction of every generation | -2.7, +0.9, -0.2 ± 5.6 |

- **n01 loses, though its loss is lower on all four sets of games that no network learnt from** (by 0.0001 to 0.0005). Differences that small do not say which network plays better: only games rank them.
- **The corrections trained on every generation play as the bot's own,** which learnt from fewer games.
- **The networks stay m01 and s6, the correction the bot's.** A second round of training on the bot's own games brings nothing here.

**Next: the search's constants again, many at once.** Many were set for earlier, slower bots, and the short games' searches, far shorter than the turn's, use the same. A study draws each setting apart, so that a game says something of all of them: study 4457 has 28 settings and 54 values to try, 9 constants being set apart for the turn's search and for the short games'. With so many values some will look good by chance: the best are played again in a second study before they enter the bot.

## Screened again: +45 over v055

**The bot of commit fe88fd20** (m01 and s6, short games that start from each other's plans and mend them) plays v055 on new maps: **+44.9 [+37.7, +52.2], 4,000 pairs** (run 52893915010). The bot before these changes was at +34.9 [+27.7, +42.0] on other maps.

**Four games of the 8,000 were lost on time, none by v055.** All four on one machine, the fastest of seven, whose limits are the shortest in real time. The bot itself does not end later than it did:

- *In the screening,* 99.9% of its answers come within 31.1 ms on that machine and v055's within 31.4 ms, for a limit of 33 ms and 9 of tolerance; on the six other machines the two are within 0.7 ms of each other.
- *On the session's machine,* 23,476 turns with the new short games and 23,387 without: 99.9% end within 43.0 and 43.1 ms of 50; the latest at 50.0 and 64.1 ms.

So these look like stalls of the machine, which strike either bot. The judgement, twice as long, will say whether they come back.

**Study 4456: the scores are mixed as they should** (run 52889192404, commit f3d2d52c, 65,321 games):

| Setting (the bot's value) | Tried | Elo |
|---|---|---|
| Margin within which the small network is not trusted, in the short games (100%) | 70% | +3.3 ± 3.8 |
| The same in the turn's search (100%) | 70% | 0.0 ± 3.8 |
| What the correction counts (100%) | 70%, 130% | -3.5, -8.7 ± 4.6 |
| What the large network counts, the small one counting 1 (2) | 1.3, 3 | -0.8, +2.6 ± 4.6 |
| The formula's share up to turn 8 (80%) | 60%, 100% | +0.1, -2.0 ± 4.6 |
| **The formula's share after turn 8 (25%)** | **12%**, 38% | **-8.8**, -2.7 ± 4.6 |
| Credit for removed units (25%) | 10%, 40% | -5.2, -2.5 ± 4.6 |
| n01, for m01 | | -5.2 ± 3.8 |

- **n01 loses again:** -5.8 ± 3.9, then -5.2 ± 3.8.
- **The formula still tells what the networks do not:** half of it after turn 8 costs 9 points. Its nine terms were last weighed for v052, so study 4459 weighs each again, apart up to turn 8 and after.

**Corrections beside the newest networks** (run 52889097171, three trainings beside n01 and s6b, on every generation of games): the loss on their own positions kept aside goes from 0.4539 to 0.4480, 0.4470 to 0.4394 and 0.4525 to 0.4470. Not played: they were made for n01, which loses, and those made beside tau2 play as the bot's own.

## The search's constants are at their best

**Studies 4457 and 4458** (runs 52895556028 and 52897565927, commit 2ea5d567, 143,296 games), 28 settings drawn at once, each at the bot's value half the time. Elo over the bot's value, ± 3.1 (± 2.6 with an asterisk):

| Constant (the bot's value) | Tried | In the turn's search | In the short games |
|---|---|---|---|
| **Climbs of the opponent's a plan (2)** | 1, 3 | **-29.1**, -1.4 | **-38.4**, -4.9 |
| Cuts among its replies (2) | 1, 3; 0, 4 in the short games | +2.0, +1.0 | -2.6, +1.2 |
| Cuts it is offered at its first step (8) | 4, 12; 3, 12 | -4.6, -0.8 | +0.6, -1.1 |
| Cuts we are offered at our first step (14) | 8; 8, 4 | -1.9\* | -4.5, -4.4 |
| Cuts offered at the other steps (4) | 2, 6 | -1.9, -0.2 | 0.0, -1.8 |
| Margin of a plan left without replies of its own (15) | 8, 25; 5, 30 | -3.9, -2.2 | +1.2, **+3.5** |
| Margin of the replies left out (30) | 18, 50; 15, 60 | 0.0, +0.4 | -3.3, -1.9 |
| Partial plans that a beam keeps (2) | 1, 3 | **-8.6**, -0.8 | -0.2, +1.3 |
| Margin of a near tie (12) | 6, 20; 0, 20 | -3.2, -0.2 | -2.0, -1.7 |

| Constant (the bot's value) | Tried | Elo |
|---|---|---|
| Turn after which weak kinds of first action wait (6) | 3, never | **+3.5**, -5.7 |
| Gain below which our actions leave the last pass (none) | -60, -30 | **-6.0, -13.7** |
| The same for the opponent's (-40) | -20, -80 | +1.6, +0.5 |
| Points lost at which the climbs start over (3) | 1, 6 | +2.7, +3.0 |
| One climb in so many attacks the best plan (8) | 5, 12 | -0.7, -0.6 |
| Steps of an attack (3) | 2, 5 | +0.4, +1.0 |
| Climb that is a beam (third) | second, seventh | -1.4, -1.2 |
| One climb in so many is a mend (2) | 3 | **-7.2\*** |
| Where the climbs of a short game's search stop (75%) | 60%, 90% | -1.8, -2.1 |
| Time to mend the best plan in the short games (10%) | 5%, 16% | +1.4, -0.5 |

- **No constant holds anything large.** Of 54 values two are above 3 points with their interval above 0, +3.5 ± 3.1 each, and chance alone would give one or so. They play again before they enter the bot.
- **What the search cannot do without:** two climbs of the opponent's for each plan, in the short games above all; every one of our actions in a climb's last pass; mends every second climb; beams of two.

## The terms of the hand-made formula

**Studies 4459 and 4460** (runs 52898497661 and 52903778729, commit 6b027087, 113,196 games): each term of the formula that is added to the networks' score, left out or doubled, in the first eight turns, where the formula counts 80%, and after them, where it counts 25%. Elo over the term as it is, ± 3.5:

| Term | Turns 1 to 8: left out | doubled | After turn 8: left out | doubled |
|---|---:|---:|---:|---:|
| Gold | +2.9 | **-7.9** | **-6.2** | -0.1 |
| Income | +0.5 | **-13.8** | **-18.8** | **-8.9** |
| Cells | **-9.2** | +3.4 | **-6.1** | -2.0 |
| What the units cost | **-19.6** | -2.0 | -1.8 | **-11.0** |
| Pressure | **-18.0** | **-11.4** | **-9.0** | **-6.5** |
| Strong units | -2.2 | +1.0 | **-6.4** | **-5.3** |
| Threatened cells | -1.1 | +0.9 | **-4.6** | -2.3 |
| Goal | **-8.5** | **+4.0** | -1.4 | 0.0 |
| Level-3 units at the front | not tried | | -2.7 | -0.3 |

- **Early, gold and income bring nothing,** and cells and the goal may count for more. **Late, every term but the units' cost, the goal and the level-3 front earns its place.**
- A parabola through each term's three values puts the best shares, early, at 30% for gold, 50% for income, 200% for cells, 140% for the units' cost and 200% for the goal, and late at 65% for the units' cost; the others stay near 100%. Added up, the parabolas promise 15 Elo or so, which is too much: each picks the best of its own noise. The two formulas made of them play next as one setting (seed 4464, run 52911864239, commit 754e3ba0): *fitted,* and *without* the terms of no use (early gold, income, strong units and threatened cells; the late goal).

## What the packing loses

The networks are packed with the pairs of units that count most, their weights rounded. How far the packed network's score is then from the trained one's, on average, in points:

| Network | Pairs kept | Points off | Characters of both networks |
|---|---:|---:|---:|
| Large (m01) | **96** of 128, the bot's | 1.77 | 27,891 |
| | 104 | 1.18 | 28,760 |
| Small (s6) | **56** of 64, the bot's | 4.54 | 27,891 |
| | 64 | 3.97 | 28,591 |
| Small, of the second round (s6b) | 56 | 4.75 | not packed with m01 |
| | 64 | 2.72 | 28,528 |
| v055's small one, for comparison | 56 | 3.17 | |
| | 64 | 2.49 | |

The new small network loses more than v055's did, and there is room for 5,000 characters. On 40 positions at 1,400 tries (five runs of each, the median), 64 pairs take 3 to 4% more time, which is worth some 4 Elo at 87 a doubling; 104 pairs in the large network take about as long as 96 (+0.4%, within the noise).

## The short games judge with the same networks

**Study 4461** (run 52905680495, commit f9adbeff, 59,949 games): the turn's search picks the plan that its networks overrate most, so other networks in the short games, which do not share the error, might choose better. Elo over the bot, whose two searches ask the same networks:

| In the short games alone | Elo |
|---|---|
| n01 for the large network | **-4.7 ± 3.9** |
| s6b for the small one | -3.2 ± 3.9 |
| Another correction, made beside tau2 (the second, the first) | +3.0, **-5.5** (± 4.8) |

**Dropped:** n01 loses there as it does everywhere (-5.8 ± 3.9 in study 4455), and errors that differ make up for nothing.

## The terms hold each other in balance

**The two formulas made of each term's best share lose** (run 52911864239, seed 4464, 64,724 games): *fitted* **-18.8 ± 4.6**, *without* the terms of no use **-32.3 ± 4.6**, where the terms added up promised +15. A term's share is right or wrong by the others'. In the games of studies 4459 and 4460, early, the units' cost left out loses 13 Elo beside income as it is, 38 beside income doubled and 4 beside cells doubled (each ± 6 or so).

**A surface with the products of the terms** (a logistic fit of the shares, their squares and their products within each phase, 113,196 games) foretells the two losses it had not seen: -12.6 ± 7.8 and -35.5 ± 14.8. Its largest products, late: income with strong units (+18.0 ± 2.9), income with the units' cost (+12.2); early: cells with the units' cost (-11.2), income with the units' cost (+10.9).

What it promises must be read with care. Its best point found on half of the games, then valued on the other half (five random halves, both ways, seed 4464 included):

| Phase | Shares within | On its own half | On the other half |
|---|---|---:|---:|
| Early | 100 points of the bot's | +16.3 | +9.0 |
| | 50 points | +7.5 | **+6.2** |
| Late | 100 points | +16.4 | -5.0 |
| | 50 points | +6.2 | +1.4 |
| | 30 points | +3.9 | +2.5 |

- **Early there is something to take, some 6 Elo:** less of gold, income and cells, half as much again of strong units, threatened cells and the goal.
- **Late there is next to nothing,** and far from the bot's shares the surface is wrong.
- **In games they gain nothing.** Two early formulas (within 50 points, then 100) and two late ones (50, then 30), each phase its own setting, in studies 4467 to 4469 (runs 52920765888, 52923483333 and 52926547284, commits b7fc27f6 and a0afd5ec, 203,830 games): **-1.1 and -0.9 early, -1.2 and -0.3 late** (± 2.6). What half of the games said of the other half did not hold on new ones. The formula stays as it is.

## More of the opponent's climbs, more pairs: nothing

**Studies 4462 to 4464** (runs 52907004219, 52909194617 and 52911864239, commits f5d04cec, a2fc95c4 and 754e3ba0, 114,798 games):

| Setting | Tried | Elo |
|---|---|---|
| More of the opponent's climbs against a plan still the best after two, in the turn's search | one, two, a beam | -2.5, -0.4, **-9.0** (± 4.0) |
| The same in the short games | one, two, a beam | -1.2, **-6.3**, **-19.5** (± 4.0) |
| An attack's mends made by beams | yes | -2.4 ± 2.8 |
| Margin of a plan left without replies of its own, in the short games (15) | 30, 50 | +1.5, +2.6 (± 3.5) |
| Turn after which weak kinds of first action wait (6) | 3, 0 | -0.5, -2.0 (± 3.5) |
| Pairs of the large network (96) | 104 | +0.3 ± 3.0 |
| Small network, 64 pairs for 56 | s6, s6b | +2.0, +2.9 (± 3.6), before some 4 Elo for their time |

- **Two climbs of the opponent's are enough,** even for the plan about to be played.
- **The two values that stood out in the 28 settings do not hold:** `later` 3 had +3.5 and has -0.5; `s_skip` 30 had +3.5 and has +1.5.
- **What the packing loses costs no games.** All dropped.

## Six more large networks: m01 stays

Run 52913838535 (`trainer/batches/e227-mix3.txt`, branch `claude/ice-and-fire-e227-mix`): each 40,000 steps from tau2 on a third of every generation of games, the newest bot's own included. Three were trained as m01's halves were, one at twice the rate, one at half, one without teachers. On games that no network learnt from, they and their means cannot be told apart from m01: a loss of 0.4513 to 0.4520 against 0.4518 on tau2's games, 0.4557 to 0.4565 against 0.4562 on g01's.

**Studies 4468 and 4469** (runs 52923483333 and 52926547284, commit a0afd5ec, 142,128 games), Elo over m01, ± 6.3 in each, ± 4.4 together:

| Large network | 4468 | 4469 | Together |
|---|---:|---:|---:|
| Mean of the first three | -1.6 | -4.4 | -3.0 |
| Mean of these and of m01's halves | -5.3 | -2.8 | -4.1 |
| Mean of all eight | -3.1 | -3.0 | -3.1 |
| Twice the rate | -1.5 | -1.6 | -1.5 |
| Without teachers | -13.2 | -12.9 | **-13.0** |

- **None of the five is better, and the teachers matter:** the same training without them loses 13, though its loss on new games is within 0.0003 of m01's.
- **More trainings of this kind are not worth their machines:** m01 stays.

## The same bot again: +47 over 8,000 pairs

Nothing tried since the last screening is in the bot, whose code has not changed. It plays v055 on 4,000 more pairs, on new maps (run 52932222996, commit 659e9ba9): **+48.7 [+41.3, +56.1]**. With the first screening (+44.9), **some +46.8 [+41.6, +52.0] over 8,000 pairs**. The goal, +80, is out of that interval.

**No game lost on time,** against one for v055. The four of the first screening have not come back in as many games: 4 in 16,000 in all, for 1 of v055's.

*Where the campaign stands:* speed, five plans and a lighter formula brought +35, the networks of every generation and the short games' shared plans some 10 more. Since then, 28 constants of the search, the mix of the scores, the formula's terms, more replies, more pairs, other networks in the short games and six more large networks have brought nothing that a second study confirms.

## New ideas, after the owner's word to go on

The owner, 2026-12-31: do not release, keep going, think about improvements not tried yet. What the record says of where to look:

- The climbs miss little (E223): a turn better by 10 points exists in 3% of the turns. **What limits the bot is how it judges positions.**
- Networks that add up cells do not see shapes; deep ones do, and foresee results better with as many weights, but cost too much to be asked thousands of times a turn (E226).

**1. A deep network asked once a turn** (branch `claude/ice-and-fire-e226-conv`, `trainer/conv/map.py`). It reads the board at the start of a search, the *root*, and says for each cell what the units of the correction (`near`) count there. The positions that the search then asks about are some 15 cells away from it and cost next to nothing more. Nothing in the record is close to this: every network so far reads only the position it judges. The positions of the training games give the pairs, a position and the one a whole turn later. Compared in run 52943217169, all beside the bot's networks, 100 minutes each:

| Kind | What the deep network does |
|---|---|
| near | none: the bot's correction, trained on as the others are |
| bias | reads the root, says one thing for the whole board: what knowing the past brings, of no use to choose a plan |
| **map** | reads the root, says what each cell counts |
| leaf | reads the position itself: a bar, too slow to play |

with 32 or 48 channels and 4 or 6 layers; then 32 with light layers (each channel read apart, the same weight on the four sides), which would fit in the characters left.

**2. From the same root, a small network of its own for the turn** (*tab*): 8 units that read each cell alone, with weights written by the deep one.

**3. The large network given up for this.** It takes the most time of all and 18,400 characters (the small one 9,800). If the small one, helped by a deep one at the root, judges as well, the search goes faster and the deep one has some 23,000 characters, the free ones included: about 35,000 weights at the correction's three in two characters.

**4. Settings of their own for each phase of the game** (study 4470, run 52943690343, commit 1bbba086). All were weighed over whole games, where a gain early can hide a loss late. 27 of them, drawn apart for turns 1 to 6, 7 to 12 and after.

**The judge before any game:** the 26,460 plans of E226 (6,200 turns, each plan played out 4 or 8 times), found again from their seeds with the position they come from, which the old files lacked. Of the differences between the plans of a turn, today's bot tells:

| Score | Tells |
|---|---|
| Its networks, after the plan's worst reply | 13.6% ± 2.2 |
| The same with the correction | 13.8% ± 2.2 |
| The three scores of the short games | 22.7% ± 2.5 |
| These and the networks with the correction | 25.5% ± 2.6 |

## The deep network once a turn brings nothing

Run 52943217169 (branch `claude/ice-and-fire-e226-conv`, commit c7f89469, `trainer/conv/map1.txt`), and one training on the session's machine (commit afd91e87). What each adds to the bot's correction, in points of the differences between a turn's plans that are told, on the plans played out:

| Trained beside the bot's networks, 100 minutes | Weights of the deep part | Networks alone | With the three scores of the short games |
|---|---|---|---|
| **The correction alone, trained on** | none | **+0.8 ± 0.5** | +0.2 ± 0.3 |
| Deep, says one thing for the whole board (bias) | 10,192 | +1.0 ± 0.4 | +0.3 ± 0.3 |
| Deep, says what each cell counts (map) | 47,824 | +0.6 ± 0.4 | +0.1 ± 0.2 |
| The same, 48 channels and 6 layers | 144,752 | +0.7 ± 0.3 | +0.1 ± 0.2 |
| The same, 6 light layers | 13,616 | +0.7 ± 0.4 | +0.2 ± 0.2 |
| Deep, writes a small network for the turn (tab, 80 minutes) | 52,346 | +0.9 ± 0.4 | +0.2 ± 0.2 |
| Deep, reads the position itself (leaf), too slow to play | 47,824 | +0.7 ± 0.4 | +0.1 ± 0.2 |
| The same, 48 channels and 6 layers | 144,752 | +0.5 ± 0.4 | +0.1 ± 0.3 |
| The same, 6 light layers | 13,616 | +0.2 ± 0.5 | +0.0 ± 0.3 |

- **None does better than the correction trained on,** which costs the bot nothing. Even the ones that read the position itself, the bar, do not.
- **On held-out results too:** all end between 0.4727 and 0.4737, the correction alone at 0.4732.
- *What limits this reading:* the deep ones took 5,000 to 28,000 steps in that time, the correction 128,000. A training many times longer might part them; nothing here says that it would.
- **Ideas 1 to 3 are dropped, with no game played.** The small network without the large one tells 2.1 ± 0.6 points less, 0.6 ± 0.4 with the three scores, and no deep network makes that up. Whether the time it frees is worth more was not tried.

## What a turn costs today

32 games of the bot against itself on the session's machine, three at a time, 1,443 turns from turn 6 on: a turn rates some 5,800 plans and asks for 14,000 scores of positions. 8,400 are not known yet, and 34% of these are asked of the large network (39% in E225, for another pair of networks).

## Settings of their own for each phase: nothing

Study 4470 (run 52943690343, commit 1bbba086, 185,403 games): 27 settings, each drawn apart for turns 1 to 6, 7 to 12 and 13 on, ± 2.7 to 2.8 each. **None of the values tried gains.** The best of some 130 is +3.3 ± 2.8 (near ties up to 24 points for 12, from turn 13 on), which chance alone would do.

What loses says where each part of the search earns its time:

| Setting (the bot's value) | Turns 1 to 6 | 7 to 12 | 13 on |
|---|---|---|---|
| The opponent's climbs against a plan, in the short games: 1 (2) | **-25.8** | | |
| The same, in the turn's search: 1 (2) | -2.8 | **-22.5** | **-11.1** |
| Plans compared in depth: 3 (5) | +1.6 | **-8.4** | -4.8 |
| Rounds of the short games: 1 (2) | **-8.2** | -0.2 | |
| Time for the short games: 45% (32%) | -1.1 | -6.2 | -5.8 |
| The same: 22% | +0.6 | -4.4 | |
| A mend at every climb of the short games (one in two) | +1.9 | -5.9 | -4.4 |

## The second layer from sums and differences

A unit of the second layer and its twin weigh the first layer's units and their twins crosswise. Both thus follow from one pass over the sums of the twins and one over their differences, where the code made four passes. All 200 answers of the speed bank stay as they were, for 3.3% fewer instructions and some 7% less time (median of 12 pairs of runs; quartiles 9% less to 2% more, on a noisy machine). It takes 194 characters (95,028 in all).

*A trap:* the first version, right too, was 10% slower. The compiler took the products of the small network one at a time. Count the instructions after each change there.

## Fewer questions for the same tries

What 113,191 tries of 40 positions ask for, 2.2 scores each on average:

| Tries | Share of the tries | Scores asked by each | Share of all the scores |
|---|---|---|---|
| Refuted, one action more than a plan known | 57% | 1.1 | 28% |
| Passing, one action more than a plan known | 12% | 7.0 | 37% |
| Scored without such a plan (first positions, final scores, plans tried in other games) | 31% | 2.5 | 35% |

So a refuted try cannot cost much less, and a passing one can. Three ways, none exact, with the instructions they save at equal tries:

| Way | Saves |
|---|---|
| **lazy**: a passing try is scored first against the replies that were at most 10 points above the worst, and the best of its pass alone is checked against the others (34% of the winners of a pass were not its first passing try) | 3.3% |
| **leap**: a reply that was more than 80 points above the worst, or 40, is never asked (1.2% of them would have lowered the score, 2% at 40) | 2%, 4% |
| **early**: the small network is asked first with the reaches, the chains' costs and the formula of the last position after the same reply, and settles the score when it is far enough from the bounds: 1.5 times today's margin, or today's | 8%, 12% |
| All three | 10 to 17% |

*Looked at and left:* the correction left out once the large network has answered (it is needed nearly each time), a mend's first position scored from the plan it mends, beams that check their best alone, final scores that stop at the best known plan's: nothing or 0.2% each.

## What old code still costs

The owner asked whether old parts slow the bot. The file that ships holds no function that is never called: the bundler leaves out the analysis code. The weights are decoded once, in the first turn's 800 ms. Four parts did more work than they had to:

| Part | Change | Instructions |
|---|---|---|
| The reply that hurts a plan most, looked for before its answers and in the plans compared | It comes from the scores that the climb has just kept, where the code scored each reply again without bounds | -2.3% |
| The mean of the best plan's worst replies | Asked only when another plan is a near tie | -0.3% |
| The order of the replies | Kept in one list, where each score allocated its own | -0.2% |
| The clock | Read once every 8 tries | not counted here |

On the 200 positions of the speed bank at 400 tries, these take 3.1% fewer instructions together, and some 4% less time (median of 6 rounds at 1,000 tries; quartiles 3.2% to 4.3%; measured without the kept list). The second and the third leave all the answers as they were. The first changes 60 of 200: the scores kept are those of the search, some of them the small network's alone, so this is for games to judge.

The clock was read 6,700 times a turn (12 games, 310 turns), 28 ns each on this machine: 0.4% of the turn, now 2,100 times and 0.1%. What it costs on CodinGame is not known: there the system may answer more slowly. A turn may end 8 tries later, about 0.3 ms: the slowest answers of these 12 games went from 45.2 to 45.5 ms, for a limit of 63.

## Study 4471: no shortcut gains, time does

Run 52967026150 (branch `claude/ice-and-fire-e227-fast`, commit 50afa071, 174,916 games). **12% more time gains +15.8 ± 2.3**, which is some 87 a doubling. Nothing else does:

| Setting | Elo |
|---|---|
| lazy | +1.0 ± 2.3 |
| leap, at 80 and at 40 points | -0.6 ± 2.8, -0.0 ± 2.8 |
| early, at 1.5 times the margin and at the margin | **-32.6 ± 2.8, -48.5 ± 2.8** |
| Mends that begin with the last command | **-7.5 ± 2.3** |
| The scores of the turn before kept | -2.0 ± 2.3 |
| Plans that meet each other's replies first; rounds averaged; a mend only when the answers cost 15 points; a shorter second round; where a short game's climbs end | between -0.7 and +1.3 |

## When CodinGame cuts an answer

The owner asked for this to be understood, since time is what gains most. Probe games on CodinGame, and the clocks of our own ranking games:

- **The cut comes 62 to 66 ms after our clock starts,** not 50. Answers held back to 58 to 60 ms: 1,283 accepted, 5 cut, and in all five the machine had frozen. At 45 ms our answers leave after some 41.
- **What makes an answer late is a freeze of the machine:** 0.54 a second of more than 6 ms on average, very unevenly spread between games (6.9 times the variance of chance). After one of more than 8 ms, the later turns of the game freeze three times as often.
- **Noisy hours last.** The rank correlation of the freezes is 0.55 an hour later and 0.37 a day later. So 20 test games before a submission tell something, and it waits when two or more of them freeze (the owner, 2026-12-31).

| Freezes in those 20 games | Games lost to time in the next hour, at 45 ms | At 58 ms | What 58 ms would bring, both counted |
|---|---|---|---|
| None | 0.6% | 2.7% | +25 |
| One | 1.5% | 5.6% | +17 |
| Two or more | 1.4% | 8.6% | +4 |

The last column is an estimate, from the arena's worth of time and these rates.

## The longer turn in the arena

Run 52979524485, 4,000 pairs each over ice-and-fire-v055. The arena's machines hardly freeze, so it shows what the time is worth and not what CodinGame takes back.

| Bot | Elo [95%] | Late in 8,000 games |
|---|---|---|
| 77e21141, 45 ms | +53.8 [+46.5, +61.3] | 0 |
| 60 ms while the machine is calm, 50 after a freeze (4a5aa1a4) | +86.6 [+79.1, +94.2] | 28 |
| 58 ms (498d2b64) | +96.0 [+88.5, +103.6] | 16 |

**With the nearest positions too (74adab02): +87.9 [+82.6, +93.2]** over 8,000 pairs (run 52991633733), 22 answers late in 16,000 games. That is less than the 58 ms bot without them had, though the two intervals meet, so the two played each other (run 52993546379), 8,000 pairs a line:

| Bot | Elo over the 58 ms bot without the nearest positions |
|---|---|
| **With them (74adab02)** | **+3.3 [-1.7, +8.2]** |
| With them, a margin half as wide again on the gap of the nearest position (f157c141) | +2.3 [-2.6, +7.2] |

No gain is shown, and no loss of more than 2. **They stay:** they save time on CodinGame's processor, and cost nothing in games. The wider margin brings nothing.

**On CodinGame, 20 test games of 74adab02 against itself** (2026-12-31, 16:16 to 16:22 UTC): none late. Of 868 answers after the first turn, half took 54.4 ms or less, 99% 55.8 or less, the longest 60.6; 25.5 tries a millisecond. One freeze of some 5 ms: a calm hour, so this does not say how often a bad one costs a game.

## The settings again, with 42% more time: none changes

Study 4473 (run 52981818078, branch `claude/ice-and-fire-e227-long`, commit 22024e02, 126,321 games, ± 2.7 each). 22 settings that spend the time, each at its value or at a larger one: more plans compared, more rounds, more time for the short games, more climbs, wider beams, more replies kept, more cuts offered, and so on. The best are cuts offered to the opponent in the short games, 14 for 8 (+3.0), and 28 replies kept for 20 (+2.7): what the best of 22 does by chance. A third climb of the opponent's in the turn's search loses **6.7**, 42% of the time for the short games 3.8. The settings found at 45 ms serve at 58.

## CodinGame's processor

It is an Intel Haswell with 32 KB of code and 32 KB of data next to each core, then 256 KB. A lab bundle searches the same five positions there and times them, two settings taking turns in one game. The search there is flat: no part takes more than 11% of a try. A try runs 45 to 70 KB of code, more than fits, and changes some 20 cells for each score.

| Tried | A try takes, on CodinGame |
|---|---|
| Rows of the table read ahead | 3.5% ± 1.1 more |
| The numbers' weights multiplied in place of their 850 KB table | the same |
| The networks' code made compact | the same (6% more instructions) |
| The last kinds of each cell kept by cell | 4.4% ± 1.7 less, then 0.5% ± 1.3 more |
| Each network goes on from the nearest of its last positions, copied | 2.1% ± 0.7 less than the row above |

*A trap:* where the compiler puts the code moves such timings by some 3%, so a smaller effect needs another reason to be believed.

**The nearest position (7cd6e943).** Each network keeps the last six positions of each side to act and goes on from the nearest one, where it went on from the last after the same reply: some 12 cells change for 18 to 22. The gap between the large network and the small one comes from the nearest position that the large one scored, trusted by how many cells differ. At equal accuracy the large one is asked 12% less often (0.299 of the scores for 0.336, on 152,847 positions).

In all a try takes 4.7% ± 5.6 less on CodinGame (15 games, each with its own measure of the clock), and some 8% less on the session's machine. The answers change, so games judge it.

**Candidates scored in batches: dropped.** Eight at once against the reply that refuted the last plan, one step after the other for all, so that each step's code stays in place. A fifth fewer code misses, but 13% more instructions: a batch is scored against the bar of its start, so the large network is asked 26% more often.

**Rows made ahead in the first turn: not built.** New rows take 0.76 ms of a turn (2%), and at best half could be foreseen.

*Left:* the instructions of SSE4 and `popcnt`, which this processor has, would save some 5% of a try's modelled cycles. They need `unsafe`, which takes a decision record.

## The bot without its large network: 66 Elo less

The one thing left untried of the ideas above: the small network and the correction alone, and the time of the large one spent on more tries (6e0f4b4d). A try takes 20% fewer modelled cycles, a quarter more tries for the same time, worth some +27. It plays **-66.3 [-73.7, -59.0]** against 74adab02 (4,000 pairs, run 52997425852).

So at equal tries the large network is worth some 90 Elo, where it tells 2.1 points more of the differences between a turn's plans, 0.6 with the short games' scores. **A small gain by that measure can be a large one in games.** More of the same does not follow: three networks of 512 units at full precision brought 9 Elo (E224), 104 pairs of units for 96 nothing.

**The correction asked before the large network: not built.** On 143,978 positions of the search, at the same accuracy, the large one would be asked 11% less often and the correction 5% more, under 2% of a turn.

## Does the calibration still stand for the bot?

The owner asked whether measuring a machine once, at the start of its job, is enough, and whether the arena matches CodinGame. An evaluation measures a machine with a workload frozen on 2026-12-17 (ADR 0070), then scales the time of a turn.

**Once is enough on GitHub's runners.** Measured again and again during run 52976847906, their speed moved by under 2% after the start on most; one by 4%, Intel ones by up to 5%, the only EPYC 9V45 by 9%.

**The workload no longer stands for the bot.** On CodinGame, in 6 test games each, it ran at 31.6 units a millisecond (25.4 to 36.6; the evaluations count on 35) and today's bot made 25.7 tries a millisecond (23.2 to 27.5), v055 17.6 (16.2 to 20.2). A runner scaled by the workload gives the bot more tries a turn than CodinGame does:

| Runner's processor | Tries a turn, over CodinGame's |
|---|---|
| AMD EPYC 7763 | 1.41 |
| Intel Xeon 8573C | 1.23 |
| AMD EPYC 9V74 | 1.22 |
| Intel Xeon 8370C | 1.17 |
| Intel Xeon 6975P-C | 1.16 |
| AMD EPYC 9V45 | 0.92 |

- **It favours neither side much:** both bots of a game get the same machine and the same scale. The new bot is some 1.46 times as fast as v055 on CodinGame, some 1.3 on the runners, so the arena rather hides a part of its gain.
- **A part of the gap is CodinGame's own speed:** the workload ran at 31.6 there on this day, not at the 35 of 2026-12-17. Setting 31.6 alone would leave 1.27 on the EPYC 7763 and 0.83 on the 9V45.
- **Tries a millisecond in real games do not measure a machine.** v055's ranked games made 20.2, 28.1 and 36.3 (the lowest tenth, the median, the highest tenth), but on one machine, in the same 24 games, v055 made 18.8 to 49.3 and 74adab02 17.1 to 50.8: the positions decide. Only the same positions, searched with the same number of tries, compare machines.
- **One workload cannot stand for every bot:** at CodinGame's speed the EPYC 7763 would need a scale of 1.04 for today's bot and 0.93 for v055, where it gets 1.46.
- *What would mend it:* a new frozen workload made of the bot's own search, with a new speed measured on CodinGame. It changes ADR 0070, so it is for the owner to decide.

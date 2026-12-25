---
id: E223
date: 2026-12-25
pull_request: "#544"
parent: ice-and-fire-v051
hypothesis: "One large network, trained in full with a strong decay and asked only when a small one is not sure, beats `ice-and-fire-v051`'s mean of three small ones."
short: "A network of 512 units that tells the two flanks apart, asked only when a small one is not sure, beats `ice-and-fire-v051`"
change: "Networks of pairs of units, one of which sees the mirrored map: wb1 (256 units, taught) asked first, then q53 (512 units); the look-ahead spends its time on the leading plan; faster engine and cut finder; 13,680 characters less than v051."
release: ice-and-fire-v052
sprt: accepted
elo: +75.0 [+48.5, +102.4]
pairs: 320
full_time: +75.0 [+48.5, +102.4]
screening: "p3b +98.4 [+90.7, +106.3] over 4,000 pairs; then p3, the same answers, +93.9 [+88.5, +99.4] over 8,000 (judgement)"
decision: promoted
cg_rank: "Legend, 1st of 106 (1st of 958 overall), score 38.66, ranking ended 2026-12-25: submitted through the API on the owner's approval (submission 42106222, SHA-256 bcd48b974916cb4428f5c3acf960339c3a31926c51e9bca2f7ae6606e6dd3890); 126 of its 160 ranking games won"
---

## In short

- **The bot: p3.** wb1 (256 units, 88 of its 128 pairs) is asked first and settles most evaluations; q53 (512 units, all its 256 pairs) is asked for the others.
  How these were trained: `games/ice-and-fire/trainer/batches/e223-twins10.txt` (its second line, run 51782181774) and `e223-twins13.txt` (its third, run 51801075662). wb1 was taught by networks of an older format, which this
  trainer no longer reads. **q53 learned 20 million positions, not 42:** its batch also names a run of newer games, 51782327350, which the scratch trainer's script
  silently left out, as in every batch that names it.
- **What gained,** each over the bot before it: the networks of pairs taught by many others, a look-ahead that spends its time on the leading plan and starts from what it found nearby, and above all the large network, which took the bot from +62 to +98 over v051 (4,000 pairs each).
- **What was wrong until then:** "the networks have reached their limit" (below). Short trainings had hidden that size was the limit.
- **What did not gain:** more networks, more climbs, doubles, squared units, predicting the land, weighing the two networks differently.
- *Read below in order of time:* each section says what was known then.

## Networks with less error do not play better

Batch 20 of E222's trainings gave the networks with the least error so far, those that
continue an earlier one. Error on pairs of plans of one turn, two sets, lower is better
(`near.py`, turns 2 to 17):

| Network | Units | Continues | Error |
|---|---|---|---|
| n20_7 | 128 | n19_2 | 0.4573, 0.4578 |
| n20_2 | 64 | n18_2 | 0.4577, 0.4583 |
| n20_1 | 64 | n18_2 | 0.4581, 0.4586 |
| n19_4, in v051 | 128 | none | 0.4620, 0.4625 |

Three bots over v051, on GitHub (run 51750384972), no fault in 12,000 games:

| Variant | Elo over v051 [95%] | Pairs |
|---|---|---|
| c1: n20_7, n20_2 and n19_5 | -1.4 [-11.6, +8.8] | 2,000 |
| c2: n20_7, n20_2 and n20_1 | -1.7 [-12.3, +8.8] | 2,000 |
| c1l: c1 with the rare actions tried last | +8.7 [-1.7, +19.0] | 2,000 |

**Why.** Once averaged by three, the new networks are hardly better than v051's: 0.4565
and 0.4571 for c1's, 0.4563 and 0.4568 for c2's, 0.4581 and 0.4586 for v051's. Most of
what is left is the luck of the playouts (E222). So more games or trainings of this kind
are not worth their machines. Two that say the same:

- n25_0, n20_2 trained 27,500 steps more on the same games: 0.4582, 0.4583, no gain.
- n24_1, taught from the start by the mean of eight networks: 0.4619, 0.4626, worse than
  n20_2, which learned from games alone but continues n18_2.

## Rare actions tried last

`later` (E222, "Which actions the climbs try") was measured three times, against the
same bot without it: +5.6 [-8.7, +19.8] and +9.7 [-4.3, +23.8] on one machine, and c1l
less c1 here, +10.1 [-4.4, +24.6]: together +8.5 [+0.2, +16.7]. A fourth look, `fitl`
less `fit` below, gave -1.9 [-15, +11]. A fifth, `l51` over v051 itself (run 51753887083,
2,000 pairs): +10.9 [+1.0, +20.9]. The five together: +7.4 [+1.6, +13.1], a small gain, to
be stacked.

## Networks of twins

Until now a cell and its mirror over the map's diagonal through the HQs had the same
weight: E218 chose it for the size, and it was never compared. So the network could not
tell on which flank anything is, nor whether two things are on the same one.

Here units go by pairs with the same weights, one of which sees the mirrored map. The
second layer goes by pairs too (a weight for the same side, one for the other), and the
output of a position and of its mirror is the same by construction. 128 units take about
the room that 64 took (30,280 numbers against 29,955). Branch
`claude/ice-and-fire-e223-twins`; the bot gives the training's output on 92 positions
(a test). With three networks, a search of 600 tries takes 16% more instructions than
v051's, on 16 positions.

**In games** (run 51764155005, 2,000 pairs each, no fault), with the rare actions tried last:

| Variant | Networks | Elo over v051 [95%] | Characters |
|---|---|---|---|
| y0 | tw2 (256 units) | -36.8 [-47.2, -26.4] | 86,985 |
| y1 | tw2 and tw1 (128) | +0.7 [-9.8, +11.2] | 93,193 |
| y2 | tw2, tw1 and tb0 (128, trained for 8 minutes) | +3.3 [-7.1, +13.7] | 98,761 |

So twins that learned alone equal v051, one of whose networks was taught.

**Old networks, one alone** (run 51766480604, 2,000 pairs each), with the rare actions tried
last:

| Variant | Network (64 units) | Elo over v051 [95%] | Error |
|---|---|---|---|
| s24 | n24_1, taught by eight and by nothing else | -12.7 [-22.9, -2.5] | 0.4619, 0.4626 |
| s18 | n18_2, continues an earlier one | -15.5 [-25.9, -5.1] | 0.4585, 0.4587 |
| s19 | n19_5, taught by two and by the results | -24.7 [-35.1, -14.4] | 0.4595, 0.4601 |
| s20 | n20_2, continues n18_2 | -35.7 [-46.0, -25.5] | 0.4577, 0.4583 |

The order is nearly the reverse of the error's. One twin of 256 units alone (y0, -36.8) is no
better than these, so the design has not shown a gain by itself. Teaching by many networks
gives the best one, but n18_2 is level with it: no recipe stands out by more than the noise.

## A second layer that changes only where needed

Between two leaves that a network sees in turn, 45 cells of the bitboards change, but only
16 of the 256 units of the wide network and 12 of the 128 of the other: nearly all stay at
0 or 1, and only 3 to 6% are between. The second layer now changes with these alone, with
values so coarse (1/128, weights 1/1024) that its sums are exact, whatever the order (a
test). At 1,000 tries on 16 positions, the networks take 17% fewer instructions and the
search 6%; it tries about 5% more a millisecond, on a busy machine.

## Units that never change

On 12,000 positions, a third of the units of a twin network have one value everywhere, 0 or 1:
41 of the 128 pairs of tw2, 27 of the 64 of tw0. They bring nothing but a constant.

- **Left out:** the packer keeps the pairs whose values tell the most of the output and adds
  the means of the others to the weights of the number that is always 1. With 88 of the 128
  pairs, tw2's output moves by 1.72 points, against 1.64 by the rounding alone, and takes
  17,906 characters instead of 22,514; with 80, by 5.1 points. Two networks of 256 units then
  fit in the file.
- **Put to use:** trained for 8 minutes with 128 units, error 0.4611 and 0.4617 (tw0):

| Change of the training | Error | Pairs that never change |
|---|---|---|
| none (tw0) | 0.4611, 0.4617 | 27 of 64 |
| units out of range learn 5% of their slope | 0.4610, 0.4613 | 0 |
| the same, 30% | 0.4667, 0.4665 | 0 |
| weight decay 0.01 in place of 0.0001 | 0.4593, 0.4601 | 23 |

The leak uses all the units and gains nothing. A larger decay does better, for another reason
than the units.

## Taught networks and pruned pairs

Bots with the networks packed closer, the second layer changed only where needed, and only the
useful pairs of units kept (run 51774075635, 2,000 pairs each, no fault):

| Variant | Networks | Elo over v051 [95%] | Error | Characters |
|---|---|---|---|---|
| z2 | 256 taught, 256 | **+16.5 [+6.1, +26.9]** | 0.4556, 0.4557 | 92,282 |
| z3 | 256, 128, 128 | +11.3 [+0.7, +21.9] | 0.4551, 0.4551 | 96,442 |
| t5 | 256 taught, alone | +8.3 [-2.0, +18.7] | 0.4585, 0.4592 | 74,874 |
| z1 | 256, 256 | +1.0 [-9.2, +11.3] | 0.4541, 0.4540 | 96,122 |

The taught one learned the mean of ten networks and no results. Alone it is level with v051,
where a network of its size that learned from games lost 36.8; its search is about 5% faster,
which explains 2 or 3 of these points. The pair with the lowest error is the weakest of the
four. **So far, teaching a wide network is worth more than a lower error.**

**Taught by the results too** (run 51777384937, 2,000 pairs each, three timeouts of ours in
16,000 games). te0 and te3 learned the mean of eight networks and, beside it, the results
(`--beside 3`); t5's network and u2's first two learned from the teachers alone:

| Variant | Networks | Elo over v051 [95%] | Characters |
|---|---|---|---|
| u3 | te3, te0: 256 and 256, both with the results | **+32.2 [+21.6, +42.9]** | 94,330 |
| u0 | te0 alone | **+30.0 [+19.4, +40.5]** | 77,242 |
| u1 | tc5, te0: without, with | +19.7 [+9.3, +30.1] | 90,746 |
| u2 | tc5, tc4, te2: without, without, with 128 | +5.2 [-5.1, +15.5] | 90,490 |

Alone, te0 beats t5's network by 21.7 ± 14.7. The results are the main difference, not the
only one: the teachers are eight in place of ten, and the seeds differ. A second network
beside te0 adds little: +2.2 ± 15.0.

**Less of the hand-made evaluation** (idea 7; run 51780633752, 2,000 pairs each, no fault).
Until now it counts for 40%, and 80% up to turn 8:

| Networks | 40% | 20% | none |
|---|---|---|---|
| te0 | +30.0 [+19.4, +40.5] | +14.9 [+4.7, +25.2] | -19.5 [-30.0, -9.0] |
| te3, te0 | +32.2 [+21.6, +42.9] | **+41.4 [+30.7, +52.1]** | |
| te3 | +20.7 [+10.2, +31.2] | | |

Without it, one network loses 49.5 ± 14.9: the search still needs it, and idea 7 is dropped.
Between 20 and 40% the two pairs of bots disagree (-15.1 and +9.2, each ± 15), together -3
± 10: the best share is not known, and the +41.4 is the best of eight variants, so it may
flatter.

**The network with the least error, alone and beside te0** (run 51781553122, 2,000 pairs each, no
fault). tf6 has 256 units, the results and a weight decay of 0.01; both networks keep their 88
most useful pairs of units:

| Variant | Networks | Elo over v051 [95%] | Characters |
|---|---|---|---|
| x1 | te0, tf6 | **+51.3 [+40.8, +61.8]** | 91,130 |
| x0 | tf6 alone | **+32.2 [+21.8, +42.8]** | 75,194 |

The best so far. The second network is worth 19.1 ± 14.9 here, and tf6 alone no more than te0
alone, for an error 0.004 lower.

**Four changes of x1** (run 51785520279, 2,000 pairs each; one timeout for y2 and one for v051 against y0):

| Variant | Change of x1 | Elo over v051 [95%] |
|---|---|---|
| y3 | the opponent's replies without the old planner's turn | **+57.3 [+47.0, +67.7]** |
| y2 | tf6 asked before te0 | +51.3 [+41.0, +61.6] |
| y0 | a third network, th1, and coarser weights for all | +46.7 [+36.3, +57.1] |
| y1 | a hand-made share of 20% in place of 40% | +42.6 [+32.3, +53.0] |

None differs from x1 by more than the intervals allow. The old planner's turn is taken out: it brings
nothing that shows, and it is 4,350 characters. The third network was rounded more coarsely to fit.

**A larger weight decay** lowers the error much, in trainings of 27,500 steps:

| Weight decay | 0.0001 | 0.01 | 0.03 | 0.1 |
|---|---|---|---|---|
| 128 units | 0.4611, 0.4617 | 0.4593, 0.4601 | 0.4574, 0.4592 | 0.4576, 0.4582 |
| 256 units | 0.4589, 0.4596 | 0.4567, 0.4575 | 0.4555, 0.4555 | |

At 0.03 a short training equals a full one at 0.0001 (0.4562 and 0.4565 with 256 units).
Trained in full, 256 units at 0.01 (tf6) reach 0.4520, 0.4515, the least error of one network so
far (te0: 0.4554, 0.4558); 128 units at 0.01 0.4557, 0.4563. At 0.3 it is too much: 0.4617, 0.4620 with 128 units. 512 units trained as short, without
more decay, do no better than 256: 0.4592, 0.4587.

**A network for each phase** (idea 1), each going on from the same network for 27,500 steps,
against a control that went on with every turn. Error on the two sets, by turn:

| Turns | Specialist | Control |
|---|---|---|
| 5 to 6 | 0.5486, 0.5429 | 0.5502, 0.5445 |
| 7 to 8 | 0.5372, 0.5395 | 0.5414, 0.5431 |
| 9 to 11 | 0.4573, 0.4538 | 0.4575, 0.4533 |
| 12 to 17 | 0.2623, 0.2763 | 0.2627, 0.2762 |

A small gain early, none from turn 9 on. Not tried in games.

**A short training taught by the best networks** (27,500 steps, a quarter of a full training;
taught by tf6, th0, th1, te0 and te3 with a share of the results; run 51785099619). Error on the
two sets:

| Network | Starts from | Error | Before |
|---|---|---|---|
| wa0 | tf6 | 0.4521, 0.4519 | 0.4520, 0.4515 |
| wa1 | te0 | 0.4539, 0.4543 | 0.4554, 0.4558 |
| wa2 | nothing, decay 0.03 | 0.4556, 0.4555 | |

Going on from a good network changes it little. A new one gets in 22 minutes the error that te0
got in a full training of about 80: with good teachers a short training is enough to try ideas.

**Agreement with other networks does not foresee strength either.** How often a bot's networks
choose the same plan of three as the mean of seven others followed the strength of twelve
bots closely (correlation 0.90). On the four bots above, unseen, it failed: it foresaw -1
for u0, 18 for u1, 21 for u2 and 9 for u3. Only games tell.

## What limits the networks

Each network's loss on the results, on games it was trained on and on games kept aside, against
that of its twin of the same size trained on other games (all positions of one file of a run;
95% intervals over the searches):

| Units | On its games | On games aside | Overfit |
|---|---|---|---|
| 256 (tc0, tc1) | -0.0022, -0.0033 | +0.0019, 0.0000 | 0.0041 ± 0.0034, 0.0033 ± 0.0026 |
| 128 (tc2, tc3) | -0.0013, -0.0032 | -0.0002, -0.0026 | 0.0011 ± 0.0032, 0.0006 ± 0.0024 |

So 32 million positions are enough for 128 units, not for 256, whose overfit is about as large
as what they gain over 128. That would explain why a larger weight decay and the mean of two
networks both help. Wider networks need more games, or a stronger decay.

## Next ideas

Agreed with the owner on 2026-12-25:

1. **A network for each phase:** one for turns 1 to 8, one for the rest, each going on from the
   same network. Only one is asked, so it costs characters and no time.
2. **512 units, of which the useful ones are kept,** with and without a stronger decay.
3. **More games, played by the best new bot,** against the overfit of the wide networks.
4. **Games that start from CodinGame positions.** All the positions learnt so far come from the
   bot's games against itself. It may help the ranking without showing against v051. The
   playouts take such positions since (`--starts`), 43,239 of them, of turns 1 to 16, from games
   of the four strongest players; they skip the first turns, so the same machine writes about
   half as many positions again.
5. **Games at a quarter of the time as a first screening,** if they rank the bots of known
   strength as whole games do: the error on the results does not. Done, below: they do not.
6. **The timeouts on CodinGame.** Done, below: nothing to change in the bot.
7. **A search without the hand-made evaluation,** 9% of its instructions, once the networks
   can do without it.

## Games at a quarter of the time do not rank bots

Seven bots of known strength over v051, with a quarter of the time in both bots, on one
machine:

| Bot | Networks | Quarter of the time [95%] | Pairs | Whole time |
|---|---|---|---|---|
| s24 | 1 | +26.9 [+9.6, +44.4] | 750 | -12.7 |
| s19 | 1 | +20.9 [+3.6, +38.3] | 750 | -24.7 |
| s18 | 1 | +8.8 [-7.5, +25.1] | 750 | -15.5 |
| y1 | 2 | +6.3 [-14.5, +27.1] | 500 | +0.7 |
| s20 | 1 | +2.3 [-15.3, +19.9] | 750 | -35.7 |
| y2 | 3 | -6.9 [-28.0, +14.1] | 500 | +3.3 |
| y0 | 1 | -19.5 [-35.7, -3.4] | 750 | -36.8 |

The correlation is 0.19. Bots with one network, which search faster than v051 with its three,
gain the most from short turns, so a first screening this way would choose wrongly.

## Our timeouts on CodinGame

Every turn's time is in the games' logs: 6,204 games of v042 to v051, 131,933 turns after the
first. E222 counted from v044 on and found that the timeouts began with v048. They did not:

| | v042 | v043 | v044 | v045 | v046 | v047 | v048 | v049 | v050 | v051 |
|---|---|---|---|---|---|---|---|---|---|---|
| Ranking games | 174 | 160 | 160 | 165 | 756 | 136 | 160 | 160 | 160 | 160 |
| Lost by a timeout | 3 | 3 | 0 | 1 | 2 | 0 | 3 | 3 | 4 | 0 |
| Turns over 55 ms, in 10,000 | 26 | 3 | 0 | 3 | 7 | 4 | 14 | 18 | 17 | 0 |

- **The bot stops in time:** in every release 99% of the turns end within 45 ms. The others are
  held up by 10 to 45 ms, whatever the search did, and a tenth of the hours hold a third of them.
- **CodinGame forgives most of them:** of the turns whose time is known, 2 of 196 were lost
  between 48 and 60 ms, 6 of 41 between 60 and 70, all 7 above.
- **Stopping sooner would not pay.** All the timeouts together cost 0.9% of the ranking games,
  about 8 Elo. Of the 44 seen, 6 were within 10 ms of being forgiven and 27 left no time at all.
  5 ms less a turn would save a few of these and cost about 5 Elo.

## Packing the networks closer

A general coder packed the weights: bytes, each foreseen from the one a row before. A coder that knows the layout does better (`Writer` in the trainer's `pack.rs`, `Reader` in the bot's `net.rs`): it writes a number's count of binary digits, then the digits, and foresees the size from those of the row and of the column so far. For the same numbers, a network of 256 units with one of 128 takes 38,002 characters instead of 41,982 (-9.5%).

The rounding was also finer than needed: the error (`near2`, sets n0 and n40) stays 0.4589 and 0.4596 from a step of 0.0025 to one of 0.008, is 0.4589 and 0.4597 at 0.012, and 0.4592 and 0.4601 at 0.024. This part loses digits: only games can tell what it costs. With both, the two networks take 32,434 characters at 0.008 and 29,234 at 0.012, and a third of 128 units fits in the file: 98,761 characters.

A test of the bot also found that the sum of a unit of the network of 256 comes to 30,260 on its games, of the 32,767 that 16 bits hold, and 35,235 on other positions: past the end it would wrap and misjudge the position. The packer now gives such a unit larger steps.

## The games that v051 did not win

Of its 160 ranking games v051 lost 38, 37 of them to the four strongest. Read with v050's
against those four (157 games, 57 lost), every loss a captured HQ:

- Most lost games slip away: in 42 of 57 the score's largest fall, at turns 7 to 15, came
  at our own next search, not from a reply we had not seen.
- 52 cuts took 10 cells or more before the last strike. 17 of them, in 13 games, were
  worse than the search expected by 50 points or more. 7 of the 17 needed the moves that
  came first. Several others struck in two places at once, which the cut finder never
  tries: its chains of trainings always touch.
- On 22% of v051's turns 8 to 16 the look-ahead was skipped with 3 to 12 ms left: it needs
  about 12 ms, or does nothing.

## A look-ahead that fits the time left

With less than 12 ms left, `fit` compares fewer plans, two at least, in place of skipping
the deep step; `fitl` adds the rare actions tried last. No gain over v051 (run
51756759166, 2,000 pairs each): `fit` +1.4 [-7.3, +10.0], `fitl` -0.5 [-10.5, +9.5]; two
timeouts for `fit` and three for v051 in 8,000 games. Dropped.

## What more time is worth

v051 with another time for its whole turn, over v051 (run 51753887083, 2,000 pairs each,
no fault):

| Variant | Elo over v051 [95%] |
|---|---|
| half the time | -52.2 [-62.4, -42.0] |
| twice the time | +29.8 [+20.2, +39.4] |
| twice the time, and twice the caps on what a turn may try | +31.2 [+21.4, +41.0] |

So a search twice as fast is worth about 30, and the caps are not what holds it back.

## What more time for the look-ahead alone is worth

The deep step always run, with 100 or 400 ms more for it alone, over v051 (run
51755409839, 800 pairs each, no fault): **+10.4 [-4.9, +25.8]** and **+41.5 [+25.8,
+57.2]**. Not a bot to submit: a measure of what a faster search could bring.

## A last check against doubles

A double is a move or a training on the enemy's land or next to it, then the best cut from
there, touching it or not: what the search missed in several of the cuts above. `dbl`
checks the plan about to be played against the opponent's doubles, up to three plans a
turn; 8 of the 17 cuts are then foreseen. `strkl` also offers doubles to our own climbs.
Run 51759197918, over v051, 2,000 pairs each:

| Variant | Elo over v051 [95%] | Timeouts in 4,000 games |
|---|---|---|
| `dbl` | -7.6 [-16.1, +0.8] | 34 |
| `dbll`, with the rare actions tried last | -3.6 [-13.6, +6.3] | 38 |
| `strkl`, with doubles offered to us too | -2.6 [-12.5, +7.3] | 30 |

The timeouts, from cut searches with much gold to spend, cost about 3 Elo and do not
explain the rest. As in E064 and E167, one more threat makes the play more careful
without making it better. Dropped.

## The same bot in fewer characters

The owner asked for characters, to hold more networks. x1 goes from 91,130 characters to 78,418
with the same answers in 16 games of itself (702 turns at 400 tries a turn) and in 2 to 3% less time:

| Change | Characters |
|---|---|
| The game's text is trusted, not checked: words are read as they come | -4,024 |
| The weights are read as the digits that the characters are, not as bytes made of them | -953 |
| Switches off for good, with the code behind them (actions, evaluation, search), and what the engine, the chains and the cuts did twice | -7,366 |
| A shorter key for the cache of the cuts, no cache of the joints | -369 |

The bot no longer answers `WAIT` to a turn that does not read as a state; CodinGame never sent one.
Not worth their time: one key for all the caches (no character saved, 5.8 ± 2.1% slower) and ordered maps in place
of the hashed ones (-409 characters, 5.0 ± 3.0% slower).

What the parts still there do, over 335 turns of whole games against v051: the climbs end before
their time, at their cap or out of first actions, in 85% of the turns; the deep step then changes the
plan in 38% of all turns, and the choice between near ties in 29%.

Can those parts go? Each was taken out of the smaller bot and played against it (run 51788832827,
2,000 pairs each, a timeout on each side for a2):

| Variant | Taken out | Characters saved | Elo over the smaller bot [95%] |
|---|---|---|---|
| a0 | the deep step | 2,536 | **-18.6 [-28.8, -8.4]** |
| a1 | the deep step, with up to 400 climbs in place of 56 | 2,535 | **-25.2 [-35.6, -14.9]** |
| a2 | the choice between near ties | 887 | -6.4 [-16.0, +3.1] |
| a3 | four hand-made terms: stuck units, goal and band, level-3 front, killable movers | 1,305 | **-13.2 [-23.3, -3.1]** |

All stay: room is not what is short. The deep step is worth its time, and more climbs do not
replace it. The loss of the near ties is not established.

Then the old planner's turn went (y3, above): 78,504 characters with the networks asked one after the
other, 74,154 without it. Where they are:

| Part | Characters | Share |
|---|---|---|
| The two networks' weights | 29,731 | 40% |
| The search and its actions | 13,576 | 18% |
| The rules of the game: state, map, input, commands | 10,423 | 14% |
| The code that reads and runs the networks | 7,877 | 11% |
| Chains and cuts | 5,754 | 8% |
| The hand-made evaluation | 5,010 | 7% |
| The main loop and the clock, imports, header | 1,783 | 2% |

**What does not serve a game on CodinGame.** The analysis modes are not in the bundle: the bundler
drops them. What is left was measured by taking it out of the bundle of 78,504 characters:

| Left in the bundle | Characters | Who uses it |
|---|---|---|
| Rules of the leagues below Bronze | 408 | the engine's tests against the referee |
| `CG_FIXED_ITERS` and `CG_TIME_SCALE` | 367 | the arena, the release checks, the studio |
| Debug assertions | 296 | the tests; compiled to nothing in a release build |
| Counters of the search | 74 | the bot's tests |
| The line on the error output (climbs, tries, time) | 68 | reading a slow turn |
| Details of each cut (cost, cells, units) | 60 | the review tools and the tests |
| Attributes for clippy and rustfmt, a `Debug` | 58 | our tools |
| A teacher's longer time | 52 | experiments on time |

Without all of them but the two variables, the answers are the same over 8 games (362 turns), on one condition:
the league is also a constant in the keys of two caches, and without it the entries fall in other
slots. The bot then plays differently from turn 48 of the first game, since a rating kept in a
cache may be a bound. The 1,383 characters are left in: 25,846 are free, and time is what
limits a third and a fourth network.

## Three and four networks

The room gained was tried at once, against the smaller bot (te0 and tf6, 78,418 characters; run
51791087875, 2,000 pairs each). The networks are asked one after the other, and the bot stops
asking once the mean so far is out of the bounds by a margin; without that, a third and a fourth
cost 29% and 41% of the time.

| Variant | Networks | Time a try | Characters | Elo over the smaller bot [95%] |
|---|---|---|---|---|
| b0 | te0, th1, tf6 | +21% | 87,646 | +6.9 [-3.2, +17.1] |
| b1 | te0, th1, th0, tf6 | +30% | 99,536 | +4.6 [-5.9, +15.1] |
| c3 | te0, wb1, tf6 | not measured | 91,455 | +4.5 [-5.6, +14.7] |
| c0 | te0, tf6, with up to 112 climbs in place of 56 | same | 78,505 | -1.2 [-8.8, +6.4] |

None is established. A third network pays for its time and little more, and a fourth adds nothing
to it; more climbs do nothing. A better pair comes first: four of them, with the networks of batch 10
(`trainer/batches/e223-twins10.txt`), are played next.

The networks of batch 10 (run 51782181774), on the positions of the mean error's table: wb1 has a
loss of 0.4704, wb0 0.4715, wb2 0.4735, and **wb3, taught with `--beside 9`, 0.4692**, the least of any
single network (tf6: 0.4711). With tf6, wb3 is at 0.4684.

## Four pairs of the newest networks

Against y3 (the smaller bot without the old planner's turn in the opponent's replies, networks te0 and tf6; run
51793617046, 2,000 pairs each). The first network of each pair is one of batch 10's.

| Variant | Networks | Elo over y3 [95%] |
|---|---|---|
| **d0** | wb1, tf6 | **+13.7 [+3.6, +23.9]** |
| d3 | wb0, wb3 | +7.1 [-3.4, +17.6] |
| d2 | wb1, wb3 | +4.2 [-6.4, +14.7] |
| d1 | wb3, tf6 | +0.3 [-10.3, +11.0] |

The best of four, so its gain is flattered: d0 is played next against `ice-and-fire-v051` on fresh maps, 4,000 pairs. The
loss of a pair on recorded positions did not foretell the order (wb3 with tf6 has the least).

**d0 against the release** (run 51795215138, 4,000 pairs on fresh maps, no fault): **+62.7 [+55.1, +70.3]** over
`ice-and-fire-v051`, against +57.3 [+47.0, +67.7] for y3. The new pair is worth a few points, not fourteen.

## The new games

Batch 11 (run 51792761051) trains on games played by te0 and tf6's bot, half of them from CodinGame positions, beside the
old ones, with one control on the old games alone (55,000 steps each, the same teachers). On the positions of the mean
error's table they are level: xb1 (new and old games) 0.4531 and 0.4541, xb2 (the control) 0.4533 and 0.4537. The others:
xb0 0.4535 and 0.4538, xb3 (all 110,000 steps) 0.4533 and 0.4537, xb4 (from tf6, 27,500 steps) 0.4523 and 0.4527; tf6 is at
0.4520 and 0.4515. Four pairs against d0 (run 51797558804, 2,000 pairs each, no fault):

| Variant | Networks | Elo over d0 [95%] |
|---|---|---|
| f1 | xb1, tf6 | +5.2 [-5.1, +15.5] |
| f0 | xb0, tf6 | +4.3 [-6.1, +14.8] |
| f2 | the control xb2, tf6 | +3.0 [-7.3, +13.2] |
| f3 | wb1, xb1 | -2.4 [-13.0, +8.1] |

**Corrected on 2026-12-25:** xb0, xb1, xb3 and xb4 never read the new games. They were stored under a name that the scratch script did not ask for, and it did not say so; the
logs count 20 to 23 million positions, against 42 for the control. So this compares half of the old games with all of them, and half does as well. What the games of a better bot
teach is still unknown.

## How far the networks can still go

The mean of thirteen networks of the last batches has an error of 0.4509 and 0.4514 (n0 and n40; the best five alone 0.4504 and
0.4508), d0's two 0.4512 and 0.4512. The gap between one network and its pair, 0.0008, was worth some ten Elo. So more
networks, or longer training of this design on these games, can give a few points at most: what is missing for +80 must come
from the search.

**Two things still untried** (2026-12-25), while the search's variants play. *One network of 512 units, trained in full:* the
only long training of that size (55,000 steps, taught by 16 networks) had an error of 0.4532 and 0.4540, against 0.4520 and
0.4515 for tf6, of 256 units. Three full trainings differ in one thing at a time: the decay (0.1 or 0.03, since the size already
overfits) and the games (`e223-twins13.txt`). *Labels that take a share of the later turns:* a position learns its search's score,
which is biased, and its game's result, which is mostly luck. The scores of the next turns of the same playout lie between
the two (`--later`, `e223-twins14.txt`): shares of 0.4 and 0.7, with teachers and without, each beside a training that
differs in nothing else. E219 found no gain from it in short fits of its first network, at a share of 0.8.

| Labels (run 51802512785) | Without them | A share of 0.4 | A share of 0.7 |
|---|---|---|---|
| Taught, 55,000 steps | 0.4533, 0.4537 | 0.4532, 0.4531 | 0.4532, 0.4530 |
| Not taught, 27,500 steps | 0.4584, 0.4596 | 0.4589, 0.4592 | 0.4582, 0.4585 |

Error on n0 and n40. Nothing beyond the spread between two trainings of one kind (about 0.001). Dropped; not played.

## The look-ahead spends its time on the leading plan

The deep step gives the same time to every leaf: six plans, the two worst replies to each. A plan's value is its worst leaf, so once a
plan is below the best one its other leaf tells nothing. Now each plan has its worst reply searched, then the next leaf is
always the next worst reply to the plan that leads. And 400 ms more for the deep step were worth +41.5. Five variants
on d0:

| Variant | Plans | Leaves beside the first of each | A leaf starts from the plan of the nearest leaf before | Elo over d0, 2,000 pairs |
|---|---|---|---|---|
| h0 | 6 | 6 (the same time per leaf as before) | no | +2.6 [-7.2, +12.4] |
| h1 | 6 | 2 (half as much time again per leaf) | no | -2.8 [-12.5, +7.0] |
| h2 | 6 | 6 | yes | -4.2 [-14.0, +5.6] |
| h3 | 6 | 2 | yes | -3.0 [-12.8, +6.9] |
| h4 | 10 | 4 | no | -4.7 [-14.5, +5.1] |

None gains (run 51799535768, no fault of theirs): the order in which the leaves are searched, and how many there are, is not what
the deep step lacks.

## Where the machines' time goes

The 24 hours to 2026-12-25 14:00: 289 machine-hours, a heavy run always going but for 0.3 hours. Training took 43%, playing the
games to learn from 39%, screenings 17%; about 5% was in jobs that failed or were cancelled. Stopping a variant once its
interval is under zero would have saved 5% of the pairs of the 162 variants screened with 1,000 pairs or more, under +10 9%:
not worth a change of the workflow. Trainings of 27,500 steps with good teachers (22 minutes instead of 79) already cut the
largest part.

**Lost by lack of time.** The leaves of h0 on six recorded games, each searched again for 40 ms (from turn 4 on, 58 turns). A leaf
gets 1.5 to 2.7 ms. At turns 9 to 14 that is 5 climbs or so, and its value is far from the longer search's (spread 85 points,
against near ties of 7). The worst of it: a leaf that finds no answer to a threat on our HQ is worth -500,000, and in 15 of 212 leaves
the longer search found one. Such a false alarm rules a good plan out, or the search's own choice:

| Turns 9 and later | Turns seen | With a false alarm | On the search's choice |
|---|---|---|---|
| h0 | 22 | 6 | 3 |
| A leaf starts from the nearest one's plan | 29 | 10 | 4 |
| From its replies | 18 | 7 | 6 |
| From both | 22 | 6 | 3 |
| From both, and a lost leaf gets three times as much time again | 27 | 2 | 1 |
| That time alone | 26 | 4 | 1 |

Small numbers, and the turns differ from one line to the next, but only the time cures it. Four variants on d0, 6 plans each:

| Variant | More leaves | Starts from | A lost leaf gets | Elo over d0, 2,000 pairs |
|---|---|---|---|---|
| i0 | 6 | nothing | 3 times more | -0.7 [-10.3, +8.9] |
| i1 | 6 | the plan | 3 times more | +8.2 [-1.5, +17.9] |
| i2 | 6 | the plan and the replies | 3 times more | +9.2 [-0.5, +18.9] |
| i3 | 2 | the plan and the replies | twice more | +2.4 [-7.2, +12.0] |

Run 51800271498, no fault. Not established by itself: the best two of four, and h2 and h3, which start from the plan too, were
under zero. On new maps, 4,000 pairs each (run 51802704172): **i2 +9.1 [+2.2, +16.1]**, i1 +3.5 [-3.4, +10.4] (two timeouts of i1, one
of d0). i2 is the best bot so far.

**What the look-ahead chooses, and what it could.** i2 on 28 recorded games: after each look-ahead, the three worst leaves of each
candidate were searched for 25 ms each, and the lowest taken as the plan's true value (586 turns, values flattened over 300
points, intervals over games). The look-ahead's choice is worth +3.6 [+1.6, +6.1] points more than the search's own. The best
candidate by that long search is worth 7.7 [5.2, 10.1] more still, an upper bound since it picks among noisy values: nothing at
turns 1 to 4, 5.4 at 5 to 8, 12.0 at 9 to 14, 9.8 after. Choosing by a mean of the deep value and the plan's own score adds nothing at any
share of the deep value from 0.5 up (-0.1 to 0.0): not played.

It lacks time where it matters: it did not run in 28 of the 165 turns 9 to 14 and in 39 of the 244 after (always before), and
when it ran at turns 9 to 14 it had 18 ms at the median, under 2.9 in a tenth of the turns, against 33 at turns 5 to 8. Four variants of i2 against d0, 2,000 pairs each: 12 ms (j0) or 18 ms (j1) kept for it
in every turn, 36 climbs at most in place of 56 (j2), and 36 climbs with 12 ms kept (j3).

| Variant | Elo over d0, 2,000 pairs |
|---|---|
| j0 | -4.3 [-14.2, +5.5] |
| j1 | -13.2 [-23.1, -3.3] |
| j2 | +5.4 [-4.5, +15.3] |
| j3 | -4.5 [-14.5, +5.4] |

Run 51804461953, one timeout of j2, one of d0. All are under i2's +9.1: what the climbs lose is worth more than what the look-ahead gains. Dropped.

**Where d0's instructions go** (callgrind, one recorded game, 600 tries a turn): the networks 30%, the rules 23%, chains and
cuts 16%, the hand-made evaluation 7%, copies of positions 7%, the climbs and the actions 4%, the rest 13%. Networks twice as
fast would thus save 15% of the time, worth about 7 Elo by the figures above (30 for twice the speed).

**The same answers in less time.** On i2, from the profile above: the cut finder keeps two lands (who holds the cells, and those joined
to the HQ) and running totals in place of a whole state for each training tried, sorts indices, and has room for most searches from
the start; one cell is tested alone for who may enter it and for what its loss splits, not the whole board; the threat of a cut
stops at a cell whose neighbours are all joined again, and when what is left cannot beat the most found. The former cut finder
stays in the tests: both give the same cuts on random positions of four leagues. Whole games are the same at a fixed number of
tries (120 games, 5,494 turns, against i2). On six recorded games the thinking takes 7% less time at the least of 12 runs, 13% at
the median, on a noisy machine. Branch `claude/ice-and-fire-e223-deeper`, 79152a1ce, 73,605 characters.

## What a policy network could bring

The owner's idea (2026-12-25): a network that says which actions, or which turns, to try. i2 on 28 recorded games, each try of a
climb counted with the network's evaluations it took:

| Turns | Tries that became the best of their pass | Evaluations spent on the others | Of which on an action never seen before in the turn |
|---|---|---|---|
| 1 to 4 | 49% | 28% | 21% |
| 5 to 14 | 28% | 29% | 9% |
| 15 on | 15% | 42% | 10% |

A try that fails stops at the first bad reply, so the many failures cost little. A policy that only orders the tries could thus make the
search 1.4 times faster at the very best, some 15 Elo by the figures above (30 for twice the time). Sharing gains between searches
in its place failed before ([E103](E103-reply-reuse.md), [E177](E177-warm-start.md)): gains seen elsewhere mislead. The other use is
to propose whole turns that the climbs, which keep an action only when the score rises at once, do not reach. How much there is to find
is not known: 4 and 10 times the time measure it.

The examples exist: a playout's positions follow each other in the generator's files, half-turn by half-turn, so the turn played is the
difference of two in a row, some 34 million of them. They were chosen with about 150 tries, much weaker than the bot's own turns.

**Would it fit? On paper only (the owner's question).** Free: 26,395 characters. The two networks hold 82,432 weights in 26,826, so 5.2
bits a weight, 3.07 weights a character. A policy may pack less well: the fourth column takes 6.5 bits. Code: 4,000 characters, a guess.

| Design | Weights | Characters | At 6.5 bits | Left, code counted |
|---|---|---|---|---|
| A. A head on the value network's own units, 32 units | 6,383 | 2,080 | 2,600 | 20,320 |
| B. The 5x5 cells around the action, 32 units | 14,647 | 4,770 | 5,970 | 17,630 |
| C. B, and the value network's units as a summary of the board | 20,279 | 6,600 | 8,270 | 15,800 |
| C with 64 units | 40,343 | 13,130 | 16,440 | 9,270 |
| D. Three layers of 3x3 over the board, 32 channels | 34,639 | 11,270 | 14,120 | 11,120 |
| D with 48 channels | 65,775 | 21,410 | 26,810 | 990 |

B and C store the window's weights as the value network does, as sums of 8 products (a factor of the place in the window, a factor of
the bitboard and unit), and read two bitboards more: our units that can still move, and the cells already used. In memory the window's
table is about 80 KB, beside 2.5 MB for the value networks.

**The output.** One number for each cell and action (144 x 9) would take 42,768 weights, 13,900 characters. Shared by all cells, as the
window allows, 9 numbers take 297 weights, about 100 characters:

| Output of a window | Serves |
|---|---|
| Entered from each of its 4 sides | a move: this number at the cell entered, plus the next one at the cell left |
| Left by its unit | the same |
| Trained on | a training: the level is always the lowest that may enter |
| Tower; mine | a building |
| Start of a cut | a cut or a chain, with 5 weights for what the finder knows of it (cells, units, buildings, income, cost) |

One more number, from the summary of the board, ends the turn. A softmax runs over the actions the rules allow and that end; the action drawn is
played, the board read again, and so on: the state carries what was done before, no memory is needed. A teacher's turn has no order, so
all its actions still to play share the target equally, and the end is the target once none is left. A turn is drawn from these odds, and the next
ones from what is left, so that no two are the same. Independent odds for each cell, read once a turn, were set aside: with gold for
one training and two good cells, they say both or neither. A gain in points in place of odds would order the climbs' tries, but it is what the
climbs see already: it cannot favour an action that pays only with the next.

**Time**, from counts on 6 recorded games: a step of a climb offers 7 actions at turns 1 to 4, 13 at 5 to 8, 24 at 9 to 14 and 29 after, on
6, 10, 18 and 22 cells; a plan has 2 to 7 commands. C with 32 units then takes about 265,000 instructions to write a turn at turns 9 to 14,
the reading of the board at each step included; judging it takes 37,000 to 745,000 (1 to 20 replies). A climb takes 8 million. Ordering
every step of the climbs would take 4 to 5% of the turn. D costs about a million each time, so once a turn, not at every step.

To try first: C with 32 units. A sees a cell only through 176 numbers made for the whole board; D cannot read the board again after each
action, and the actions of a turn depend on each other (the gold, a chain that needs the cell before). What the 5x5 window misses is a cut
of 5 to 7 trainings: the cut finder keeps offering those. The same network, the sides swapped, can write the opponent's replies too.

**Is there something to find?** Two measures, before any training. *More time for all of the search:* k2 with 4 and 10 times its 45 ms (caps
of 2 and 4 times the climbs, replies and memory, 10 and 16 plans compared in depth), over k2 at its own time, 1,000 pairs each (run 51806548295, no fault):

| Time | Elo over k2 [95%] |
|---|---|
| 4 times | +32.1 [+17.9, +46.4] |
| 10 times | +23.7 [+9.2, +38.2] |

v051 gained as much from twice the time. Past that the search has found what it can find: a policy that copies it, even at 10 times the time, has
about 30 Elo to learn at most, and part of that only.

*Turns the climbs do not reach:* on 28 recorded games, every other turn, a beam kept the 40 best partial turns at each step, whatever
their score did before (4,400 tries a turn after turn 9), and its best turns, their replies searched too, were set against the climbs' choice (321 turns,
intervals over games):

| Turns | Same turn | The beam's better by our score | By 10 points or more | Gain by our score | Gain by a longer look | The look-ahead's gain by that look |
|---|---|---|---|---|---|---|
| 1 to 4 | 79% | 20% | 0% | +0.8 | +1.2 [+0.1, +2.3] | +0.4 [-1.0, +1.8] |
| 5 to 8 | 61% | 20% | 2% | +0.9 | +1.5 [-4.7, +9.1] | +1.8 [-7.5, +10.6] |
| 9 to 14 | 35% | 45% | 6% | +2.5 | -11.9 [-28.8, +0.7] | +6.9 [+1.3, +13.1] |
| 15 on | 17% | 38% | 3% | +2.0 | +7.6 [-0.7, +17.7] | +6.7 [+1.4, +14.6] |
| All | 40% | 33% | 3% | +1.7 [+1.1, +2.6] | +0.4 [-5.5, +6.6] | +4.8 [+1.8, +8.4] |

With 160 partial turns kept (14,000 tries a turn after turn 9) the same: 4% better by 10 points, +2.2 [+1.4, +3.1] by our score, -1.1 [-7.5, +5.4]
by the longer look. The longer look searches the three worst leaves for 20 ms each. So the climbs miss very little: a turn better by 10 points exists in 3% of
the turns, and what the beam adds by our score is not worth more by the longer look. **What limits the bot is how it judges the turns, not how it finds
them**, and a policy that proposes turns would hand them to the same judge. Not trained. It could still serve as a second judge, if taught by something
better than our search; nothing of that kind is at hand.

## The best bot against the release

k2 (i2's look-ahead, d0's networks, about 7% faster) over `ice-and-fire-v051`, 4,000 pairs, no fault (run 51808426925):
**+61.9 [+54.4, +69.5]**. d0 had +62.7 [+55.1, +70.3] on other maps, and i2 +9.1 [+2.2, +16.1] over d0. The three figures agree within chance, but
the +9 does not show against the release: put together, they place k2 near +65, some 15 Elo short of the goal of +80.
A gain over our own last variant is from now on not counted until it shows against the release (E209 found the same).

## Predicting the land beside the score

More speed with the same answers has little left: of the network's 11 numbers 2.5 change from one evaluation to the next, and keeping the others' share
would save some 2% of the time. The judgement is what limits the bot, and thirteen networks together are hardly better than two, so more
of the same training will not help it. *Tried now:* a second output, only while training (`--land SHARE`), predicts from the first layer how much of each
area of 3 by 3 cells the side to act wins or loses within 3 turns, read from the later positions of the same playout. The game's result
says little of a position (one bit, mostly luck); this says 16 things of it, of what the features should see. The network in the bot keeps its
size and its time. Batch 15 (`e223-twins15.txt`): shares 3 and 9, each beside the two controls of batch 14.

## Reports owed on the earlier releases

ADR 0073 asks for games against the releases before the one a campaign started from; they judge nothing. Against `ice-and-fire-v045`, 4,000 pairs each, no fault:
v047 +88.3 [+80.9, +95.8] (run 51809698307), v048 +139.4 [+131.8, +147.1] (run 51760524291). The difference, 51, is what v048 has over v047.

## What Ultimate Tic-Tac-Toe's networks suggest

The owner asked for other architectures from that game's work, and for more ideas like the land's prediction (2026-12-25; no release before +80).

| There | Its gain there | Here |
|---|---|---|
| Units squared after their clip (every network of its engine) | never measured alone | never tried; **batch 16 trains it** (`--squared true`), same size and time |
| One set of weights sees the position from each player's side | never measured alone | never tried: a unit learns "my level 2 next to its border" and the reverse apart; **next** |
| Positions that the search must reject are learnt too (E024) | +58.0 [+31.4, +85.3] | in the playouts already: starts are drawn from the positions that searches look at |
| The worst reply mixed with the mean (E020) | +74 and +78 in screening | near-tied plans go by the mean of their replies since E152 (+19.6) |
| Priors from the children's scores (E030) | +58.5 [+32.0, +85.6] | the order of the tries, worth some +15 at best (above) |
| An output for each phase (E029), a wider first layer (E025), the search's score as the label (E031) | none | none here either |

*Both sides, one set of weights:* each pair of units would see four boards, mine and the other's, each with its mirror image; every bitboard has its counterpart with the
sides exchanged. At the same time an evaluation, that is half the weights to learn and to store, each learnt from twice the examples. The networks of
256 units overfit by about what they gain over 128, so this should help where more games did not.

*More things to predict while training only,* if the land's prediction lowers the error: the cells the opponent takes in its next turn; gold and income a few
turns later; in how many turns an HQ falls. *Kept in the bot:* the score's likely error, to give the look-ahead's time to the plans it judges worst (not
to lower scores, which gained nothing in E222); a direct line from the bitboards to the score, which could take over the hand-made evaluation and its 9% of the time.

v050, v051 and k2 against `ice-and-fire-v049`, 4,000 pairs each on the same maps (run 51812394054; one timeout, of v051): v050 +76.4 [+68.9, +84.0], v051 +156.2
[+148.0, +164.6], **k2 +232.3 [+223.2, +241.6]**. So k2's gain over v051 shows against an older release too: 76 there.

## Networks of 512 units, trained in full

Batch 13 (run 51801075662, 110,000 steps, not taught). Error on pairs of plans, lower is better:

| Network | n0 | n40 |
|---|---|---|
| tf6, 256 units | 0.4520 | 0.4515 |
| wb1 and tf6, the bot's two | 0.4512 | 0.4512 |
| the mean of thirteen networks | 0.4509 | 0.4514 |
| **q52, 512 units, decay 0.03** | **0.4501** | **0.4500** |
| **q53, 512 units, decay 0.1, half of these games** | **0.4501** | **0.4511** |
| q51, 512 units, decay 0.1 | 0.4509 | 0.4502 |
| tf6 and q52 | 0.4495 | 0.4491 |
| q52 and q53 | 0.4487 | 0.4491 |
| q51, q52 and q53 | 0.4487 | 0.4487 |

One large network does better than thirteen smaller ones, so "how far the networks can still go" above was wrong: the size was the limit, once the decay is strong
enough and the training long enough. The short trainings of 512 units had hidden it (0.4592), and so had the one of 55,000 steps.

*In the bot:* a strong decay leaves small weights, which a step of 0.004 rounds too much (q52: 6 points off, q53: 12). With 0.002, q52 keeps 160 of its 256 pairs
of units at 5.1 points off, in 25,900 characters; q53 needs all of its pairs (5.9 points off, 24,900). tf6 is asked first and settles most evaluations, so that a try takes only some
10% longer with q52 and 20 to 27% with q53. Three bots of k2 are played over v051: p0 (q52 after tf6), p1 (q52 after wb1), p2 (q53 after tf6). Batch 17 trains
three more networks taught by these two, one of them of 256 units.

## Predicting the land did not help

Batch 15 (run 51810224596), error on n0 and n40:

| Training | Without | Share 3 | Share 9 |
|---|---|---|---|
| Taught, 55,000 steps | 0.4533, 0.4537 | 0.4544, 0.4546 | 0.4556, 0.4561 |
| Not taught, 27,500 steps | 0.4584, 0.4596 | 0.4587, 0.4598 | 0.4586, 0.4591 |

The larger its share, the worse the taught networks. A likely reading, not tested: the prediction takes units from the score, and a network of 256 units has none to spare (the size
is what limits them, above). Dropped, and with it the other things to predict (the opponent's cells, the gold later, the turns left), unless a larger network has room for them.

*Trained next:* batch 18, one set of weights for both sides (`--both true`): 256 units in full, to set against q52, which takes the same time and twice the weights; 256 units taught as
xb2; 128 and 256 units in a short training, against tw1.

## Bots with a network of 512 units

Over `ice-and-fire-v051`, 2,000 pairs each (run 51815545941; one timeout for p1 and one for v051 against it):

| Variant | Networks | Characters | Elo over v051 [95%] |
|---|---|---|---|
| **p1** | wb1, then q52 (160 pairs of units) | 85,543 | **+89.7 [+78.9, +100.6]** |
| p0 | tf6, then q52 (160 pairs) | 86,431 | +76.4 [+65.8, +87.2] |
| p2 | tf6, then q53 (all 256 pairs) | 85,393 | +72.2 [+61.4, +83.3] |

k2, with wb1 and tf6, had +61.9 [+54.4, +69.5]. p1 is the best of three, so its figure is flattered; it is played again on new maps, 4,000 pairs, with p3 (wb1, then q53).

*Two attempts to make the large network cheaper,* neither with a gain that shows on a busy machine: its sums in parts that fit the registers of SSE2 (the same answers in
1,298 turns; p1b, p3b), and its weights in 8 bits in place of 16, for a table half as large.

## Two bots above +80

On new maps, 4,000 pairs each over `ice-and-fire-v051` (run 51817659180; two timeouts of p3b):

| Variant | Networks | Characters | Elo over v051 [95%] |
|---|---|---|---|
| **p3b** | wb1, then q53 (all its 256 pairs) | 84,702 | **+98.4 [+90.7, +106.3]** |
| p1b | wb1, then q52 (160 pairs) | 85,741 | +83.4 [+75.8, +91.0] |

p2, with the same large network as p3b after tf6 in place of wb1, had +72.2 [+61.4, +83.3]: not explained. p3 is p3b without the sums in parts, with the same answers and in
the same time.

**Judged** over 8,000 pairs on maps of its own (ADR 0073, run 51821880646): p3 has **+93.9 [+88.5, +99.4]** over v051, no fault in 16,000 games. The goal was +80.
The SPRT accepts it at +75.0 [+48.5, +102.4] over 320 pairs, no fault (run 51824472171).

In p3, wb1's guess is within 11 points of the score nine times in ten, and within 16 nineteen times in twenty.

*How to weigh the two* (error on n0 and n40, wb1 and q52): half each 0.4499, 0.4502; a quarter for wb1 0.4496, 0.4497; q52 alone 0.4501, 0.4500. So the weights matter little.

*Three changes of p1b, against p1b itself* (run 51820169621, 2,000 pairs each, 5 timeouts in 12,000 games): none gains.

| Variant | Elo over p1b [95%] |
|---|---|
| r4: the large network asked less often (`SURE` 12) | -3.6 [-13.4, +6.1] |
| r1: a third for wb1, two for q52 | -8.0 [-18.1, +2.1] |
| r2: all of q52's 256 pairs, not 160 | -12.2 [-22.7, -1.7] |

r2 rounds q52 less but takes more time a try: the time costs more than the precision brings.

## Squared units gained nothing

Batch 16 (run 51814753690), error on n0 and n40:

| Training | Without | Squared |
|---|---|---|
| Taught, seeds 31 and 32 | 0.4533, 0.4537 | 0.4531, 0.4532 and 0.4535, 0.4538 |
| Not taught, 27,500 steps | 0.4584, 0.4596 | 0.4598, 0.4617 |

## One set of weights for both sides halves the weights

Batch 18 (run 51816388365), short trainings that are not taught, error on n0 and n40:

| Units | From one side | From both sides (twice the time a position) |
|---|---|---|
| 128 | 0.4611, 0.4617 | **0.4574, 0.4592** |
| 256 | 0.4584, 0.4596 | 0.4576, 0.4577 |

So 128 units that look at both sides judge as well as 256 that look at one, in the same time and with half the weights. The bot can read such networks (branch
`claude/ice-and-fire-e223-assembled`, constant `VIEWS`; a test gives the trainer's outputs). Not in the release: no such network is trained in full yet.

*In training:* the same in full and taught; 1,024 units (batch 19); a second layer of 32 pairs, and weights of 16 parts (batch 20), against 0.4555 and 0.4555.
The second layer of 32 pairs gives 0.4541 and 0.4560 (run 51819235677): no clear gain, for more time.

## Every setting again, around the large network

The search's settings were last tuned for networks four times smaller, with more tries a turn. As in E220, games in which each side draws every setting at random measure 32 of
them at once (branch `claude/ice-and-fire-e223-factors`, 32 parts of 19 minutes at CodinGame's time). For the release after this one.

## On CodinGame

1st of 106 in Legend with a score of 38.66, the highest of our releases; zasmu is 2nd with 37.14, testing_llm 3rd with 36.94. Of its 160 ranking games v052 won 126:

| Against | Won | Lost |
|---|---|---|
| FrancoisB | 30 | 0 |
| Yizhi1026 | 21 | 0 |
| testing_llm | 14 | 6 |
| Miek93 | 19 | 12 |
| zasmu | 13 | 16 |
| the 18 others | 29 | 0 |

One game is lost by a timeout. zasmu and Miek93 take 28 of the 34 losses.

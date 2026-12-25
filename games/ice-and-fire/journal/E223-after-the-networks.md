---
id: E223
date: 2026-12-25
pull_request: "none yet"
parent: ice-and-fire-v051
hypothesis: "Networks that continue earlier ones, or a search that tries last the actions rarely chosen first, beat `ice-and-fire-v051`."
short: "Networks with less error, or rare actions tried last, beat `ice-and-fire-v051`"
change: "Tried so far: other networks in v051's mean of three; actions that the climbs rarely choose first tried after the others."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
screening: "c1l +8.7 [-1.7, +19.0], c1 -1.4 [-11.6, +8.8], c2 -1.7 [-12.3, +8.8], 2,000 pairs each"
decision: pending
cg_rank: not reported
---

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

So twins that learned alone equal v051, one of whose networks was taught. Set beside E222's bots,
measured over v050 (+79.8 for v051), twins look some 20 Elo better than the older networks with as many
teachers: one alone -37 against about -67 (`w128`), two about 0 against about -22 (`t2`).
That goes through three measurements, and 7 of it is the rare actions.

## A second layer that changes only where needed

Between two leaves that a network sees in turn, 45 cells of the bitboards change, but only
16 of the 256 units of the wide network and 12 of the 128 of the other: nearly all stay at
0 or 1, and only 3 to 6% are between. The second layer now changes with these alone, with
values so coarse (1/128, weights 1/1024) that its sums are exact, whatever the order (a
test). At 1,000 tries on 16 positions, the networks take 17% fewer instructions and the
search 6%; it tries about 5% more a millisecond, on a busy machine.

That so few units are between also means that few learn from a position. Batch 5 lets the
others learn a share of their slope.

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

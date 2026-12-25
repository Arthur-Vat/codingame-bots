---
id: E222
date: 2026-12-24
pull_request: "#538"
parent: ice-and-fire-v050
hypothesis: "Networks fitted on `ice-and-fire-v050`'s own games, averaged with one another, beat `ice-and-fire-v050`."
short: "The mean of three networks, one of them wide and one taught by others, asked only when the first is not sure, beats `ice-and-fire-v050`"
change: "Three networks in place of one: n19_4 (128 units in its first layer), n19_5 (taught by the mean of two others) and n18_2, the wide one packed in larger steps; the first is asked alone, the others only when it is not sure; four turns played out in the first two turns; the hand-made share doubled up to turn 8, without the nine terms that earned nothing; scores remembered by plan and reply."
release: ice-and-fire-v051
sprt: accepted
elo: +78.0 [+47.1, +110.2]
pairs: 240
full_time: +78.0 [+47.1, +110.2]
screening: "+83.1 [+74.3, +92.0] over 3,000 pairs (m3r), then +79.8 [+74.4, +85.1] over 8,000"
decision: promoted
cg_rank: "Legend, 1st of 106 (1st of 958 overall), score 38.01, ranking ended 2026-12-25: submitted through the API on the owner's approval (submission 42101256, SHA-256 c5503e97e562719e64eb2f22ebfe103104b1834ddc56caf71bca06f157d8576e); 122 of its 160 ranking games won"
---

## Why

**The newest games gave the best network** in E221: fitted on v049's own playouts
alone, it gained 32 Elo over the one before. v050 is stronger and searches from
turn 1, so its games hold positions no network has learned from.

**A second opinion.** Adding the hand-made evaluation to the network's score makes
it predict results a little worse, yet wins games (E221: 40% is worth 16 Elo over
25%). A guess at why: the search plays the plan its evaluation overrates most, and
an independent evaluation corrects some of that. If so, the mean of two networks
should gain in games more than it does in prediction. A network takes about 12,300
characters, and v050 leaves 17,247.

## What is measured

- **Eight networks** on v050's own playouts (run 51674156736; trainings
  51684541850): from scratch, from an earlier network, wider, with more inputs,
  and with v049's games added.
- **Round 6** (run 51684584340), at the real limits, both sides drawing at random:
  one network, or the mean of two or three; 40, 90 or 140% of the hand-made
  evaluation; near ties within 7 or 13 points; 6 or 4 deep candidates.

## Round 6: two networks beat one

68,810 games, against one network, 40% of the hand-made evaluation, near ties
within 7 points and 6 deep candidates (`± ` is the 95% interval):

| Setting | Tried | Elo |
|---|---|---|
| Network | n17_3 alone | +1.5 ± 5.1 |
| | mean of n16_2 and n17_3 | **+21.8 ± 5.1** |
| | mean of n16_2, n16_1 and n17_3 | +12.7 ± 5.1 |
| Hand-made evaluation | 90% | +2.8 ± 4.5 |
| | 140% | -11.7 ± 4.5 |
| Near tie | 13 points | -1.4 ± 3.6 |
| Deep candidates | 4 | +2.6 ± 3.6 |

## Round 7: what to put around two networks

Run 51693083395, 64,201 games in the same way, each setting alone over v050's:

| Setting | v050 | Tried: Elo |
|---|---|---|
| **networks averaged** | n16_2 | **n16_2+n17_3 +37.3 ± 4.6**; n16_2+n16_1+n17_3 +32.3 ± 4.6 |
| hand-made evaluation | 40% | 0: -27.9 ± 4.6; 20%: -7.8 ± 4.6 |
| **turns played out in the first turns** | 0 | 1: +5.2 ± 5.3; 2: +5.9 ± 5.3; **4: +10.8 ± 5.3** |
| up to which turn | 2 | 4: -0.9 ± 4.6; 8: -3.8 ± 4.6 |
| candidates in those turns | 6 | 12: -4.4 ± 4.6; 24: -4.5 ± 4.6 |
| terms of the hand-made evaluation | all | without nine: +2.5 ± 4.6; six alone: -8.7 ± 4.6 |

- The mean of two gains more than in round 6 (+21.8 ± 5.1), in the other settings of
  that round. A third network that is weaker alone adds nothing.
- The hand-made evaluation is still worth its room beside two networks: without it
  they gain 8.0 ± 7.9 instead of 33.3.
- The nine terms that go: the towers, the standing threat, the debt, the shape, idle
  units, mines, level-1 units over the limit, the threats of cuts and of kills. They
  cost 4,200 characters.

A score lowered by the networks' disagreement, since the search picks what its
evaluation overrates, gains nothing (one machine, 5,748 games at 300 tries: -11.8 ±
15.4 with 40% of their distance to the mean taken off, +1.0 ± 15.4 with it added).

## The eight trainings, and the first bots

Run 51684541850, on v050's own playouts (run 51674156736) unless said, one change
each. The error is the cross-entropy of telling, of two plans for one turn, the one
whose playout wins, where the two end differently: 13,110 pairs of plans that the
search proposes with a network alone (A), 9,686 with 40% of the hand-made evaluation
(B). Lower is better; the differences have no interval, and games decide.

| Network | A | B | What it is |
|---|---|---|---|
| n16_2 | 0.4607 | 0.4612 | v050's |
| n17_3 | 0.4600 | 0.4607 | the other one so far |
| n18_0 | 0.4610 | 0.4616 | from scratch |
| n18_1 | 0.4594 | 0.4597 | goes on from n17_3 |
| **n18_2** | **0.4585** | **0.4587** | goes on from n17_3, on three runs' games |
| n18_3 | 0.4607 | 0.4600 | goes on from n16_2 |
| n18_4 | 0.4609 | 0.4611 | n18_0 with 96 units instead of 64 |
| n18_5 | 0.4622 | 0.4632 | n18_0 with eight more bitboards |
| n18_6 | 0.4634 | 0.4638 | n18_0 with the search's score weighing 1, not 0.2, beside 3 for the result |
| n18_7 | 0.4604 | 0.4615 | from scratch, on two runs' games |
| n16_2+n17_3 | 0.4588 | 0.4595 | round 7's mean |
| n16_2+n18_2 | 0.4581 | 0.4585 | |
| n16_2+n18_2+n18_7 | 0.4580 | 0.4587 | |
| hand-made evaluation | 0.5074 | 0.5086 | |

First screening, run 51703730713, 2,000 pairs each, both with four turns played out
in the first two turns and without the nine idle terms:

| Variant | Elo over v050 [95%] | Networks | Characters |
|---|---|---|---|
| t2 | +50.4 [+40.0, +60.9] | n16_2+n18_2 | 82,053 |
| t3 | +52.7 [+42.2, +63.3] | n16_2+n18_2+n18_7 | 93,381 |

The third network adds nothing that shows, for 11,300 characters.

## Round 8: which networks, and how far ahead

Run 51705814561, 43,978 games, around n16_2+n17_3 without the nine idle terms and with
four turns played out in the first two turns:

| Setting | Base | Tried: Elo |
|---|---|---|
| networks | n16_2+n17_3 | n16_2+n18_2 -3.6 ± 7.9; n16_2+n18_0 -8.2 ± 7.9; n16_2+n18_6 -11.5 ± 7.8; n18_0 alone -25.8 ± 7.8; n18_6 alone -34.4 ± 7.9 |
| hand-made evaluation | 40% | 70%: -2.7 ± 4.5 |
| the same up to turn 8 | as it is | half: -6.1 ± 5.6; double: +5.6 ± 5.6 |
| the same from turn 13 | as it is | none: -8.9 ± 5.6; double: -13.8 ± 5.6 |
| turns played out in the first turns | 4 | 8: -13.6 ± 5.6; 16: -20.6 ± 5.6 |

- **Relying more on the search's score does not help:** -6.0 ± 5.5 Elo for n18_6 over
  its twin n18_0 (-8.7 ± 7.9 alone, -3.3 ± 7.9 averaged with n16_2). The owner had tied two ideas to
  this answer (fewer but stronger games, a position labelled by several games): both
  are left aside.
- n18_2 had the lowest error of all, and its mean with n16_2 plays no better than that
  of n17_3: differences of 0.001 in that error say nothing of the games.

Making the two networks cheaper gave nothing: they take 28% of the bot's
instructions. Finding the changed cells once for both removes 3.2% of all of them, and
the second layer in whole numbers its branches, but neither changes the time of
a search on 60 positions of the speed bank (new over old 1.00 and 1.01, about ± 0.02
over 20 rounds in turn on a busy machine).

## Wide networks

Run 51701898019, on v050's own playouts, 128 units in the first layer instead of 64.
The error on the pairs of plans, as above:

| Network | n0 | n40 | What it is |
|---|---|---|---|
| n19_0 | 0.4616 | 0.4624 | 128 units, one run of playouts; its 64-unit twin n18_0 has 0.4610 and 0.4616 |
| n19_1 | 0.4599 | 0.4618 | 64 units, one run of playouts, another seed |
| n19_3 | 0.4613 | 0.4625 | 64 units, one run of playouts, a third seed |
| n19_4 | 0.4620 | 0.4625 | 128 units with one in five left out at random (the owner's idea), one run; its twin without is n19_0 |
| n19_5 | 0.4595 | 0.4601 | 64 units, one run of playouts, taught the mean of n16_2 and n17_3 beside the results; its untaught twin is n18_0, that mean has 0.4588 and 0.4595 |
| n19_2 | 0.4593 | 0.4604 | 128 units, two runs of playouts; its 64-unit twin n18_7 has 0.4604 and 0.4615 |
| n18_2+n19_2 | 0.4575 | 0.4582 | the lowest mean so far; n16_2+n18_2 has 0.4581 and 0.4585 |

In games, with the settings of t2 (run 51717723920, 1,000 pairs):

| Variant | Elo over v050 [95%] | Networks | Characters |
|---|---|---|---|
| w128 | +13.2 [-1.8, +28.3] | n19_2 alone | 84,742 |
| w128p | +58.7 [+48.2, +69.4] | n19_2+n18_2 (run 51719185844, 2,000 pairs) | 97,734 |

A network twice as wide alone is far from the mean of two of 64 units (t2, +50.4), at
about the same size in the file. Averaged with one of 64 units it gives the best
result so far, but not one that can be told from t2's.

**Room for a third network.** In w128p the network of 64 units ran as one of 128, half
of them silent. Each network at its own width plays the same games (12 games, the same
weights), with 3% fewer instructions and a file 1,500 characters smaller. Weights
packed in steps about three times as large cost the wide network nothing on a sample of positions
(loss 0.4326 against 0.4324) and save 6,900 characters. Variant `m3`, n19_2+n18_2+n19_1
in 99,111 characters: +55.2 [+46.7, +63.8] (run 51722270902, 3,000 pairs). A third
network adds nothing again.

**Units left out at random** (the owner's idea) in the training of a wide network, each
averaged with n18_2, each network at its own width, 2,000 pairs each (run 51724886817):

| Variant | Elo over v050 [95%] | Networks | Characters |
|---|---|---|---|
| dp | +67.9 [+57.2, +78.7] | n19_4 (one unit in five left out)+n18_2 | 92,263 |
| nodp | +64.7 [+54.1, +75.4] | n19_0 (none left out)+n18_2 | 90,535 |

Leaving units out makes no difference that shows (+3 ± 15). The three bots of one wide
and one normal network (w128p, dp, nodp) average +64.

The mean of four, five, six or eight networks has 0.4573 to 0.4576 (n0) and 0.4583 to
0.4586 (n40), no less than the best mean of two: averaging more has nothing left to give.

## A network taught by the mean of others

n19_5, of 64 units, learned the mean of n16_2 and n17_3 at every position, beside the
results of the games. Alone, with the settings of t2, it gives **+55.7 [+41.1, +70.5]**
over v050 (`taught`, run 51727723710, 1,000 pairs), as much as the mean of two networks
(t2, +50.4) at half its cost and in 70,277 characters. A network that learns alone, even
twice as wide, gives +13.2 (w128).

So the next networks learn the mean of eight (n16_2, n17_3, n18_2, n19_0, n19_1, n19_2,
n19_4, n19_5), which score each position once before the training rather than at each step
(`pre=1` of `train.py`, branch `claude/ice-and-fire-e222-teach`, `batch21.txt`).

## The other networks asked only when the first is not sure

The search only needs to know whether a plan is better than the best so far. After
each reply, the smaller network is asked first; when its score, corrected by the gap
between it and the mean at the last leaf of the same reply, is more than `SURE` points
out of the bounds, the others are not asked. A plan's score is exact but for the
replies left out that way, or, when it is well below the bound, the smaller network's
guess alone: of 15,066 final scores, 103 were above the exact worst, by 36
points at most (12 games). At 600 tries on 16 positions of the speed
bank, with n18_2 and n19_2 packed small (`m2`):

| `SURE` | Leaves where the wide network is spared | Instructions |
|---|---|---|
| none (`m2`) | 0% | 100% |
| 40, no correction | 50% | 90.5% |
| 30 | 57% | 93.8% |
| 20 | 63% | 90.4% |
| 10 | 72% | 88.1% |

The searches differ, so that the instructions compare only roughly. Corrected, the
guess is within 5 points of the mean half of the time and within 18 nine times in ten.
The gap and the scores kept are forgotten at each turn, so that an answer depends on
its position alone (a test holds that).

In games, 1,600 pairs each (run 51726853308):

| Variant | Elo over v050 [95%] | Networks | Asking always |
|---|---|---|---|
| gap10 | +60.1 [+48.3, +72.0] | n19_2+n18_2, `SURE` 10 | w128p +58.7 |
| gap20 | +59.9 [+47.9, +72.0] | n19_2+n18_2, `SURE` 20 | w128p +58.7 |
| m3g | +71.3 [+59.5, +83.3] | n19_2+n18_2+n19_1, `SURE` 20 | m3 +55.2 |

With three networks it gains 16 ± 15 Elo; with two, nothing that shows (1 ± 14). Two
more with three networks, n19_4+n18_2+n19_1, 2,500 pairs each (run 51729338329): `m3d`
+54.2 [+45.0, +63.5], and `m3h`, the same with twice the hand-made share up to turn 8,
+62.5 [+53.1, +72.1]. The +71.3 was partly luck: all these bots are near +60. The hand-made
share early gains 8 ± 13 here and 5.6 ± 5.6 in round 8, and is kept.

## Replies played again for a known score

At 6,000 tries on 16 positions, 74% of the scores the search asks for are known already:
it rates its earlier plans again against the same replies (95% known), and tries again
actions of the climbs before (44% to 69%). The score was remembered by position, so that
each reply was still played to find it. It is now remembered by the plan's end and the
reply (variant `rated`): 7.9% fewer instructions at 4,000 tries, and the same moves in 16
games with exact scores.

## The taught network with two others

Three networks asked lazily, the wide n19_4, the taught n19_5 and n18_2:

| Variant | Elo over v050 [95%] | Pairs | Run |
|---|---|---|---|
| m3t | +70.6 [+59.9, +81.5] | 2,000 | 51731690704 |
| m3r: m3t with the scores remembered by plan and reply, and the early share doubled | +83.1 [+74.3, +92.0] | 3,000 | 51733512352 |

**Judged** over 8,000 pairs on maps of its own (ADR 0073, run 51747162010), the bot of
`m3r` once ported gains **+79.8 [+74.4, +85.1]** over v050, with 1 timeout against 2.
The campaign's goal, +80, is within the interval. The SPRT accepts it at +78.0
[+47.1, +110.2] over 240 pairs, no fault (run 51749280923, the first on 4 machines).

The nine terms of the hand-made evaluation that earned nothing are now in `eval/whole.rs`,
for the analysis tools only.

## Which actions the climbs try

On 60 positions of the speed bank, at 5,000 tries: 68% of the tries are the opponent's, in
the climbs that look for its replies. 48% of those are actions the climb has not tried yet,
of which 3.6% are chosen. As the first action of a climb, some kinds nearly never are:

| New action of the opponent, turns 10 to 14 | Tries | Chosen first |
|---|---|---|
| Level 1 trained on neutral land | 30,153 | 0.03% |
| Level-1 unit moved to a cell of its own | 26,987 | 0.45% |
| Tower | 11,711 | 0.41% |
| Level-1 unit moved to neutral land | 13,864 | 6.7% |
| Level 1 on the other's land | 2,472 | 3.0% |

Tried after all others (variant `later`), with the confirming pass leaving out actions
whose last gain is below -40 (chosen 0.3% of the time), the opponent makes 32% fewer
tries. The time a climb takes falls less, by about 8%: most of it goes to rating each
better plan of ours against the 14 replies remembered. Leaving out the replies far from
the worst is no shortcut: with those more than 40 points above it left out, the worst
one is missed in 17% of the plans.

Played on one machine over the bot of `m3r`, 1,000 pairs each: `later` +5.6 [-8.7, +19.8],
then +9.7 [-4.3, +23.8] on other maps; `later3`, with a third search for the opponent's
replies in the time saved, +8.0 [-6.2, +22.2]. None shows a gain, so the release goes
without; a larger match will tell.

## What limits the network

- **Not the number of positions.** Run 51606075449 holds about 41 million, in 2.8
  million games, for 29,955 weights. n16_2's error is the same on 60,000 positions
  it was trained on (0.3583 ± 0.0048) as on 60,000 of games kept aside (0.3579 ±
  0.0108). In E221 the best of three networks saw this run alone, the worst six.
- **Mostly luck.** Of 418 pairs of playouts that start from one position and part
  on the next one, 34.4 ± 4.6% end differently; the mean of n16_2 and n17_3
  expects 35.5%. Pairs that part later end differently less often (29.0 to 29.6%,
  expected 41%), but they share part of their game, so they understate the luck.
- **One game says little of a plan.** Playouts of two plans of one turn end
  differently in 36% of 36,476 pairs, about as often as playouts of the same
  position. The network rates the winner higher in 71.7% of those.
- **Width was not settled.** E219 and E220 found wider networks within 0.003 of
  the others in error, and record no games of them. Averaging n16_2 with n17_3 lowers
  the error by about as little (0.4600 for n17_3 alone, 0.4588 for the mean) and
  gains 22 Elo. Batch 19 trains on the same games, to be compared in games: 128
  units, three seeds of 64, 128 units with a fifth of them left out at random at
  each step (dropout, a cheap way to average within one network), and 64 units
  taught by the mean of n16_2 and n17_3 as well as by the results, which could give
  the mean's strength for the room of one network.

## The first turns are hardly searched

Median over v050's 160 ranking games on CodinGame (submission 42098421):

| Turn | Time used | Plans tried |
|---|---|---|
| 1 | 4 ms of 800 | 23 |
| 2 | 3 ms of 45 | 37 |
| 3 | 9 ms of 45 | 44 |
| 4 | 18 ms of 45 | 129 |

The search forces each first action once, finds no new reply, and stops. v049's
planned opening hid it. Round 7 gives that time to whole turns played out by both
sides after the deep step's leaves, and to more candidates. In v049, from turn 4
on, playing turns out found nothing (E221: -2.1 ± 3.4). A first look on one
machine (4,666 games) shows no gain either: -16.9, -18.0 and -11.4 ± 20 for 1, 2
and 4 turns.

## A new first on CodinGame

On 2026-12-25 `testing_llm`, unseen on the evening before, is first (37.46), v050
second (36.72), zasmu third (35.53), Yizhi1026 fourth (34.52). Our ranking games
against them, won of played (submissions 42094365 and 42098421):

| Release | testing_llm | zasmu | Yizhi1026 | The others |
|---|---|---|---|---|
| v049 | 11 of 24 | 14 of 26 | 11 of 17 | 99 of 110 |
| v050 | 12 of 22 | 12 of 18 | 7 of 12 | 100 of 108 |

It is not a copy of v046 to v050, asked by the owner since the repository is public.
Share of a player's turns where it plays exactly the move a release's search picks
(`codingame-judge`, 300 tries, 54 to 354 turns a cell):

| Player | Search | Turns 5-6 | Turns 7-8 | Turns 9-10 |
|---|---|---|---|---|
| v049 | its own | 62% | 51% | 44% |
| v050 | its own | 47% | 42% | 46% |
| v049 | v050's | 27% | 19% | 22% |
| testing_llm | v050's | 27% | 21% | 8% |
| testing_llm | v046's to v049's | 20 to 29% | 4 to 13% | 3 to 10% |
| zasmu | v050's | 18% | 3% | 7% |
| Yizhi1026 | v050's | 19% | 10% | 2% |

It sends a number with each move, which looks like its own score. At turns 5 to 7
that number follows v050's score of the same move loosely (rank correlation 0.44
[0.30, 0.58], 135 moves), v049's hardly (0.06 [-0.13, 0.25]); our v049 and v050
follow each other at 0.72 [0.61, 0.80]. Its first turns are not ours either. This
does not tell whether it took ideas from here.

The 23 lost games against it part where the others do: level at turn 8 (27 cells
against 31, 28 against 30 in the games won), 37 against 44 at turn 12; 16 are
settled by a cut of many cells (median turn 16), 2 by our HQ, 1 by debt. So
nothing here calls for an answer to this player alone.

## Our timeouts on CodinGame

v050 lost 4 of its 160 ranking games by its own timeout. v048 and v049 lost 3
each, v044 and v047 none; opponents timed out 3 times in those 800 games. In
one of the four, on turn 4, the search had done its usual 121 tries, which take
18 ms, and 75 ms had passed: the process was held up. In another, on turn 9, 85 ms
had passed. The other two left no trace. So a shorter search would not have saved
the first. Why it began with v048 is not known.

## Left by E221's review

To try here, since each changes the bot: the deep step checks the clock before it
rates the candidates' replies, not after; the network's cache holds a place for
each of the 20 replies remembered. The rule that only plans whose replies were
searched reach the deep step needs a test.

## Left by E222's review

- The wide network's sums reached 20,385 of the 32,767 that 16 bits hold (40 pairs
  against v050 at 400 tries): enough room, but not a proven bound, and the bot's test
  only sees quiet positions. A check for each new network, on positions of the search.
- Start-up takes 14 ms, against 5 for v050; the first turn has 800.

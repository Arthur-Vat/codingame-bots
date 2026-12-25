---
id: E221
date: 2026-12-24
pull_request: "#532"
parent: ice-and-fire-v049
hypothesis: "`ice-and-fire-v049` leaves much of its turn unused, most of all at turns 4 to 7, just before its games against the best players are decided: spending that time on more plans, or on deeper checks of the best ones, beats it."
short: "Fresh games of the newest bot for the network, and the search from the first turn, beat `ice-and-fire-v049`; the time it leaves unused gave little"
change: "The network's weights (n16_2: v049's own games alone), packed in steps half as large; the search from the first turn, in place of the planned opening, which leaves the bot; 20 replies remembered, not 12; 6 candidates in the deep step, not 3, only among plans whose replies were searched."
release: ice-and-fire-v050
sprt: accepted
elo: +90.3 [+57.8, +124.4]
pairs: 240
full_time: +90.3 [+57.8, +124.4]
screening: "+83.2 [+73.2, +93.4] over 2,400 pairs (n16-t1), then +80.2 [+74.8, +85.7] over 8,000"
decision: promoted
cg_rank: "Legend, 2nd of 106 (2nd of 958 overall), score 36.72 (leader 37.46), ranking ended 2026-12-25: submitted through the API on the owner's approval (submission 42098421, SHA-256 a8436ea0e4394b78475f0269bc03e0be9a56ab0dd798e54f10e1ac066c3058aa); 131 of its 160 ranking games won, 12 of 22 against testing_llm"
---

## Why

**Time is left over.** Of the 45 ms the bot allows itself, v049's main search
ends after about 5 at turns 4 to 7, and after 21 to 25 later. The rest goes to
the deep step, which compares 3 plans on their 2 worst replies each. It changes
the move in 28 to 49% of turns, so what it is given to compare matters.

**That is where the games are lost.** In v049's ranking games on CodinGame
(submission 42094365), the 50 against zasmu and Yizhi1026, means of ours /
theirs once both sides have played the turn:

| Turn | 26 won: cells | 24 lost: cells |
|---|---|---|
| 6 | 16 / 16 | 16 / 16 |
| 9 | 30 / 28 | 28 / 30 |
| 12 | 39 / 33 | 34 / 39 |
| 15 | 47 / 34 | 34 / 47 |

Level at turn 6, apart from turn 9 on. The table shows when the games part, not
why: it sorts them by their result.

How the 35 lost games were settled (`codingame-moments`): 16 by a cut of many
cells (median turn 16.5), 13 by a chain of trainings that reaches our HQ (median
turn 23, paid from 152 gold saved, against 8 of ours), 2 by debt, 4 by no single
moment. 3 of the 35 were lost by our own timeouts.

**Its score sees the result late.** In the same 50 games, how often the
search's score of a won game is above that of a lost one: 70% at turn 7 (17 won
and 17 lost games compared), 75% at 8, 85% at 9, 92% at 12. Replies it did not
foresee do not explain the losses: 21% of the games with a large miss were lost,
23% of those without (`codingame-surprise`, 160 games).

**Looking further has paid before.** In December, on v042, whole searches 2 to 3
turns ahead at turns 7 to 10 gained much when their time was not bounded (+92
and +162 over 200 pairs against itself). Cheap rollouts did not.

## The flaw of v049, fixed first

The deep step could choose a plan whose replies the search had skipped (E220,
"A flaw left in"). It now considers only plans whose replies were searched.

## What is measured

Run 51608524136: games at real time, not at a set number of tries as in E220,
since the question is what to do with time. Both sides draw at random, among
others:

- more plans once the main search has run out of first moves: the 6 best, each
  less one command (or two in a row), climbed on from there;
- the chosen plan tested against harder replies, up to 4 times, the choice made
  again after each;
- the deep step's candidates (2 to 12), replies (1 to 5), and the time given to
  each of its searches;
- when the main search must stop;
- a share, 0 to 200%, for each term of the hand-made evaluation;
- four networks;
- a turn 0.7 and 1.4 times as long, to know what time itself is worth.

Run 51619396748, the same kind of games: whole turns played out by both sides
after each leaf of the deep step (0, 1 or 2 of them, in all turns or up to turn
10), and four newer networks.

## More of the same finds nothing

Run 51608524136, 203,931 games. Each setting's effect against v049's value,
averaged over the draws of all the others, with its 95% interval:

| Setting | v049 | Tried | Elo |
|---|---|---|---|
| Length of the turn | 100% | 140% | +18.3 ± 2.6 |
| | | 70% | -28.3 ± 2.6 |
| More plans from the 6 best, one command less | none | one | -3.8 ± 2.6 |
| | | two in a row | -6.6 ± 2.6 |
| The chosen plan against harder replies | never | up to 1, 2, 4 times | +1.4, +2.4, +1.9 ± 3.0 |
| Deep step: candidates | 3 | 6 | +6.2 ± 3.0 |
| | | 12 | +3.1 ± 3.0 |
| | | 2 | -9.1 ± 3.0 |
| Deep step: replies | 2 | 3 | -2.6 ± 3.0 |
| | | 5 | -7.9 ± 3.0 |
| Main search stops at | 93% | 80%, 65%, 50% | -2.0, -6.6, -19.1 ± 3.0 |
| Replies remembered | 12 | 20 | +6.7 ± 2.1 |
| Term `cells` of the hand-made evaluation | 100% | 200% | +8.7 ± 2.6 |
| Term `shape` | 100% | none | +6.3 ± 2.6 |

**Time is worth little to this search:** 40% more of it gives 18 Elo, so a use
of the time left over must find what the search cannot, not more of the same.
More plans of the same kind lose, and harder replies are not shown to gain.

The four gains of 6 to 9 are to be tried together. They may not add up, and the
two on the hand-made evaluation were measured while its other terms were drawn
too. Two more terms gain less (`goal` at 200% +3.8, `stuck` at 200% +2.7,
± 2.6): with 79 levels measured, about 4 leave their interval by chance. The
others change nothing or lose, and none of the three other networks beats v049's
(-9.3, +0.9 and -4.2 ± 3.0).

## The four together, and a better network

Screening 51636057337, 1,600 pairs each over v049: the four gains do not add up.

| Variant | Elo over ice-and-fire-v049 [95%] |
|---|---|
| search: 20 replies remembered, 6 deep candidates | +8.3 [-3.0, +19.5] |
| terms: `cells` at 200%, no `shape` | +1.1 [-10.2, +12.4] |
| all four | +1.1 [-10.3, +12.5] |

Run 51619396748, 115,525 games (its last job failed, the games are all there):

| Setting | v049 | Tried | Elo |
|---|---|---|---|
| Network | k4 | n14_2 | +17.2 ± 4.5 |
| | | n14_3, n15_1, n15_3 | -1.4, -7.9, -0.8 ± 4.5 |
| Share of the hand-made evaluation | 40% | 60% | +10.1 ± 2.8 |
| Whole turns played out after a deep leaf | none | one | -2.1 ± 3.4 |
| | | two | -5.7 ± 3.4 |
| Deep step: candidates | 3 | 2, 5, 8 | -4.3, +1.3, -5.3 ± 4.0 |
| Deep step: replies | 2 | 1, 3 | -3.9, +4.8 ± 3.5 |

- **Playing turns out finds nothing**, though theory put it first: one more turn
  by both sides costs 5% of the time and tells the search no more.
- **Why n14_2 gains is not known.** It was the first network kept as the running
  mean of its training's last steps, but the steps shrink to nothing at the end,
  so that mean is close to the last step. n14_3, on the same games for half the
  steps, gains nothing, and all of them predict the results as well.
- **The two gains are one.** With n14_2 a share of 40% or 60% gives +19.5 and
  +19.6 ± 6.3: the larger share helps only the networks fitted beside it.
- Three replies gained here and lost 2.6 in the run before: not kept.

## The better network, alone and with the search's settings

Screening 51639235410, 2,400 pairs each over v049, no faults:

| Variant | Elo over ice-and-fire-v049 [95%] |
|---|---|
| net: n14_2 alone | +20.6 [+11.4, +29.7] |
| **net-search: n14_2, 20 replies remembered, 6 deep candidates** | **+37.6 [+28.5, +46.9]** |

The search's two settings add 17 to this network, where they added 8.3 [-3.0,
+19.5] to v049's: the two do not differ for sure. `net-search` is the base of what follows.

## Fresh games, and the search from an earlier turn

Four more networks (run 51625343411), each trained 110,000 steps, and the
settings around `net-search`, in 128,115 games at the real limits (run
51662974239):

| Setting | net-search | Tried | Elo |
|---|---|---|---|
| Network | n14_2 | n16_2: v049's own games alone (run 51606075449) | **+32.2 ± 4.6** |
| | | n16_1: the last three runs of games | +25.0 ± 4.6 |
| | | n16_0: the last five | +21.7 ± 4.6 |
| | | n16_3: the last five, fitted beside half of the hand-made evaluation | -8.5 ± 4.6 |
| | | n14_0: n14_2's recipe with another seed | +0.5 ± 4.6 |
| Search from turn | 4 | 3, 2 | +1.1, **+19.6** ± 3.3 |
| Share of the hand-made evaluation | 40% | 25%, 60% | -16.4, +1.1 ± 3.3 |
| Replies remembered | 20 | 12, 32 | -3.4, -2.2 ± 3.3 |
| Deep step: candidates | 6 | 3, 10 | -3.9, -9.5 ± 3.3 |

- **The newest bot's games alone gave the best network,** though they are the
  fewest: +7.2 over the last three runs, +10.5 over the last five. One training
  each, so the order of the mixes is not settled.
- n16_2 and the search from turn 2 together: +54.3 ± 8.0.
- The other settings stay as they are.
- On one machine, 7,028 games with n16_2: the search from turn 1, with no
  planned opening left, +19 ± 12 over turn 2.

Screening 51671952161, 2,400 pairs each over v049, no faults, all with n16_2,
20 replies remembered and 6 deep candidates:

| Variant | Elo over ice-and-fire-v049 [95%] |
|---|---|
| n16-t2: the search from turn 2 | +63.8 [+54.2, +73.6] |
| **n16-t1: the search from turn 1, on its 800 ms** | **+83.2 [+73.2, +93.4]** |
| n16-t1-h70: the same, 70% of the hand-made evaluation | +79.7 [+69.7, +89.8] |

**The bot to judge is n16-t1 without its planned opening,** which no longer
played: 82,753 characters in place of 95,216. Against itself from 4 seeds, at 500
tries a turn, it gives the same answers as n16-t1 in all 8 games.

**Judged** over 8,000 pairs on maps of its own (ADR 0073, run 51682855188):
**+80.2 [+74.8, +85.7]** over v049, no fault in 16,000 games. The goal was +80.
The SPRT accepts it at +90.3 [+57.8, +124.4] over 240 pairs (run 51685507010).

**Open: the share of the hand-made evaluation.** On one machine, 11,340 games
from turn 1 on (seed 60602): 65% is +14.5 ± 11.0 over 40%, and 90% +19.0 ± 11.0,
where the screening above shows nothing at 70%. In 12,553 more (seed 60603): 90%
+17.4 ± 12.1, 140% +4.0 ± 12.1, 200% -14.0 ± 12.1. A larger round is to settle it.
4 deep candidates in place of 6 may gain a little (+6.5 ± 9.0, then +10.1 ± 8.5).
A near tie of 13 points (+7.4 ± 9.1, then +7.2 ± 10.4), cuts of 7 trainings
(+1.4 ± 8.9) and 28 replies (-1.8 ± 8.9) show nothing.

**A measure without games.** 40,000 playouts from positions the search nearly
chose, in place of any it looked at. There a network picks the better of two
plans 71% of the time, against 81%, and its error on the results ranks the
networks as the games do:

| Network | Error on the results | Elo over n14_2 |
|---|---|---|
| n16_2 | 0.4607 | +32.2 |
| n16_1 | 0.4614 | +25.0 |
| n16_0 | 0.4641 | +21.7 |
| n14_0 | 0.4654 | +0.5 |
| n14_2 | 0.4668 | 0 |
| n16_3 | 0.4671 | -8.5 |
| k4 (v049's) | 0.4797 | -17.2 (round before) |

A second set, 30,000 playouts, gives nearly the same order. The mean of two to
five networks gains only 0.0005 to 0.001 there, so averaging them is not tried.

Three more networks (run 51662951778), not played yet. On six runs of games,
n16_2's among them: 0.4635 from scratch and 0.4617 from n14_2, below it. On the
last three runs, from n14_2, with a learning rate that does not fall to nothing:
0.4600, and 0.4607 against 0.4612 on the second set, a little above it. Two
things changed at once there, the games and the rate, so why is not known.
A fourth, on all six runs from scratch with that rate, was lost: its machine was
shut down before the network was saved.

## Comparing two plans of the same turn

The network learns who wins. What the search needs is which of two plans of the
same turn is better, so three copies of v049's network were trained 3,000 steps
more on the same positions (the first one of each game played out in run
51606075449): on the results as before, on the results and on pairs of plans of
which one won and one lost, and on the pairs in place of the results.

Pairs put in the right order, on games kept aside:

| Turns | v049 | Results | Both | Pairs |
|---|---|---|---|---|
| 4-5 | 79.5% | 81.0% | 81.0% | 80.9% |
| 6-7 | 77.6% | 78.4% | 78.5% | 78.6% |
| 8-9 | 77.5% | 78.0% | 78.2% | 78.1% |
| 10-12 | 79.6% | 79.3% | 79.7% | 79.8% |

Learning from pairs is worth 0.5 point at most, and no loss was better at every
turn. Learning who wins already teaches the order of two plans, so the idea is
dropped without games.

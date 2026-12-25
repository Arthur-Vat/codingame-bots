---
id: E220
date: 2026-12-24
pull_request: "#527"
parent: ice-and-fire-v048
hypothesis: "A network fitted on the results of more games judges better, and well enough to take the game over from the planned opening before turn 6; and each setting of the search, measured in games that draw them all at random, gives a few Elo more: together they beat `ice-and-fire-v048`."
short: "More results in the network, which takes over from the opening earlier, and settings measured all at once, beat `ice-and-fire-v048`"
change: "The network's weights (k4: the results of all turns, from more games); 40% of the hand-made evaluation added to its score; the search from turn 4, not 6; every other climb mends the best plan instead of starting afresh; replies left unsearched to a plan 30 points below the best; near ties within 7 points, not 15; macro cuts of up to 7 trainings, not 5; 3 candidates in the deep step, not 2."
release: ice-and-fire-v049
sprt: accepted
elo: +119.6 [+83.9, +158.0]
pairs: 160
full_time: +119.6 [+83.9, +158.0]
screening: "+110.2 to +111.1 over 1,600 pairs for three close variants, then +99.3 [+93.9, +104.7] over 8,000"
decision: promoted
cg_rank: "Legend, 2nd of 105 (2nd of 958 overall), score 36.67 (leader 37.04), ranking ended 2026-12-24: submitted through the API on the owner's approval (submission 42094365, SHA-256 54f8c57257f9772465ef7987f2773c846aa3b0934bf51d568fa04896d10f3391); 125 of its 160 ranking games won, 14 of 26 against zasmu"
---

## Why

E219's gain came from the games' results, on 3 data runs. Two of its questions
stayed open: more results, and results beyond turn 12.

## More results in the fit

With run 51539675981 (1.9 million games played out once from starts of turns 6
to 9), at the real limits against `ice-and-fire-v048`, 1,600 pairs each (runs
51571874572 and 51572204662):

| Fit | Elo [95%] |
|---|---|
| k3: results of all turns, weight of the score 0.2 | +14.2 [+2.9, +25.6] |
| k4: the same, weight of the score 0.6 | +19.6 [+8.6, +30.5] |
| k5: k3 with 110,000 steps, not 60,000 | +22.2 [+10.9, +33.5] |

## The search from an earlier turn

With k4 at the real limits, 1,600 pairs each over v048 (run 51574161312); the
opening hands over at turn 6 in v048:

| Search from turn | Elo [95%] |
|---|---|
| 5 | +45.9 [+34.3, +57.6] |
| 4 | +38.8 [+27.2, +50.5] |
| 3 | +32.4 [+20.7, +44.2] |
| 6, with other opening settings (cap 9, crowd 2) | +26.8 [+15.5, +38.0] |

k4 alone had +19.6: the search from turn 5 adds about 26. No fit had seen a
position before turn 4, so one that has may move the best turn earlier.

## Every setting at once

A screening of 1,600 pairs knows a setting to about ±11 Elo. Games in which
both sides draw every setting at random know all of them at once: a regression
of the results on both sides' settings gives each to about ±2.3 Elo with
250,000 games (run 51573674873, 12 runners, 50 minutes, 32 settings at 800
tries a turn). A setting's cost in time is read from the same games, and the
gain at equal time subtracts it at 71 Elo a doubling, which the tries' own
levels gave.

| Setting | v048 | Tried | Elo, equal tries | Elo, equal time |
|---|---|---|---|---|
| Share of the hand-made evaluation added to the network's | 0% | 25% | +51.1 ± 2.3 | +19.3 |
| | | 10% | +22.3 ± 2.3 | -10.8 |
| One climb in N mends the best plan | none | 2 | +35.4 ± 2.3 | +26.0 |
| | | 4 | +27.8 ± 2.3 | +23.0 |
| Search from turn | 6 | 5 | +24.1 ± 2.6 | +26.4 |
| | | 3 | +22.3 ± 2.6 | +25.5 |
| Opening's cap | 6 | 8 | +2.5 ± 1.8 | +4.3 |
| Opening's crowd | 1 | 2 | +3.0 ± 1.8 | +3.2 |

The hand-made evaluation's time is that of the test build, which computes it
apart (+36%); the bot computes it from what the network has read already (about
+10%). The other settings are near their best: at equal time, leaving the replies
to a plan 60 points below the best unsearched gains 8.6, and no other level
more than 4.

**Mending** is new: a climb only adds commands to a plan, so a command that was
right when it was added and is not any more stays. Every other climb takes one
command out of the best plan and climbs on from there.

## The three together

k5, the search from turn 5, one climb in 2 that mends, and three shares of the
hand-made evaluation, 1,600 pairs each over v048 (run 51588037880):

| Share | Elo [95%] |
|---|---|
| 0% | +73.6 [+62.2, +85.2] |
| 25% | +100.0 [+88.0, +112.2] |
| 50% | +94.3 [+82.8, +106.1] |

The gains add up: about 22 from the weights, 26 from turn 5, 26 from mending
and 26 from the share. Three of this entry's ten variants lost one game in
3,200 by the clock, v048 none; the runner's slow moments, not the bot: over
the same games the candidate's slowest answers (99th and 99.9th percentiles)
are those of v048 to 1 ms or less.

## The settings again, around the new bot

A second round draws them around that bot (173,000 games, run 51587123758).
What it moved:

| Setting | Before | Tried | Elo, equal tries | Elo, equal time |
|---|---|---|---|---|
| Share of the hand-made evaluation | 25% | 40% | +10.0 | +11.1 |
| | | 60% | +9.0 | +10.9 |
| Replies left unsearched to a plan this far below the best | never | 30 | −2.6 ± 3.2 | +12.8 |
| | | 60 | +2.7 ± 3.2 | +9.9 |
| Near ties: how far below the best score | 15 | 7 | +8.1 ± 3.2 | +8.2 |
| Candidates of the deep step | 2 | 3 | +4.7 ± 2.8 | +6.3 |
| Trainings in a macro cut | 5 | 7 | +5.1 ± 2.8 | +4.6 |
| Search from turn | 5 | 4 | +3.9 ± 2.8 | +4.3 |
| | | 2 | −6.3 ± 2.8 | −6.3 |
| Weights | k5 | k4 | +3.0 ± 2.3 | +2.7 |

A doubling of the tries is worth 45 Elo there, not 71.

All of them together, 1,600 pairs each over v048 (run 51596304798):

| Replies left unsearched from | Weights | Elo [95%] |
|---|---|---|
| 30 points below the best | k5 | +111.1 [+99.1, +123.5] |
| 60 points | k5 | +110.2 [+97.7, +122.9] |
| 60 points | k4 | +110.6 [+98.8, +122.7] |

These games cannot tell the three apart. The candidate takes the best of the
second round, 30 points and k4.

## Judged

The candidate, on 8,000 pairs over v048 with maps of its own (ADR 0073; run
51599586224): **+99.3 [+93.9, +104.7]**, no fault in 16,000 games.

## A flaw left in

The review found that the deep step may choose a plan whose replies the search
skipped (`SKIP_WEAK`), with time left: in 34 of 4,533 turns, and in 3 of them
the skipped search finds the HQ taken or takeable. The gains above include it;
the next experiment starts from the fix.

## SPRT

On #527 at `5032807` (run 51604206951): accepted against v048 after 160 pairs,
+119.6 [+83.9, +158.0], 213 wins and 107 losses, no fault. An SPRT that ends
early overstates the gain; the 8,000 pairs above are the better measure.

Played again at `4ea2cc9`, once E219 was merged and `main` taken in (run
51625152671): accepted after 160 pairs, +137.0 [+100.1, +177.0], no fault.

Six test games on CodinGame before the submission: 4 won (1 of 2 against
zasmu, 1 of 2 against Yizhi1026, 2 of 2 against FrancoisB), no timeout.

## Not in this release

- More inputs (the land each side is closer to, the rings around it), 12 ranks
  instead of 8, 96 units instead of 64, or 3 times more weight on the games'
  own files: the fits' errors on held-out results stay within 0.003 of each
  other (run 51576728137). Games will compare them.
- Networks fitted on what is left once the hand-made share is added.

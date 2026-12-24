---
id: E147
date: 2026-12-05
pull_request: "#472"
parent: ice-and-fire-v041
hypothesis: v040's search rates a level-1 training onto a free mine spot near its HQ a median 15 below the plan it chooses, because a spot without a mine counts as any cell and the mine comes two turns later, beyond its one-turn view; counting each safe mine spot a side holds as part of a mine's worth makes the bot claim these spots and beats ice-and-fire-v040.
short: "Counting each safe mine spot a side holds, from game turn 9 to 20, as part of a mine's worth makes the search claim the free spots near its HQ and beats `ice-and-fire-v040`"
change: "E141's `eval::SPOT_CLAIM` switched on: from game turn 9 to 20, each mine spot on a side's active cells that the enemy cannot take at its next turn, with or without a mine, counts `SPOT_CLAIM` for it. First round, on v040: every spot, at 10, 20 and 30. Second round, on v041: only the spot (or spots, on a tie) nearest the side's HQ (`eval::SPOT_NEAREST`, `eval::home_spots`), at 5 and 10. Each with a control at 0."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "every spot at 10, 20 and 30 −8.0, −57.4 and −100.7 (control +5.0, vs v040); the nearest spot only at 5 and 10 +0.9 and +5.2 (control −0.9, vs v041); 1,600 pairs each"
decision: dropped
cg_rank: none
---

## Why

Asked by the owner on 2026-12-05 ("E147: value held spots"), after
[E146](E146-spot-exception.md): the free mine spot near our HQ left
unclaimed in arena games, which he wants taken "at some point, unless there
is a very good reason"; he asked why the evaluation rates the claim so low.

## What the evaluation makes of a claim

The 1,490 positions of E146 (200 games of v040 against itself, game turns
9 to 20, at least 10 gold, a free spot in our half one training away and
none claimed). In each, a level-1 training onto the free spot nearest our
HQ was played first and the turn completed by v040's search (`judge`, 2,000
tries), against the plan the search chooses. These are observations of the
evaluation, not of games won.

- The search rates the completed claim lower in 89% of them: a median 16
  below its plan (mean 25), in its rated score; 15 (mean 21) if the
  opponent does nothing, so the gap is nearly all before any reply.
- With the opponent doing nothing, the mean gap of 21 is spread over the
  terms: the pressure term (the gold kept over the cheapest chain to the
  enemy HQ) +6.4, the level-1 cap (E141) +4.7, gold +2.5, mines +2.0 (the
  chosen plan builds one elsewhere more often), eight small terms +10.4
  together, and the units and income terms −3.9 (the claim's unit).
- A mine cannot go on a cell that holds a unit (`RULES.md`, "BUILD MINE"):
  a claim by training pays only when the unit steps off and a mine is built,
  a turn later at the earliest. Until then the spot counts as any cell.

E141 screened `SPOT_CLAIM` at 2 alone (level with its control) and with
the chains to the spots (`SPOT_REACH`, lower); 2 is well below the gap.

## Screening

Variants on `ice-and-fire-v040`, against it, 1,600 pairs, 2 shards
(`screen.yml`).
Run [47529804254](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47529804254):

| Variant | Elo over ice-and-fire-v040 [95%] |
| --- | --- |
| control (`SPOT_CLAIM` 0, v040) | +5.0 [−2.2, +12.2] |
| c10 | −8.0 [−18.3, +2.3] |
| c20 | −57.4 [−68.1, −46.8] |
| c30 | −100.7 [−112.0, −89.5] |

No fault of the variants; v040 timed out once against the control and three
times against c30. The more a held spot counts, the more the bot loses: 10
is level or a little below, 20 and 30 far below. The screening does not say
why.

### What c20 does

Asked by the owner ("Look at c20's games first"). 100 pairs of c20 against
v040 in our arena (seed 147, CodinGame's limits with 20 ms of tolerance):
c20 scored 42.5%, −52.5 [−98.1, −8.6]. Means per side, c20 against v040:

| Game turn | Spots held | Mines | Income | Gold | Active cells |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | 3.71 / 3.26 | 1.66 / 2.01 | 33.1 / 35.0 | 46.2 / 50.0 | 34.6 / 34.8 |
| 20 | 4.01 / 4.22 | 3.21 / 3.51 | 31.1 / 33.5 | 86.0 / 85.0 | 39.6 / 45.8 |

At game turns 9 to 20, 26% of c20's held spots are empty (no mine, no unit)
and 17% hold a unit, against 19% and 15% for v040. In E146's 1,490
positions (the free spot left by v040), the search claims a free spot in
14% of them with c10 (the nearest in 12%) and 40% with c20 (35%), against
1% for v040. So the term makes the search claim the spots; the games say
what goes with it (spots taken, mines and land fewer), not what costs them.

## Second round

The owner chose ("Nearest spot only, 5 and 10") to count only the spot
nearest the side's HQ, the case he saw, with smaller values, on
`ice-and-fire-v041` (E145) and against it.

Variants on `ice-and-fire-v041`, against it, 1,600 pairs, 2 shards.
Run [47532795313](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47532795313):

| Variant | Elo over ice-and-fire-v041 [95%] |
| --- | --- |
| control2 (`SPOT_CLAIM` 0, v041) | −0.9 [−8.3, +6.5] |
| n5 (the nearest spot counts 5) | +0.9 [−8.2, +9.9] |
| n10 (the nearest spot counts 10) | +5.2 [−3.7, +14.1] |

One timeout of n5 and one of n10, one of v041 against n10. Counting only
the nearest spot no longer loses; n10 is 6 above the control, within the
noise of one screening.

### On specific positions

Asked by the owner ("Try to understand on specific positions first").

- The free spot nearest our HQ in these positions is nearly always the
  spot next to it, (1, 0) for red or (10, 11) for blue, a mine spot on
  every map (`RULES.md`, "Mine spots").
- In E146's 200 games of v040 against itself, a side owns that spot by game
  turn 8 (the end of the opening) in 67% of its games and mines it by game
  turn 12 in 59%. Where the opening leaves it, the search seldom takes it
  later: owned by game turn 20 in 78%; 70 of 400 sides never own it.
- 60 of E146's positions (game turns 9 to 12, that spot within 4 steps),
  judged by v041 (2,000 tries): v041's plan claims it in none, n10's in 3;
  a claim played first and the turn completed by the search scores a median
  17.5 below v041's plan. Two of them:
  - Blue, game turn 11, 66 gold and 30 of income: v041 moves two units and
    keeps its 66 gold; the claim first scores 12 lower, most of it the
    pressure term (the gold kept for a strike on the enemy HQ).
  - Blue, game turn 10, 33 gold: v041 builds two mines on other spots; with
    the claim, it builds one.

## Decision

Dropped by the owner on 2026-12-09, after E148. Neither screening found a
gain:
- counting every safe spot held lost more the more it counted: 10 was
  level or a little below, 20 and 30 far below;
- counting only the nearest spot was level: n10 +5.2 [−3.7, +14.1]
  against its control's −0.9, within the noise of one screening.

[E148](E148-home-spot.md) then tried many other ways to claim the spot.
None was above noise in screening: most were level and some lower. The
claim added to the chosen plan was level even when played whenever
possible (aalwm −0.2). Its credits for a claimed spot (k10 and kw) were
checked on positions only. In its arena games, the search already built
the mine on about three spots in four that it took.

The code (`eval::SPOT_NEAREST` and `eval::home_spots` with E141's
`SPOT_CLAIM`, switched off, and each variant as a commit) stays on the
branch `claude/ice-and-fire-e147-spot-value`. It is archived once this
entry is merged (ADR 0065).

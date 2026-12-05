---
id: E147
date: 2026-12-05
pull_request: "none yet"
parent: ice-and-fire-v040
hypothesis: v040's search rates a level-1 training onto a free mine spot near its HQ a median 15 below the plan it chooses, because a spot without a mine counts as any cell and the mine comes two turns later, beyond its one-turn view; counting each safe mine spot a side holds as part of a mine's worth makes the bot claim these spots and beats ice-and-fire-v040.
change: "E141's `eval::SPOT_CLAIM` switched on: from game turn 9 to 20, each mine spot on a side's active cells that the enemy cannot take at its next turn, with or without a mine, counts `SPOT_CLAIM` for it. Screened at 10, 20 and 30, with a control at 0 (v040)."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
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

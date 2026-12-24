---
id: E146
date: 2026-12-05
pull_request: "#468"
parent: ice-and-fire-v040
hypothesis: v040's level-1 cap (E141) charges every level-1 unit beyond five, including the one that would claim a free mine spot near our HQ; letting each mine spot we hold free one more level-1 unit from the charge makes the bot claim these spots more often and beats ice-and-fire-v040.
short: "Letting each mine spot held free one more level-1 unit from v040's level-1 cap, the spot nearest the HQ or every spot, claims more free spots and beats `ice-and-fire-v040`"
change: "`eval::over`: the number of level-1 units free of the charge `L1_OVER` grows by the mine spots on the side's active cells, as `SPOT_FREE` says: 1 counts only the spot (or spots, on a tie) nearest the side's HQ, 2 counts every spot. Screened with a control at 0 (v040)."
release: none
sprt: "not run: level with v040 in screening"
elo: none
pairs: none
full_time: none
screening: "level in screening (the spot nearest the HQ +2.2, every spot +1.1, control −7.2; 1,600 pairs); without the cap's charge the search still leaves 95% of free spots"
decision: dropped
cg_rank: none
---

## Why

Asked by the owner on 2026-12-05, from games in the arena where the bot left
the free mine spot close to its HQ unclaimed: he supposed the level-1 cap
blocked it, asked for an exception there, and to try one for every free mine
spot as well.

## What the games show

200 games of v040 against itself in our arena (seed 146), replayed. At each
ply, a free spot is a mine spot that is neutral, next to the mover's active
cells, with no mine or tower, and nearer its own HQ than the enemy's: one
level-1 training claims it. These are observations of games, not causes.

- 2,439 plies of game turns 7 to 20 have one. The ply claimed one in 33% at
  game turns 7 and 8, 23% at turns 9 to 12, 18% at 13 to 20.
- At turns 9 to 12, about as often with five level-1 units or more (24%) as
  with fewer (21%).
- At the 1,490 plies of game turns 9 and later with at least 10 gold where no
  spot was claimed, v040's search (`judge`, 2,000 tries) plans a claim in 1%
  (the nearest spot in 1%); the same search without the charge
  (`L1_OVER = 0`) in 5% (the nearest in 3%).

So, in the search's plans at these positions, the charge explains little:
without it, the search still leaves the spots in 95% of them. This replays
the plans, not games played without the charge.

## Screening

Variants on `ice-and-fire-v040`, against it, 1,600 pairs, 2 shards
(`screen.yml`).
Run [47526237372](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47526237372):

| Variant | Elo over ice-and-fire-v040 [95%] |
| --- | --- |
| control (`SPOT_FREE` 0, v040) | −7.2 [−15.8, +1.5] |
| hq (the spot nearest the HQ) | +2.2 [−7.7, +12.1] |
| all (every mine spot) | +1.1 [−9.6, +11.8] |

Two timeouts in the control's 3,200 games, one in hq's (v040 three, two and
none). Both exceptions are level with v040; the control, the same code as
v040, is 7 below it, which is the noise of one screening.

## Decision

Dropped: the owner chose, in a form, to try valuing held spots instead
("E147: value held spots"), after asking why the evaluation rates a claim
so low. Neither exception gained in screening, and in the plans above the
charge changes the claim in about 4 of 100 plies. E147 (branch
`claude/ice-and-fire-e147-spot-value`) tests another explanation: that a
spot without a mine counts as any cell, while the mine comes a turn after
the claim at the earliest, beyond the search's one-turn view. The variants
stay on the branch `claude/ice-and-fire-e146-spot-exception` (to be
archived, ADR 0065).

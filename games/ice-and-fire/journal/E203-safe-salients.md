---
id: E203
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: Cells of one side pushed into the other's land (two neighbours or more owned by the other side) that no single capture of the other side cuts off from their HQ gain land in the next turns; scoring them in the evaluation until game turn 12 steers the search towards such safe incursions and away from the opponent's, and beats `ice-and-fire-v046`.
short: "Scoring each side's safe salients (cells pushed into the other's land that no single capture cuts off) until game turn 12 beats `ice-and-fire-v046`"
change: "`SALIENT_POINTS` per safe salient of the side not to act and `SALIENT_ACTING` per safe salient of the side to act (both 0 before E203, off by default), until game turn `SALIENT_UNTIL` (12): the side not to act at 2, 4, 6 or 8 points, and at 4 until turn 15; the side to act alone at 4, and both at 4."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "−3.0 to −13.9 (screening, 800 pairs)"
decision: dropped
cg_rank: none
---
## Why

The owner noticed that zasmu keeps chains of units inside our land that we
cannot punish, with room to move. In the CodinGame games of the collection
(861,000 positions, each measured right after a side played, the other to
act), a regression of the change in active cells four turns later on the
position's land, gold, units and threats found, at game turns 8 to 12, for
each active cell of the side that just played with two neighbours or more
owned by the other side and that no single capture of the other side cuts
off: +0.86 cells over all players, +1.05 for us, +0.74 for zasmu, +0.41 for
the others; after turn 12, none. Such cells that one capture cuts off went
with 1.6 to 2.6 fewer cells, which the cut threat (E199) already prices.
An evaluation point is worth about a seventh of an active cell (4 for the
cell and 3 for its income), so 4 points a safe salient is near the measured
half cell.

## Change

`eval.rs`: `salient` counts the active cells of the side not to act with two
neighbours or more owned by the side to act, less those that the capture of
one cell the side to act can take (the same cells as the cut threat's) cuts
off from their HQ, times `SALIENT_POINTS`, for the side not to act; until
game turn `SALIENT_UNTIL`. The search's leaves come after the opponent's
reply, with us to act: there, this term counts the opponent's salients into
our land. `SALIENT_ACTING` counts the salients of the side to act (ours at
the leaves) that one capture of the other side, were it to act, would not
cut off. Both off (0) by default: the answers on the 40
positions of the time bank are those of v046. At 4 points, 11 of the 40
answers change and the search takes 6.6% more instructions (2,563.3 M
against 2,404.7 M); after turn 12 it returns before counting.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v046` (the
candidate's file on the experiment's branch) at CodinGame's speed and time,
on the run's own maps.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50552021577 | sal2 | `SALIENT_POINTS` 2 | 800 | −13.9 [−26.8, −1.0] |
| | sal4 | `SALIENT_POINTS` 4 | 800 | −13.0 [−26.0, −0.2] |
| | sal6 | `SALIENT_POINTS` 6 | 800 | −3.0 [−16.0, +10.0] |
| | sal8 | `SALIENT_POINTS` 8 | 800 | −13.9 [−27.5, −0.4] |
| | sal4u15 | `SALIENT_POINTS` 4, `SALIENT_UNTIL` 15 | 800 | −4.8 [−17.9, +8.3] |
| | salA4 | `SALIENT_ACTING` 4 | 800 | −7.4 [−19.8, +5.0] |
| | sal4a4 | both at 4 | 800 | −11.7 [−25.3, +1.8] |

No faults. Every variant scores below v046, four of them clearly. The
salients that no capture cuts off went with land gains in the CodinGame
games, but the regression held only the land, gold, units and threats
apart, not the evaluation's own terms: the threats term (E037) already
counts the cells such salients take next, and the cut threat (E199) those
that one capture would cut off, so the points come on top of what the
evaluation already sees and pull the search off its balance. Dropped; the
switch stays off on the experiment's branch.

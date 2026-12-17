---
id: E163
date: 2026-12-17
pull_request: "none yet"
parent: ice-and-fire-v043
hypothesis: Counting each level-3 unit of a side at its front (on its active cells next to the enemy's land) for it makes the bot kill an enemy level 3 at its front sooner and break the enemy's tower walls with its own, as zasmu does against us, and beats `ice-and-fire-v043`.
change: "`L3_FRONT` in `bots/plan/src/eval.rs`: `L3_FRONT` times our level-3 units at the front less the enemy's; 0 is v043."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

Asked by the owner on 2026-12-17, after E162: what else could improve the bot
at the contact, from the differences with the top bots and from what a good
strategy needs. In v040 to v043's CodinGame games, at game turns 7 to 14
(per turn of each side):

| Per turn | zasmu against us | We against zasmu | We against the other top 10 |
| --- | ---: | ---: | ---: |
| Neutral cells claimed | 2.9 | 3.1 | 3.1 |
| Enemy cells captured | 1.19 | 0.63 | 1.08 |
| Enemy cells cut off | 0.84 | 0.42 | 0.93 |
| Level-3 trainings | 0.17 | 0.08 | 0.12 |
| Tower-guarded cells taken | 0.38 | 0.16 | 0.33 |

The gap with zasmu is in the exchanges at the front, not in the free land
(by game turn 14 we have claimed 38.9 neutral cells to its 40.2, but it has
captured 7.4 of ours and we 3.7 of its) nor in the holes of E162 (0.48 and
0.46 after each side's move). zasmu trains 1.37 level-3 units a game by game
turn 14 (we 0.66), 95% of them on cells guarded by our towers, and each takes
about 4 cells at once. At our next turn we kill it only 34% (v042, 200 games)
to 43% (v043, 90 games) of the time, though we could pay for a level 3 in 87
to 89% of those turns (median gold 42 when we did not). We lose 87% of the
games where zasmu trains one by game turn 14.

The evaluation counts a level-3 unit as its training cost less one turn of
its upkeep (E036), whatever it can take: an enemy level 3 at our front
weighs little, and the threat term counts only the cells it can step into,
not the joints it can cut.

## Sparring partner

v043 against itself never plays like zasmu. A partner that does, `pA`, is
v043 with `UPKEEP_TURNS` `[3, 0]` (no upkeep charged for its level 3s): it
trains 1.11 level 3s a game by game turn 14 (v043 0.58), and v043 kills them
at its next turn 35% of the time with the gold to do it 90% of the time, as
against zasmu. `pA` scores +6.9 [−20.7, +34.7] against v043 (seed 31).
Two other partners were weaker: `pB` (`[1, 0]`, cheaper level 2s too) −33.1
and `pC` (`pA` without the tower wall) −20.9.

## Variants

Played locally, 200 pairs on the maps of seed 31 (and 41 where said),
against `ice-and-fire-v043` and against `pA`, where v043 scores −6.9:

| Variant | `L3_FRONT` | Against v043 | Against `pA` |
| --- | ---: | --- | --- |
| `k10` | 10 | +20.9 [−7.1, +49.1] | −8.7 [−34.0, +16.5] |
| `k20` | 20 | +29.6 [+1.1, +58.5]; seed 41: +1.7 [−24.9, +28.4] | +24.4 [−1.8, +50.8] |
| `k30` | 30 | +17.4 [−13.4, +48.4] | +19.1 [−8.2, +46.7] |
| `k40` | 40 | −34.9 [−63.9, −6.3] | −27.9 [−57.8, +1.6] |

No timeouts, crashes or invalid answers. In `k20`'s games against v043, `k20`
kills an enemy level 3 at its next turn 54% of the time and v043 38%; against
`pA` 51%, where v043 does 35%. It also trains about twice as many level 3s
by game turn 14 as v043 does (1.13 a game against 0.64).

## Also tried, all against v043 (seed 31), all dropped

The tower wall counted only where the enemy cannot break it: `tw1`, frontier
cells guarded by a tower and out of the enemy's reach at its next turn (it
can pay for a level 3), −45.4 [−77.4, −14.2]; `tw1h`, those in its reach at
half, −27.9 [−58.2, +2.0]; `tw2`, no wall at all while the enemy has 30 gold
with its income, −45.4 [−76.2, −15.4]. With E160's `w4` and `w0`, any wall
weaker than v043's loses.

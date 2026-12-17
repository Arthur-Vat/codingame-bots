---
id: E162
date: 2026-12-17
pull_request: "none yet"
parent: ice-and-fire-v043
hypothesis: Charging the evaluation, at game turns 7 to 12, for each hole in our front (an active cell next to the enemy's land with no unit of ours, not the HQ and not guarded by a tower), which an enemy level 1 takes for 10 gold or a move, keeps fewer cheap entries open at the contact and beats `ice-and-fire-v043`.
change: "`HOLE` and `HOLE_TURNS` in `bots/plan/src/eval.rs`: `HOLE` times the enemy's holes less ours, at game turns `HOLE_TURNS` only; 0 is v043."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

In the study behind E161 (1,361 CodinGame games of v040 to v043 against the top 10),
the cells that zasmu takes from us in game turns 7 to 14 are mostly empty cells of our
front entered by its level-1 units, by a move (2.5 a game) or a training (2.6), against
1.2 and 1.8 the other way; each reply of zasmu's takes 11 to 14% of our front cells,
ours 4 to 6% of its. Its level-3 units also take our towers about once a game (we take
its 0.26 times). The threat term already counts every cell the enemy can take at its
next turn, at any price; this term charges more for those it takes for the least, at
the turns where the contact is decided.

## Variants

Played locally against `ice-and-fire-v043`, 200 pairs each on the maps of seed 31.

| Variant | `HOLE` | `HOLE_TURNS` |
| --- | --- | --- |
| `control` | 0 | (v043) |
| `h3` | 3 | 7 to 12 |
| `h6` | 6 | 7 to 12 |
| `h10` | 10 | 7 to 12 |
| `h6all` | 6 | 7 to 200 |

## Result

Pending.

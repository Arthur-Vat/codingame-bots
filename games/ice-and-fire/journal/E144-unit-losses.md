---
id: E144
date: 2026-12-05
pull_request: "none yet"
parent: ice-and-fire-v040
hypothesis: Against zasmu we train as often as he does but lose more units, most of them cut off from the HQ, the more the larger the map, and we keep a fixed number of level-1 units whatever free land is left; a search that values units by the free land they can still take, or counts the units the enemy can cut off as likely lost, keeps more useful units and beats ice-and-fire-v040.
change: Switches of the plan bot's evaluation, none acting before the search: the level-1 units free of the cap follow the side's free land (`eval::L1_ROOM_DIV`), or the units the free land pays back within a horizon, by the opening's payback rule, replace the cap (`eval::L1_PAYBACK_H`); and the units on cells the enemy can take, or cut off by taking one, count a share of their training cost as lost (`eval::CUT_UNIT_SHARE`).
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The owner (2026-12-05): "It seems we don't adapt on the size of the map for the number of units we train", and then, before any change, "first trying to have a good understanding even from a theoretical point of view, then propose multiple variants and then implement it".

### What a unit is worth

A level-1 unit costs 10 gold; its upkeep of 1 a turn is paid by the cell it is trained on, and each cell it takes afterwards adds 1 to the income for the rest of the game. Over `h` turns, a unit that takes `k` new cells returns about `k * h - k * (k + 1) / 2 - 10`, the opening's payback rule (`opening::econ::unit_return`): with 10 turns left it pays back from 2 cells. So the units worth having depend on the free land each can still take and on the front they can take it on, not on the map's size as such; and a unit lost costs its 10 gold and the cells lost with it. A side's units are those it trained less those it lost.

### What the games show

Measured on 1,681 CodinGame games of v037 to v039 against zasmu (the spread study's data, `research/codingame/2026-12-05-spread.md`), replayed by scratch tables of the review tool (not committed), at the start of each side's ply. Maps by valid cells: small up to 98, mid 99 to 114, large 115 and more. "Room": the neutral cells nearer to the side's active land than to the enemy's land.

Units, mean per side (all levels):

| Side | Map | Turn 8 | Turn 10 | Turn 12 | Turn 15 |
|---|---|---:|---:|---:|---:|
| v037–v039 | small | 5.4 | 5.5 | 5.4 | 5.1 |
| v037–v039 | mid | 5.7 | 5.7 | 5.7 | 6.1 |
| v037–v039 | large | 5.8 | 5.6 | 5.7 | 6.0 |
| zasmu | small | 5.0 | 5.5 | 5.9 | 6.1 |
| zasmu | mid | 5.1 | 5.7 | 6.5 | 6.9 |
| zasmu | large | 5.1 | 6.0 | 6.8 | 7.5 |

We train as often as zasmu in the same position: 0.74 trainings a ply from game turn 8 to 14 against his 0.77, and at each band of room per unit and of gold the share of plies with a training is within a few points of his. The difference is in the units lost, per ply of the victim, game turns 8 to 12:

| Victim | Map | Killed by a unit | Cut off from the HQ | Both |
|---|---|---:|---:|---:|
| v037–v039 | small | 0.21 | 0.28 | 0.49 |
| v037–v039 | mid | 0.24 | 0.41 | 0.65 |
| v037–v039 | large | 0.25 | 0.49 | 0.74 |
| zasmu | small | 0.12 | 0.15 | 0.27 |
| zasmu | mid | 0.10 | 0.24 | 0.34 |
| zasmu | large | 0.08 | 0.22 | 0.30 |

About 0.4 units more lost a ply on large maps, over the five plies from game turn 8 to 12, is the 1 to 1.5 units by which zasmu has more there at game turn 12. Where the units stand at game turn 12 on large maps: next to free land 3.8 of ours against 3.3 of his, facing the enemy only 1.5 against 2.9, inside 0.4 against 0.7; his units of level 2 or 3 number 1.1 against our 0.23. And we leave more free land per unit: room per unit at game turn 12 on large maps 4.1 for us, 2.6 for him (on mid maps 2.7 and 2.1, on small 1.5 and 1.3); a unit with 4 cells of room before it still gains about half a cell a ply (0.45 for us, 0.64 for him).

Observational: zasmu's opponent is us and ours is zasmu; the same games give both sides' numbers.

### Variants

The owner chose three, in a form (2026-12-05):

- **A, free land sets the cap.** From game turn 9 the level-1 units free of `L1_OVER` are `max(L1_FREE, room / L1_ROOM_DIV)` rather than 5.
- **B, the payback rule sets the number.** The level-1 units the room pays back within `L1_PAYBACK_H` turns (`room / payback_cells(h)`), with no floor; each unit beyond costs its expected shortfall, the training's 10 less what a unit returns with the room shared by all, from 0 to 10.
- **C, units that may be cut off.** Each unit on a cell the enemy can take at its next turn, or on a cell that taking one such cell would cut off from the HQ, counts `CUT_UNIT_SHARE` percent of its training cost (10 a level) as lost.

The owner's first idea, a cap of 5, 6 or 7 by the map's size, was offered as a control and not chosen.

## Change

Every switch is a constant of `eval.rs`, set as in v040 on the branch's head:

- `L1_ROOM_DIV` (0): A's divisor; `room` is `eval::room`.
- `L1_PAYBACK_H` (0): B's horizon; when set it takes the place of A and of the fixed cap.
- `CUT_UNIT_SHARE` (0): C's share, the units found by `eval::cut_off_units` (the shape term's joint finder, `possibly_cut`, on the cells the enemy can take).
- `CUT_UNIT_DIRECT` (true): whether C also charges the units on the cells the enemy can take, or only those cut off behind them (the second round).

The terms breakdown counts C among the unweighted charges.

## Screening

Each variant against `ice-and-fire-v040` on GitHub (`screen.yml`, run [47506809598](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47506809598)), 1,600 pairs in 2 shards, the run's own maps; each variant is a commit of this branch:

| Variant | Commit | Setting | Elo over v040 [95%] |
|---|---|---|---|
| ctl | `4af8c1847` | as in v040 | +0.2 [-6.9, +7.3] |
| room2 | `ab72c5f1b` | `L1_ROOM_DIV` 2 | -8.3 [-18.5, +2.0] |
| room3 | `6fa6f2243` | `L1_ROOM_DIV` 3 | -5.0 [-14.7, +4.7] |
| room4 | `ac0566068` | `L1_ROOM_DIV` 4 | -10.0 [-19.5, -0.5] |
| pay8 | `27ab7adcc` | `L1_PAYBACK_H` 8 | -50.7 [-61.4, -40.2] |
| pay12 | `f89969340` | `L1_PAYBACK_H` 12 | -45.4 [-56.0, -34.9] |
| cut50 | `e811aa59b` | `CUT_UNIT_SHARE` 50 | -100.0 [-111.3, -88.8] |
| cut100 | `5582ab79e` | `CUT_UNIT_SHARE` 100 | -224.0 [-238.9, -209.8] |

Faults stayed at 0 or 1 timeout in 1,600 pairs. No variant gains. Letting the free land raise the cap is level to slightly worse (−5 to −10): more level-1 units than five do not pay here, whatever land is left. The payback rule without the floor of five loses about 50: it lets the cap fall below five where the room is small. Counting units the enemy may kill or cut off as lost loses heavily, the more the larger the share: at the front, nearly every unit stands on a cell the enemy can take, so the charge falls on the units that hold the front, beside the threatened cells the evaluation already counts. A screening does not say why; the games were not looked at.

The owner chose (2026-12-05) to narrow C and retry: only the units behind a cell the enemy can take that would cut them off (`CUT_UNIT_DIRECT` false), at smaller shares.


Second round, the same way (run [47508088670](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47508088670)), on maps of its own:

| Variant | Commit | Setting | Elo over v040 [95%] |
|---|---|---|---|
| ctl2 | `6a7608f64` | as in v040 | -2.6 [-10.2, +5.0] |
| j10 | `ac79b57a9` | `CUT_UNIT_SHARE` 10, cut off only | -31.1 [-41.7, -20.6] |
| j25 | `f3fe8b35e` | `CUT_UNIT_SHARE` 25, cut off only | -32.9 [-43.8, -22.0] |
| j50 | `7b9b90531` | `CUT_UNIT_SHARE` 50, cut off only | -89.7 [-101.2, -78.3] |

Faults stayed at 0 to 3 timeouts in 1,600 pairs. Charging only the units that would be cut off still loses, by about 30 even at a tenth of their cost, and more at larger shares. The screenings measure the switches, not why they lose: the games were not looked at.

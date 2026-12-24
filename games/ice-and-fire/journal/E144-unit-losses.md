---
id: E144
date: 2026-12-05
pull_request: "#463"
parent: ice-and-fire-v040
hypothesis: Against zasmu we train as often as he does but lose more units, most of them cut off from the HQ, the more the larger the map, and we keep a fixed number of level-1 units whatever free land is left; a search that values units by the free land they can still take, or counts the units the enemy can cut off as likely lost, keeps more useful units and beats ice-and-fire-v040.
short: "Units valued by the free land they can still take, or counted as likely lost where the enemy can cut them off, keep more useful units than v040's fixed cap and beat `ice-and-fire-v040`"
change: Switches of the plan bot's evaluation, none acting before the search: the level-1 units free of the cap follow the side's free land (`eval::L1_ROOM_DIV`), or the units the free land pays back within a horizon, by the opening's payback rule, replace the cap (`eval::L1_PAYBACK_H`); and the units on cells the enemy can take, or cut off by taking one, count a share of their training cost as lost (`eval::CUT_UNIT_SHARE`); later rounds charge only the units cut off behind such a cell (`eval::CUT_UNIT_DIRECT`), with a cached finder, and at the search's root only (`eval::CUT_UNIT_ROOT`). On a branch of main (v040).
release: none
sprt: "not run: level with or below v040 in the screenings"
elo: none
pairs: none
full_time: none
screening: "level or below in screening (free land −5.0 to −10.0, payback −45.4 and −50.7, cut-off charge −6.1 at best and down to −224.0; four rounds, 1,600 pairs)"
decision: dropped
cg_rank: none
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

Every switch is a constant of `eval.rs`, set as in v040 on the head of the branch `claude/ice-and-fire-e144-unit-losses`, where the code stays (archived once this entry is merged):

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

Faults stayed at 0 or 1 timeout in 1,600 pairs. No variant gains. Letting the free land raise the cap is level to slightly worse (−5 to −10): more level-1 units than five do not pay here, whatever land is left. The payback rule without the floor of five loses about 50: it lets the cap fall below five where the room is small. Counting units the enemy may kill or cut off as lost loses heavily, the more the larger the share. It may be that at the front nearly every unit stands on a cell the enemy can take, so that the charge falls on the units that hold the front, beside the threatened cells the evaluation already counts (the section "What the charge changes in the search" measures how often). A screening does not say why; the games were not looked at.

The owner chose (2026-12-05) to narrow C and retry: only the units behind a cell the enemy can take that would cut them off (`CUT_UNIT_DIRECT` false), at smaller shares.

Second round, the same way (run [47508088670](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47508088670)), on maps of its own:

| Variant | Commit | Setting | Elo over v040 [95%] |
|---|---|---|---|
| ctl2 | `6a7608f64` | as in v040 | -2.6 [-10.2, +5.0] |
| j10 | `ac79b57a9` | `CUT_UNIT_SHARE` 10, cut off only | -31.1 [-41.7, -20.6] |
| j25 | `f3fe8b35e` | `CUT_UNIT_SHARE` 25, cut off only | -32.9 [-43.8, -22.0] |
| j50 | `7b9b90531` | `CUT_UNIT_SHARE` 50, cut off only | -89.7 [-101.2, -78.3] |

Faults stayed at 0 to 3 timeouts in 1,600 pairs. Charging only the units that would be cut off still loses, by about 30 even at a tenth of their cost, and more at larger shares. The screenings measure the switches, not why they lose: the games were not looked at.

## What the games show

The owner chose (2026-12-05) to look at games before deciding. Played locally on the session's machine (4 CPUs, 3 games at a time), each 80 pairs on the seed 14410, the bundles of the variants' commits against `ice-and-fire-v040`:

| Pairing | Settings | Score | Elo [95%] | Median answer |
|---|---|---:|---:|---|
| j10 against v040 | 1.5 times CodinGame's time limits | 52.5% | +17.4 [-30.7, +66.2] | 60.9 against 60.0 ms |
| j10 against v040 | 4,000 tries a turn (`CG_FIXED_ITERS`), no time limit | 51.9% | +13.0 [-25.9, +52.3] | 51.1 against 37.2 ms |
| v040 at 2/3 of its time against v040 | 1.5 times CodinGame's time limits | 46.9% | -21.7 [-57.0, +13.1] | 40.6 against 53.3 ms |

Time per turn at 4,000 tries, 4 pairs each against v040 (median answer): ctl 36.4 against 37.1 ms, room4 39.3 against 38.3, pay8 38.2 against 38.8, cut50 56.1 against 40.2, j10 58.9 against 39.8. The cut-off finder (C) makes each try of the search about 40% to 50% slower, so that at a fixed time j10 searches about two thirds of v040's tries; A and B cost little time.

In the 160 timed games, by map size (small up to 98 cells, mid up to 114, large from 115), the units each side lost to the other's plies (killed and cut off) and its units at game turns 12 and 20:

| Bot | Map | Lost per enemy ply, turns 10–12 | 13–15 | 16–20 | Units at turn 12 | Units at turn 20 |
|---|---|---:|---:|---:|---:|---:|
| j10 | small | 0.35 | 0.55 | 0.83 | 5.8 | 5.5 |
| j10 | mid | 0.39 | 0.69 | 1.00 | 6.6 | 8.0 |
| j10 | large | 0.55 | 0.87 | 1.06 | 6.2 | 7.7 |
| v040 | small | 0.37 | 0.53 | 0.88 | 5.7 | 6.1 |
| v040 | mid | 0.47 | 0.77 | 1.01 | 6.1 | 6.4 |
| v040 | large | 0.46 | 0.65 | 1.27 | 6.3 | 8.8 |

With 52 to 54 games a size, the two bots lose units at about the same rate, j10 more on large maps up to turn 15 and fewer after: the charge does not visibly make j10 lose fewer units, which was its aim. What these games allow: j10's screening loss of about 30 is of the size that searching two thirds of the tries costs v040 (about −22 here), and at equal tries j10 is level with v040 within a wide interval; so most of j10's loss may come from the finder's time rather than from the charge itself, but none of these intervals excludes the other readings. cut50 and cut100 lost far more (−100, −224) than a slower search alone cost v040 in these games. The tables were drawn by a scratch command of the review tool (not committed).

## A faster finder

The owner chose (2026-12-05) to make the cut-off finder cheap, then screen C again. `eval::cut_off_cells` now finds the cells each exposed joint alone cuts off in one pass that floods the land reached from the HQ without any joint first, and each joint's flood starts from it; its result is kept in a cache by land, joints and HQ, as the shape term keeps its own, since most actions of a search leave one side's land and the cells the enemy can take as they were. A test checks it against a flood from the HQ without each joint on 2,000 random lands, and at 1,500 tries a turn the new j10 played the same moves as the old one in 6 games out of 6. At 4,000 tries a turn it answers in 46 to 48 ms against v040's 42 to 43 (median, 4 pairs, twice), about 10% more time against 40% to 50% before.

Third round: ctl3 (as in v040), f10 and f25 (`CUT_UNIT_SHARE` 10 and 25, cut off only, as j10 and j25 with the faster finder).

Each variant against `ice-and-fire-v040` as before (run [47511338785](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47511338785)), on maps of its own:

| Variant | Commit | Setting | Elo over v040 [95%] |
|---|---|---|---|
| ctl3 | `c33a691f2` | as in v040 | -3.3 [-10.5, +4.0] |
| f10 | `da7534235` | `CUT_UNIT_SHARE` 10, cut off only | -23.3 [-34.0, -12.6] |
| f25 | `69272070b` | `CUT_UNIT_SHARE` 25, cut off only | -23.9 [-34.8, -13.1] |

Faults stayed at 0 to 3 timeouts in 1,600 pairs. The faster finder lost about 8 to 9 Elo less than the slow one (j10 −31.1, j25 −32.9, on other maps), and the charge still loses clearly: what is left of the loss does not come from the finder's time, or not only.

## What the charge changes in the search

The owner chose (2026-12-05) to look at the positions where the charge changes the move. 2,400 middle-game positions drawn from the 160 local games of j10 against v040 (`ice-and-fire-review bank`, seed 144), each searched with 2,000 tries three times by a scratch analysis mode of the plan bot (not committed): without the charge (as v040), with f10's charge, and without it at 4,000 tries as a control of how much a plan changes from the search alone. Each plan is played on the position and the turn ended, then measured for the side that played it.

The charge changes the plan in 55% of the positions (48% at game turns 7 to 10, 62% at 11 to 15), against 11% for twice the tries. The changes are small: in 40% of them one or two commands differ, most often one unit moved to another cell. Where the plan changed, after it (means):

| Measure | Without the charge | With f10's charge |
|---|---:|---:|
| Units | 7.09 | 7.02 |
| Units on cells the enemy can take | 5.84 | 5.79 |
| Units the enemy can cut off by taking one cell | 2.71 | 2.55 |
| Cells gained | 3.48 | 3.41 |
| Enemy cells taken | 0.93 | 0.88 |
| Gold kept | 22.4 | 23.7 |
| Trainings | 0.81 | 0.75 |

In 86% of all the positions the side has, after the plan v040 chooses, at least one unit the enemy can cut off by taking one cell, and where the plan changed about 6 of its 7 units stand on cells the enemy can take: the charge falls on almost every position whatever is played. It moves many plans and changes little of what it counts: 0.16 fewer units open to a cut, a little more gold kept, slightly fewer cells and trainings. These are the plans after our own turn, while the search charges the units at its leaves, after the replies it models, so the measures need not show all it weighs. The screening's loss fits a term that reorders many near-equal plans with little effect on the units it aims at; which plans are worse was not measured.

## The charge at the root only

The owner chose (2026-12-05) to charge only the positions our plans leave, not every evaluation. With `eval::CUT_UNIT_ROOT` (false: as before), `cut_units` charges nothing in the evaluation, and the search subtracts `eval::root_cut_units` from each of our plans' scores (`Search::rate`): the share of the training cost of our units that the enemy can cut off by taking one cell it can take, on the position the plan leaves, before the opponent's replies. The opponent's model is not charged; the enemy's units are not counted.

Fourth round: ctl4 (as in v040), r25, r50 and r100 (`CUT_UNIT_ROOT`, cut off only, `CUT_UNIT_SHARE` 25, 50 and 100).

Each variant against `ice-and-fire-v040` as before (run [47512901051](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47512901051)), on maps of its own:

| Variant | Commit | Setting | Elo over v040 [95%] |
|---|---|---|---|
| ctl4 | `2ec1b8fd5` | as in v040 | -2.0 [-9.6, +5.7] |
| r25 | `67fac5380` | root only, `CUT_UNIT_SHARE` 25 | -6.1 [-16.4, +4.2] |
| r50 | `677f53f5a` | root only, `CUT_UNIT_SHARE` 50 | -28.7 [-39.1, -18.4] |
| r100 | `cf38f76d4` | root only, `CUT_UNIT_SHARE` 100 | -79.3 [-90.7, -68.1] |

Faults stayed at 0 to 3 timeouts in 1,600 pairs. At the root only, a quarter of the cost is level with v040 within the interval (−6.1), and larger shares lose more, as everywhere else in E144: no form of the charge gained.

## Decision

Dropped (the owner, 2026-12-05), after four rounds of screening in which no variant beat v040: A was level to slightly worse, B lost about 50, and every form of C was level at best and lost more the larger its share. What was learned:

- In these games, the unit gap against zasmu is in the units lost, mostly cut off, not in the trainings, and grows with the map's size rather than following from it.
- v040's fixed cap of 5 level-1 units held up against caps set by the free land or by the payback rule.
- A charge for units the enemy could cut off falls on almost every position (86% have such a unit after the plan v040 chooses), so it reorders many plans and lowers the units open to a cut very little; it counts every cut the enemy could make, not those it makes.
- A per-evaluation term that floods the land for each joint costs about 40% to 50% of the search's tries; the cache by land and joints brings that to about 10%.

The next step the owner chose is a study of how our units are cut off in the CodinGame games: which enemy move cut them off, and whether the search modeled it among the replies it weighs: [Our units cut off by zasmu](../research/codingame/2026-12-05-cut-offs.md).

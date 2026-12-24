---
id: E163
date: 2026-12-17
pull_request: "#495"
parent: ice-and-fire-v043
hypothesis: Counting each level-3 unit of a side at its front (on its active cells next to the enemy's active land) for it makes the bot kill an enemy level 3 at its front sooner and break the enemy's tower walls with its own, as zasmu does against us, and beats `ice-and-fire-v043`.
short: "Counting each level-3 unit at a side's front for it makes the bot kill an enemy level 3 at its front sooner and break tower walls with its own, and beats `ice-and-fire-v043`"
change: "`L3_FRONT`, `L3_OWN_FROM` and `L3_ENEMY_FROM` in `bots/plan/src/eval.rs`: `L3_FRONT` times our level-3 units at the front less the enemy's, each part once the free cells of the map are at most its gate; `L3_FRONT` 0 is v043."
release: ice-and-fire-v044
sprt: accepted
elo: +23.9 [+10.5, +37.4]
pairs: 640
full_time: +23.9 [+10.5, +37.4]
screening: "SPRT on #495 at `5e4fa7e`; `kN30`, both sides' level 3s once 30 free cells are left; screening: kN30 +28.7, kN30x15 +29.6, kN20 and kN40 +26.8, k20 +18.5, kN30x30 +15.9, kDN +8.5, the control +2.0, 1,600 pairs each"
decision: promoted (#495)
cg_rank: "Legend, 2nd of 104 (2nd of 954 overall), score 32.97 (leader 37.38), ranking ended 2026-12-18: submitted through the API on the owner's approval before the SPRT ended, after 3 test games won against the default bot (submission 42031551, SHA-256 01cf3323f16175f038794ceefca75fa4cfd30f4e13bb6c7ee49cd532c20002e5); no timeout in its 160 ranking games"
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

## Where it works

Asked by the owner on 2026-12-17: on which maps or in which situations.
Pair scores on the same 200 maps of seed 31 correlate across `k10`, `k20`,
`k30` and `pA` (0.19 to 0.32) but not across variants close to v043 (E161's
`by1`, E162's `h3`, `h6`, `h10`: about 0), so the level-3 variants win and
lose on maps of their own. In score points above 50%, by the map's playable
cells:

| Maps | Seed 31: `k20` | Seed 41: `k20` | Seed 31: `k10`, `k20`, `k30`, `pA` | Seed 31: `by1`, `h3`, `h6`, `h10` |
| --- | ---: | ---: | ---: | ---: |
| Small (at most 100) | +8.8 | +8.6 | +5.1 | −1.9 |
| Middle (101 to 114) | +7.4 | −6.1 | +7.5 | −1.1 |
| Large (more than 114) | −5.2 | −2.4 | −6.0 | −1.3 |

On large maps `k20` trains more level 3s by game turn 14 than v043 does (0.73
a game against 0.46), each takes fewer cells (8.5 at once against 11.0), and
it is 5.7 cells and 6 of income behind at game turn 14 (the reference 1.8 and
1.3): early level 3s cost 20 a turn while there is still free land to claim.
On small maps it kills v043's level 3s at once 62% of the time (the
reference 53%), and theirs gain it 2.0 cells in three turns (3.6). Free land
runs out at different turns: about 34 free cells are left at game turn 9 on
small maps, 53 on middle ones and 68 on large ones.

Variants made from this, played on the fresh maps of seed 51 (200 pairs
each, against v043):

| Variant | `L3_FRONT` | `L3_OWN_FROM` | `L3_ENEMY_FROM` | Against v043 | Small / middle / large maps |
| --- | ---: | --- | --- | --- | --- |
| `k20` | 20 | always | always | +17.4 [−11.8, +46.8] | 0.0 / +8.6 / 0.0 |
| `kS110` | 20, maps of at most 110 cells | always | always | +10.4 [−15.9, +36.9] | −2.1 / +3.4 / +3.6 |
| `kN30` | 20 | 30 | 30 | +31.4 [+8.6, +54.4] | +6.8 / +5.2 / +1.4 |
| `kN20` | 20 | 20 | 20 | +29.6 [+8.7, +50.8] | +8.9 / +4.3 / −0.7 |
| `kD20` | 20 | never | always | +27.9 [+5.5, +50.4] | +4.8 / +6.0 / +1.4 |
| `kDN` | 20 | 30 | always | +20.9 [−3.5, +45.5] | +3.4 / +4.3 / +1.4 |

No timeouts, crashes or invalid answers. The map-size gate (`kS110`, built
in scratch code) did not hold on the fresh maps; gating by the free land left,
or counting the enemy's level 3s only, did as well as `k20` or better, without
its losses on large maps.

## Other signals

Asked by the owner on 2026-12-18: which other signals make the strategy work
better or worse, alone or with the map. A baseline of v043 against itself
(`v043b`) was played on the maps of seeds 31, 41 and 51 (+12.2, −1.7 and
−5.2), and each game's map and its state at game turn 7 (before the search
plays; the opening is the same) were measured. Elo of the variant over the
baseline on the same maps, 1,200 games of each:

| Signal | `k20` | `kN30` |
| --- | --- | --- |
| Waist (the fewest playable cells at one distance from the HQ): at most 3 / 4 to 5 / 6 or more | +53 / +12 / −27 | +64 / +59 / +17 |
| Free cells reach 30 (per map, in the baseline) by game turn 11 / 13 / 15 / later | +23 / +31 / −13 / +9 | +72 / +61 / +29 / +18 |
| Narrow maps (waist at most 3): red / blue | +33 / +73 | +53 / +118 |
| Wide maps: red / blue | −34 / +8 | +14 / +34 |
| Wide maps, territory outlook (Voronoi) at game turn 7: behind / level or ahead | −44 / +23 | +15 / +34 |

The playable cells, the room to grow at game turn 7 and the openness of the
map say about the same as the waist (they correlate at 0.6 to 0.7). The mine
spots near the middle, the chokes, the gold at game turn 7 and whether the
lands already touch showed no clear effect. As blue, v043's level 3s gain
4.4 cells in three turns against 6.8 as red; with the term, 7.3 and 7.7. Our
level 3s pay most against many enemy towers (7.7 to 9.7 cells in three turns
with more than 4, 0.4 to 2.2 with at most 2) and when our income is above 25.

Variants made from these, all against v043 on the fresh maps of seed 61, and
`kN30` on more maps:

| Variant | Change from `kN30` | Elo [95%] |
| --- | --- | --- |
| `kN30` | | +27.9 [+6.1, +49.9] (seed 31: +57.9 [+31.6, +84.8]; 41: +63.2 [+38.3, +88.9]; 51: +31.4) |
| `kN30W` | weight 30, 20 or 10 by the waist (at most 3, 4 to 5, more) | +26.1 [+5.1, +47.3] |
| `kN30I` | each side's level 3s count only while its income is at least 25 | −6.9 [−28.5, +14.6] |
| `kN30T` | each side's level 3s count only while the enemy has 3 active towers | +3.5 [−17.5, +24.5] |
| `kD20` | the enemy's level 3s only, always | seed 31: −3.5 [−30.4, +23.4]; 41: −3.5 [−28.6, +21.6] |

Against `pA`, `kN30` scores +43.7 [+15.0, +72.9] (seed 31), where v043
scores −6.9: the gate keeps the strategy's gain where it pays and drops its
losses on wide maps, and the gain is larger against an opponent that trains
more level 3s. No variant had a timeout, crash or invalid answer.

## Screening

On GitHub ([run 50243436501](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50243436501)),
against `ice-and-fire-v043` at CodinGame's speed and limits, on the run's own
maps, 1,600 pairs each. `kN30x15` and `kN30x30` are `kN30` with `L3_FRONT` 15
and 30; `kN20` and `kN40` gate both sides at 20 and 40 free cells; `kDN`
counts our level 3s from 30 free cells and the enemy's always.

| Experiment | Variant | Elo over ice-and-fire-v043 [95%] |
|---|---|---|
| E163 | control | +2.0 [-4.0, +7.9] |
| E163 | k20 | +18.5 [+9.1, +27.9] |
| E163 | kN20 | +26.8 [+19.2, +34.4] |
| E163 | kN30 | +28.7 [+20.5, +37.0] |
| E163 | kN40 | +26.8 [+18.2, +35.4] |
| E163 | kN30x15 | +29.6 [+21.2, +38.1] |
| E163 | kN30x30 | +15.9 [+7.3, +24.4] |
| E163 | kDN | +8.5 [-0.9, +17.8] |

No faults. The gates from 20 to 40 free cells and the weights 15 and 20 do about as well, the weight 30 less; `kN30`, the
variant best supported by the local runs, is the candidate,
`ice-and-fire-v044`. The owner asked for its SPRT and its submission to
CodinGame at once (2026-12-18).

## SPRT

On #495 at head `5e4fa7e2a`, at CodinGame's speed and real limit, in blocks
of 10 pairs over 8 runners, on the candidate's own seed 525045995925073127
(ADR 0066) ([run 50248134574](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50248134574)):
the smoke test against `random` won its 100 pairs; against
`ice-and-fire-v043`, accepted after 640 pairs (1,280 games), +23.9 [+10.5,
+37.4], LLR 4.03 (bounds ±2.94), 684 wins and 596 losses, pairs by v044's
points (0, 1, 2) 59, 478 and 103. No timeout, crash or invalid answer on
either side; slowest answers 902 ms (v044) and 896 ms (v043).

## Also tried, all against v043 (seed 31), all dropped

The tower wall counted only where the enemy cannot break it: `tw1`, frontier
cells guarded by a tower and out of the enemy's reach at its next turn (it
can pay for a level 3), −45.4 [−77.4, −14.2]; `tw1h`, those in its reach at
half, −27.9 [−58.2, +2.0]; `tw2`, no wall at all while the enemy has 30 gold
with its income, −45.4 [−76.2, −15.4]. With E160's `w4` and `w0`, any wall
weaker than v043's loses.

---
id: E125
date: 2026-11-29
pull_request: "#NN"
parent: ice-and-fire-v037
hypothesis: The cuts that surprise our search are mostly walls, lines of trainings across our land to an edge or the void that spend most of the opponent's gold; adding the most damaging such wall to the modeled replies, only when it spends 60% or more of the opponent's gold, makes the search guard against them and beats ice-and-fire-v037.
change: In the reply model (`Search::replies`), after the cuts, the best wall that spends at least `WALL_SPEND_PCT` (60) percent of the opponent's gold, found by `ice_and_fire_tactics::wall::walls_spending` with trainings only, after a move of a front unit, or after a move of any unit.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The owner asked (2026-11-29) whether our search misses devastating cuts.
In v036's 201 collected CodinGame games (its ranking games and test
games; `codingame-surprise` judged by v036's own search, with the wall
columns added on the branch `claude/ice-and-fire-wall-finder`; scratch
work of the session, not committed: the figures of this section are its),
57 replies of the opponent were worse for us than every modeled reply by
50 or more and cut our land or killed our units. They spent a median 83% of
the opponent's gold. Most were walls: a line of trainings across our land
to an edge or the void, often after a unit's move or a tower taken first.

A wall finder (`tactics/src/wall.rs`: the cheapest chain of trainings from
the opponent's active land to each cell, one bucket queue, a tower taken
first with a level-3 unit, optionally after one unit's move) explains them,
counting a miss as found when a wall of 60% or more of the opponent's gold
does as much damage:

| Moves before the wall | Full damage (of 57) | 75% of it or more | Median time |
| --- | ---: | ---: | ---: |
| None | 36 | 44 | 12 µs |
| A front unit | 44 | 52 | 26 µs |
| Any unit | 47 | 55 | 44 µs |

Such walls are not always played: when the opponent had less than 60
gold, it played the best wall 65 to 94% of the time; with more, 6 to 20%.
Over all positions, 24% of the walls the finder offers are played. E064
found that modeling more threats loses (wider cuts and cuts after a unit's
step gained nothing), so this experiment adds one reply only, and only a
wall that spends most of the opponent's gold, the kind the misses were.
The owner chose (2026-11-29, "All-in walls") to screen it.

## The change

On the branch `claude/ice-and-fire-e125-walls` (E124's branch, the wall
finder merged): in `bots/plan/src/search.rs`, the switches `WALLS` (`None`
leaves every answer as v037's; `Some(Moves::None)`, `Some(Moves::Front)`
or `Some(Moves::All)` add the wall) and `WALL_SPEND_PCT` (the least share
of the opponent's gold a wall spends to be added).

## Screening

Pending.

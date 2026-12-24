---
id: E125
date: 2026-11-29
pull_request: "#424"
parent: ice-and-fire-v037
hypothesis: The cuts that surprise our search are mostly walls, lines of trainings across our land to an edge or the void that spend most of the opponent's gold; adding the most damaging such wall to the modeled replies, only when it spends 60% or more of the opponent's gold, makes the search guard against them and beats ice-and-fire-v037.
short: "The opponent's best wall (a line of trainings across our land spending 60% or more of its gold) added to the modeled replies makes the search guard against the cuts it misses and beats `ice-and-fire-v037`"
change: In the reply model (`Search::replies`), after the cuts, the best wall that spends at least `WALL_SPEND_PCT` (60) percent of the opponent's gold, found by `ice_and_fire_tactics::wall::walls_spending` with trainings only, after a move of a front unit, or after a move of any unit, either always or only when the opponent has under 60 gold.
release: none
sprt: not run: no variant gained in two screenings
elo: none
pairs: none
full_time: none
screening: "lost or level in two screenings (trainings only −10.1, after a front unit's move −2.7, after any unit's move −5.3, against a poor opponent +0.9, at part weight −3.5 to +1.2; controls −3.0 and +6.3; 3,200 pairs each)"
decision: dropped
cg_rank: none
---

## Why

The owner asked (2026-11-29) whether our search misses devastating cuts.
In v036's 201 collected CodinGame games (its ranking games and test
games; `codingame-surprise` judged by v036's own search, with the wall
columns `wall` and `wall_moves`; scratch work of the session, not committed: the figures of this section are its),
57 replies of the opponent were worse for us than every modeled reply by
50 or more and cut 5 or more of our cells or killed units worth 20 or
more (10 a level). They spent a median 83% of the opponent's gold. Most were
walls: a line of trainings across our land to an edge or the void, often
after a unit's move or a tower taken first.

A wall finder (in the tactics crate on the experiment's branch, now
`review/src/wall.rs`: the cheapest chain of trainings from the opponent's
active land to each cell, one bucket queue, a tower taken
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

The owner then asked whether the experiment can gain much. The 57 misses
came in 47 games, of which we won 14 (30%), against 73 of the other 150
of the 197 games with a judged ply (49%); but in 21 of the 47 we were already behind before the first miss
(the search's expected value below 0) and lost all 21, and where we were
level or ahead we won 14 of 26. So the gain, if any, lies in those 26
games, some 13% of all: perhaps +5 to +15 Elo. The owner chose
(2026-11-29, "Add a poor-opponent variant") to screen, besides the
variants by moves, the wall after a front unit's move only against an
opponent with under 60 gold, where its guess is right most often.

## The change

On the branch `claude/ice-and-fire-e125-walls` (E124's branch, #423, with the
wall finder in the tactics crate): in `bots/plan/src/search.rs`, the switches `WALLS` (`None`
leaves every answer as v037's; `Some(Moves::None)`, `Some(Moves::Front)`
or `Some(Moves::All)` add the wall), `WALL_SPEND_PCT` (the least share of
the opponent's gold a wall spends to be added) and `WALL_GOLD_BELOW`
(walls are added only when the opponent has less gold than this; always
by default).

## Screening

Against `ice-and-fire-v037`, 3,200 pairs a variant, 4 shards, at
CodinGame's real limits
([run 46274941240](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46274941240)):

| Variant | Moves before the wall | Opponent's gold | Elo over v037 [95%] |
| --- | --- | --- | ---: |
| `control` | off | | −3.0 [−7.8, +1.7] |
| `none` | none | any | −10.1 [−16.1, −4.1] |
| `front` | a front unit | any | −2.7 [−9.4, +4.0] |
| `all` | any unit | any | −5.3 [−12.3, +1.7] |
| `front60` | a front unit | under 60 | +0.9 [−5.8, +7.5] |

Commits: `control` `c00cb0b`, `none` `3d757ff`, `front` `cd2866e`, `all`
`0db9f08`, `front60` `53eaa07`. Faults: one timeout of the control and one
of `none` (and one of v037 in `none`'s games) in 6,400 games each; no
variant's answers were slower than v037's (99th percentile within 0.4 ms
on every shard).

No variant beats the control by more than the noise: `front60` is +3.9
over it, inside both intervals; walls of trainings alone lose. As in E064,
modeling one more threat, even a likely one, costs about what it saves.

## The offline check

The owner then asked why the walls did not gain, and chose (2026-11-29,
"Offline check first") to replay the 57 missed positions, and 300 drawn
from v036's other plies, with the analysis builds of `control` and
`front` (`judge` and `surprise`, 600 tries, no deadline; scratch work of
the session, not committed). The real reply is replayed against each
build's own plan, as far as the rules accept its commands:

| Positions | Plan changed by the walls | Real reply's damage, control's plan / front's (median) | Front's plan better / worse against the real reply |
| --- | ---: | --- | --- |
| The 57 misses | 37 | 167 / 43 (of the 37) | 27 / 9 |
| 296 others (4 left out for an HQ-sized value) | 89 | | 48 / 27 |

So the search is able to answer a wall: in two misses out of three it
plays another plan, and that plan takes far less of the real reply's
damage. But it also changes its plan in 30% of ordinary positions, where
the control's own model scores the new plan a little lower (worse in 44,
better in 31). A real reply replayed against a plan it was not aimed at
flatters any changed plan, so these figures cannot weigh the two sides;
the screening does, and finds them even.

## Walls at part weight

The owner chose (2026-11-29, "Screen walls at part weight") one last
screening: the wall after a front unit's move counted at part of its
damage. The switch `WALL_WEIGHT_PCT` (100 by default) is the share of a
wall's damage beyond the plan's other replies that lowers the plan's score:
at 50, a wall 40 worse than every other reply costs the plan 20. Below 100
the deep steps (E118, E120) leave walls out, as they would count them in
full. With `WALLS` off the answers are the control's (`judge`, 300
positions, identical).

Against `ice-and-fire-v037`, 3,200 pairs a variant, 4 shards, at
CodinGame's real limits
([run 46277984208](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46277984208)):

| Variant | Weight | Opponent's gold | Elo over v037 [95%] |
| --- | ---: | --- | ---: |
| `control` | off | | +6.3 [+1.5, +11.1] |
| `f50` | 50% | any | −3.5 [−10.2, +3.3] |
| `f25` | 25% | any | −0.2 [−6.8, +6.4] |
| `f50g60` | 50% | under 60 | +0.7 [−6.1, +7.4] |
| `f25g60` | 25% | under 60 | +1.2 [−5.4, +7.8] |

Commits: `control` `9517643`, `f50` `0e75a5f`, `f25` `4cc9bf3`, `f50g60`
`05a4cff`, `f25g60` `03546b6`. Faults: one timeout of `f50` and three of
`f25g60` (one of v037 in `f25`'s games) in 6,400 games each.

The control, which plays as v037, scored +6.3 here and −3.0 in the first
screening: the noise of one 3,200-pair run. No variant beats it; the
lighter the weight, the closer to it, which is what removing the walls
would give.

The wall finder stays in the review crate (`review/src/wall.rs`), out of
the bot, with the surprise report's columns `wall`, `wall_moves` and
`wall_front` (the most cells a wall takes or cuts off with the opponent's
gold: trainings alone, after a move of any unit, after a move of a front
unit), for later studies of missed cuts.

## What was learned

- The search misses walls, and when it models them it finds plans that
  hold them: in two missed cuts out of three, another plan, which takes a
  quarter of the real reply's damage. The plans were not the gap.
- But modeling them costs as much as it saves, whatever the weight, the
  moves before the wall or the opponent's gold: the wall changes the plan
  in 30% of ordinary turns, and the games where a miss decides are about
  13% of all. As E064 found for wider cuts, a threat added to the reply
  model pays for itself only if it is both likely and rare, and no wall
  found here is both.

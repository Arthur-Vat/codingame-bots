---
id: E086
date: 2026-11-26
pull_request: "#388"
parent: ice-and-fire-v032
hypothesis: An opening whose plans meet an opponent playing at its turns and are ranked first by the fronts' centres they hold strongly (the enemy cannot take them at its next turn) wins the race to the areas of interest that v032 loses to zasmu in turns 1 to 6, without losing the fight on arrival, and beats ice-and-fire-v032.
short: "An opening that meets a playing opponent and ranks its plans by the fronts' centres held strongly beats `ice-and-fire-v032` (the race to the areas of interest lost to zasmu in turns 1 to 6)"
change: The opening's simulation lets the opponent play the opening's own rules at its turns, and a new ranking of its plans (`Order::Race`) puts first the fronts' centres held strongly; each setting at its v032 value is v032.
release: none
sprt: not run: no variant better than v032 in the 40-game study
elo: none
pairs: none
full_time: none
screening: "no variant reached the centre sooner or lost fewer middle cells than v032 in the 40-game study"
decision: dropped
cg_rank: none
---

## Why

In v032's 195 CodinGame games against zasmu (E085's entry, "The games
against zasmu"), v032, red in all of them, falls behind in the opening:
zasmu reaches the middle front's centre at game turn 7, a turn before
v032, having gained a step between turns 5 and 6, and leads by 3 cells and
11 in the Voronoi share at turn 7; v032's search scores its first turn
(turn 7) below 0 in 57% of the lost games. The opening plans turns 1 to 6
with an opponent that passes, and ranks its plans by our land, the centre
only as a tie-break. The owner (2026-11-26): build an opening that races
the opponent to the areas of interest, strong in the centre (no fight lost
right on arrival); show games first, and compare the lost fights in the
middle at game turns 6 to 10 with v032's.

## The change

- `opening/src/solo.rs`: `OPPONENT_PLAYS`, set by the bot: in the
  opening's simulation the opponent plays the opening's own rules (`econ`,
  v003's weights, the payback rule) at its turns rather than pass.
  `Order::Race { decay, middle, land_first }`: plans ranked by the fronts'
  centres ([`front_centres`]) held strongly (2 when the side holds one
  actively and the enemy cannot take it at its next turn, 1 when it can, -2
  when the enemy holds it; the middle front's `middle` times), then the
  active cells (or the land first), then as `Order::Central`.
- `bots/plan/src/main.rs`: `OPENING_RACE` (the middle's weight; 0 is
  v032's `Order::Central`), `OPENING_LAND_FIRST`, `OPENING_OPPONENT`.

## Games and screening

Variants (commits on the branch): race2 (`OPENING_RACE` 2, the opponent
playing, 5c1a975c1ba2), race1 (1, 6af082908bbe), race2-noopp (2, the
opponent passing, 04841120c54f), race2-land (2, the land first,
cdf18e780ddb), opp (v032's ranking, the opponent playing, 2a78a820bfd6).

Games on the owner's request, before any screening: each variant against
v032, and v032 against itself, on 20 maps (the six CodinGame maps of E080's
study and 14 of the repository's CodinGame seeds), both seats, at
CodinGame's limits, cut at game turn 12 (`one_map`, 24 plies); measured from
the bot's side (for v032 against itself, one of its sides), 40 games each:

| Bot | Middle cells lost, turns 6 to 10 | Plies losing 3+ middle cells | All cells lost, turns 6 to 10 | Steps to its middle centre, turns 5 / 6 / 7 | Holds it at turns 8 / 10 | Cells at turn 12, its / v032's |
| --- | --- | --- | --- | --- | --- | --- |
| v032 | 0.47 | 0.03 | 0.85 | 4 / 3 / 1 | 64% / 86% | 35.5 / 36 |
| race2 | 0.85 | 0.05 | 1.50 | 4 / 3 / 1 | 75% / 89% | 35 / 37 |
| race1 | 0.95 | 0.05 | 1.60 | 4 / 3 / 1 | 61% / 86% | 35 / 37.5 |
| race2-noopp | 0.60 | 0.00 | 1.05 | 4 / 3 / 1 | 72% / 81% | 36.5 / 37 |
| race2-land | 0.75 | 0.03 | 1.48 | 4 / 3 / 1 | 67% / 89% | 36 / 37.5 |
| opp | 0.90 | 0.03 | 1.50 | 4 / 3 / 1 | 58% / 83% | 36 / 36 |

The racing ranking does not reach the middle centre sooner (the steps are
v032's: the opening already goes to it as fast as its gold allows), and it
holds it more often at turn 8 (75% for race2 against 64%), but every
variant loses more middle cells at turns 6 to 10 than v032 (0.60 to 0.95
against 0.47 a game), the most those whose simulation lets the opponent
play: they are not stronger in the centre. Pictures of race2 beside v032
against itself, action by action: https://claude.ai/artifact/Esh6hC6nvscvnkxknci3xy.

### A unit that left the line

The owner (2026-11-26), on race2's game on map 925707781 (red): "unit 11
moves to (3, 9)": had it stayed, we would have been more solid; was that
considered? At game turn 10 (the search's turn) unit 11 stood on (3, 8) in
our line; the turn played was `BUILD TOWER 4 2; MOVE 1 4 4; MOVE 5 4 8;
MOVE 2 1 8; MOVE 11 3 9; TRAIN 1 6 4`. `explain` (the analysis build's
breakdown, extended here with `--moves` and `--played` to explain the moves
of the turn actually played), at 2,000 tries: without the move the turn
scores 10 less, at the end of our turn and after the opponent's answer the
search models: +8 for the cell taken, +4 for a band cell, -2 of shape.
Staying was the search's starting point; it kept the move. v032 answered
`MOVE 3 5 8; TRAIN 2 4 8; TRAIN 1 3 8; TRAIN 1 3 7`: its unit stepped next
to our line, a level-2 unit killed ours on (4, 8), a level-1 unit took the
cell unit 11 had left, and the last training cut (3, 9) off, where unit 11
died; 40 gold, its 14 and its income of 26. The search's replies miss this
kind: its cut finder chains trainings only, and E037's threat lets only
units of level 2 or more step first, where here a level-1 unit stepped
before the chain (as in 34% of the large surprises of E084's
`codingame-surprise`).

### Round 2: a supported centre, preferred

The owner (2026-11-26): be strong in the centre on arrival, but not as a
must. `Order::Race`'s `support`: a centre counts 2 only when the enemy
cannot take it at its next turn and one of our units stands next to it or
one of our towers on or next to it, 1 otherwise; with the land first, so
that the opening never gives up a cell for it. Variants: strong-land
(`OPENING_RACE` 2, the land first, `OPENING_SUPPORT`, the opponent passing,
742a650fcb24), strong-land1 (middle weight 1, 8a930525006a), strong-land-opp
(the opponent playing, 682d5038609c). The same 40 games each against v032:

| Bot | Middle cells lost, turns 6 to 10 [95%, bootstrap] | Games with a middle loss | All cells lost, turns 6 to 10 | Its centre lost, turns 6 to 10 | Holds it at turns 8 / 10 | Cells at turn 12, its / v032's |
| --- | --- | --- | --- | --- | --- | --- |
| v032 | 0.47 [0.17, 0.80] | 9 of 40 | 0.85 | 0% | 64% / 86% | 35.5 / 36 |
| race2 | 0.85 [0.53, 1.20] | 19 | 1.50 | 3% | 75% / 89% | 35 / 37 |
| race2-noopp | 0.60 [0.30, 0.93] | 13 | 1.05 | | 72% / 81% | 36.5 / 37 |
| race2-land | 0.75 [0.45, 1.07] | 17 | 1.48 | 3% | 67% / 89% | 36 / 37.5 |
| strong-land | 0.90 [0.53, 1.30] | 17 | 1.30 | 6% | 58% / 75% | 37 / 37.5 |
| strong-land1 | 0.80 [0.47, 1.15] | 17 | 1.32 | 0% | 58% / 78% | 36 / 37.5 |
| strong-land-opp | 0.75 [0.45, 1.07] | 17 | 1.40 | 0% | 67% / 92% | 36 / 36.5 |

No variant is stronger in the middle than v032 against itself: each loses
middle cells in 13 to 19 of its 40 games against v032's 9 (the means'
intervals overlap; 40 games are few). The support condition does not
change it, and the opening reaches the centre no sooner in any variant.
The fights lost in the middle come later, in the search's turns, and from
replies the search does not model (a unit's move, then a cut: the unit 11
case above), not from the opening's choice of plan.

## Result

Dropped: no variant reached the centre sooner or lost fewer middle cells than v032 in the 40-game study. What E083 to E088 taught is in
`research/2026-11-26-early-fights-lessons.md`.

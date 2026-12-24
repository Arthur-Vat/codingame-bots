---
id: E218
date: 2026-12-24
pull_request: "#510"
parent: ice-and-fire-v046
hypothesis: "A small network fitted on the scores that the search finds from a position tells apart the positions a plan leads to better than the hand-made evaluation, at the same cost in time, so the same search with it beats `ice-and-fire-v046`."
change: "The search's leaves are scored by `net.rs` (51 bitboards and 11 numbers, 64 hidden units updated by the cells that changed, 32 more, one output) in the place of `eval::eval`; a plan scored against no reply is scored once its turn has ended."
release: ice-and-fire-v047
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---
## Why

E110 to E217 moved the hand-made evaluation's constants, its linear fits and
the search's limits, for small gains at best. Much is left in the evaluation
itself: with leaves scored by a deeper search, whatever time it takes, the bot
gained +53.0 [+37.9, +68.2] (E175, `d8all`). A network that predicts what such
a search would find gets part of that at the cost of one evaluation.

## The network

It reads the start of a turn as the side to act sees it, with its HQ on cell 0:

- 51 bitboards: the land by owner and whether it is active, the units by level,
  the towers, mines and spots, the cells each side can take next turn (and what
  stands there), the cells the towers guard, the fronts, the tips and the inside
  of the land, the units with nothing to take next to them;
- 11 numbers: gold, income, the turn, the seat, the margin against each HQ's
  cheapest chain, the most one cut would take from each side.

A cell's weights are the sum of 8 products of a factor of the cell (one for the
two cells that mirror each other over the map's diagonal) and a factor of the
bitboard and unit, so that the network is 30,000 numbers rather than 470,000.
The sums of the 64 units are kept as 16-bit integers and updated by the cells
that differ from the last position scored in the same place: one place for each
reply of the memory, since its leaves differ by our plan alone (2.36 µs a leaf
with 16 places, 3.15 µs with one). Its weights take 9,672 characters, each
rounded to a multiple of a power of two that depends on how much its input
varies, then compressed (`cg_pack`); rounding them moves a score by 5 points
(root mean square over 13,179 leaves of a game).

The wins and the two threats the hand-made evaluation adds outside its sum stay
rules: the HQ that can be taken now, and the one that falls next turn.

## The data and the fit

598,000 games of the v046 search against itself at 150 to 450 tries a turn, on
maps of their own, with varied openings and some turns played at random: 37.2
million positions, those of the games and leaves that the climbs looked at,
each labelled with the score of a search from it (run 51477363796). The network
learns `tanh(score / 300)`, 60,000 steps of 4,096 positions, with one game in 25
held out (run 51482613547, line 2 of its batch). The programs and the workflow
that made both are on the branch `claude/ice-and-fire-e218-net`.

The fits tried, at 300 tries a turn against the hand-made evaluation (300 to 400
pairs each, in one process: at equal tries, not at equal time; the network's
turns took 1.05 to 1.3 times as long):

| Fit | Elo [95%] |
|---|---|
| on the games' results, alone, 0.5M positions | −322.7 |
| on the games' results, as a correction of the hand-made evaluation | −32.2 [−54, −10] |
| on the search's scores, alone, 0.24M positions | −83.8 |
| the same, 0.68M | −54.3 [−76, −32] |
| the same, 2.2M with several leaves of each search | −29.6 [−53, −6] |
| the same, with 1M positions of the network's own games, 3.2M in all | −8.7 [−33, +15] |
| 32 hidden units, 37.2M | +23.5 [+0.7, +46.5] |
| **64 hidden units, 37.2M (this one)** | +44.5 [+21.2, +68.3] |

The target matters most (the search's score, not the game's result), then the
number of positions. The chosen fit gained more with more tries: +67.4 [+48.8,
+86.5] at 1,000 tries for both, +33.7 [+15.0, +52.6] at 700 against 1,000 (600
pairs each).

## Screening

A local look, not on calibrated runners: the bundle against `ice-and-fire-v046`,
150 pairs, 4 games at a time, 50 ms a turn (seed 91; weights rounded a little
more coarsely, 7,816 characters): **+102.5 [+64.4, +143.1]**, no fault on either
side, answers at 44.4 ms for 99% of the turns against 43.7. The gain is larger
than at equal tries, on fewer pairs. The SPRT judges.

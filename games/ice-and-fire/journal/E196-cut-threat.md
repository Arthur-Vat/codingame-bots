---
id: E196
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v045
hypothesis: A side's units next to the enemy's land that the enemy cannot punish are worth what one of their steps would cut off; counting, for each side, the most active cells that one capture of the other's next turn would cut off from its HQ (the threatened cells' term counts only the cells taken) makes the search build such threats, meet the enemy's, and beat `ice-and-fire-v045`.
change: A new evaluation term, `CUT_THREAT_QUARTERS` quarters of a point for each cell of the most that one capture in a side's reach would cut off from the other's HQ, the other's less ours (0 in v045); and the review tool's `codingame-incursions` study.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

The owner (2026-12-19) saw zasmu keep units, level 2 in particular, inside
or against our land where we could not punish them and from where they had
several cells to enter, and asked to work in that direction, on our own
level-2 units and missed cuts, and on speed-ups that need not be exact.

## Study

`ice-and-fire-review codingame-incursions` replays the collected CodinGame
games and, for each side right after it played, looks at its units on its
active cells next to the enemy's land: whether the enemy can kill one this
turn (a unit of its own that beats it steps in, or a training that beats it
on its cell next to its land after one step of its movers, or one more
level-1 training), whether one capture of the enemy cuts it off, the enemy
cells it may enter, and the most active cells of the enemy one such step
would cut off (its threat). Over our and zasmu's games (collection at
`1e12cf29b`, game turns 1 to 40, 861,059 rows):

- Head to head, zasmu holds about twice our safe level-2 units in contact at
  game turns 10 to 19 (0.09 against 0.04 a turn at 10 to 13, 0.13 against
  0.07 to 0.09 at 14 to 19), and more level-2 units in contact (0.46
  against 0.27 at 10 to 13). Such units are rare on both sides.
- In a linear fit of a side's land four turns later on its land, gold,
  units and the measures, each cell its safe units in contact threaten to
  cut off goes with +1.1 to +1.5 cells (game turns 8 to 30), and with a
  win about 1 point of percentage more often; a unit of its own the enemy
  can cut off goes with −0.6 to −2.1 cells. The safe level-2 and level-3
  units themselves, apart from their threat, go with less land. These are
  associations in games, not causes: a side ahead may simply have more of
  both.

The threatened cells' term (E023, E037) counts the enemy cells a side can
take at its next turn, not the cells their capture would cut off, and the
shape term (E010) counts a side's joints and its largest possible cut,
whoever can reach them. Nothing counts the cut a side can actually make at
its next turn.

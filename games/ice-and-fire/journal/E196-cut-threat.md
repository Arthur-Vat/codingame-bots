---
id: E196
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v045
hypothesis: A side's units next to the enemy's land that the enemy cannot punish are worth what one of their steps would cut off; counting, for each side, the most active cells that one capture of the other's next turn would cut off from its HQ (the threatened cells' term counts only the cells taken) makes the search build such threats, meet the enemy's, and beat `ice-and-fire-v045`.
short: "Counting, for each side, the most active cells that one capture of the other's next turn would cut off from its HQ makes the search build and meet such threats, as zasmu's unpunishable units do, and beats `ice-and-fire-v045`"
change: A new evaluation term, `CUT_THREAT_QUARTERS` quarters of a point for each cell of the most that one capture in a side's reach would cut off from the other's HQ, the other's less ours (0 in v045); and the review tool's `codingame-incursions` study.
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "judged in E199's candidate"
decision: promoted (#499)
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

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045` at
CodinGame's speed and time, on the run's own maps; no faults on either side.
`CUT_THREAT_IDLE_PCT` is the share of the term counted for the side not to
act (100 counts both alike), `CUT_THREAT_UNIT_PCT` adds the training cost of
the units cut off.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50528142336 | control | none | 800 | −5.2 [−11.3, +0.9] |
| | ct2 | `CUT_THREAT_QUARTERS` 2 | 800 | −8.3 [−21.9, +5.3] |
| | ct4 | 4 | 800 | −3.5 [−17.1, +10.1] |
| | ct8 | 8 | 800 | −27.4 [−42.1, −12.9] |
| 50530650063 | ct4i0 | 4, idle side 0 | 800 | +10.9 [−3.1, +24.8] |
| | ct4u50 | 4, units at 50% | 800 | −59.6 [−74.7, −44.8] |
| | u100i0 | units alone at 100%, idle side 0 | 800 | −41.5 [−56.5, −26.6] |
| | ct4s1 | 4, `SHAPE` 1 | 800 | −2.6 [−16.9, +11.7] |
| 50532143270 | ct2i0 | 2, idle side 0 | 1,200 | +2.6 [−7.8, +13.0] |
| | ct4i0 | 4, idle side 0 | 1,200 | +9.3 [−1.9, +20.5] |
| | ct6i0 | 6, idle side 0 | 1,200 | −0.0 [−11.8, +11.8] |

Counting the side not to act loses or does nothing: its cut waits a turn,
while the side to act can meet it. Pricing the units cut off loses heavily.
With the idle side at 0, 4 quarters led twice (+10.9 in 800 pairs, +9.3 in
1,200), but 2 and 6 did not, so the peak may be partly noise.

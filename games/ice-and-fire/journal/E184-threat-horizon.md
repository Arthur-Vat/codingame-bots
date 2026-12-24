---
id: E184
date: 2026-12-19
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: Charging a position where the opponent could pay for its chain of trainings to our HQ within two of its turns makes the search see the HQ race a turn sooner, as a search one turn deeper does, and beats `ice-and-fire-v044`.
short: "Charging a position where the opponent could pay for its chain of trainings to our HQ within two of its turns makes the search see the HQ race a turn sooner, as a search one turn deeper does, and beats `ice-and-fire-v044`"
change: The plan bot's evaluation takes `TWO_TURN_THREAT` points from a side whose opponent cannot pay for its chain to the side's HQ at its next turn but could with one more turn's income (and, in one variant, adds them for the side's own such chance).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "below v044 in screening (p100 −55.6, p300 −91.1, p1000 −99.5, s300 −202.9, the pressure weight at 150 −30.9; 1,600 pairs each)"
decision: dropped
cg_rank: not reported
---

## Why

E175 measured the headroom of game turns 5 to 15: the deep step (E118, a whole search of
our next turn after each reply, about 2 s a turn, never playable on CodinGame) gains +41.0
over v044 there, +24.4 in turns 10 to 15 alone. To see what it sees, the deep step's
candidate rows of E155 (study run 49272006400: about 20,000 positions of v042's self-play,
8 candidates each, their score today and their deep score) were read again, by game turn.

The largest gaps between the teacher's choice and today's are HQ races. The shared
evaluation takes `WIN / 2` from the side to act when the opponent, after its next start of
turn, could pay for a chain of trainings to its HQ; before that, it counts only the
pressure term (the margin, at most 200, linear). In turns 10 to 15, in 331 of 11,971
positions (2.8%), today's choice has a deep score below −400,000 (the threat stands after
our next turn whatever we play) while the teacher's choice is above; in turns 16 to 25,
161 of 3,385 (4.8%). In most of them today's worst leaf showed no threat at all: the deep
step sees the threat a turn sooner. The reverse also happens, less often (90 and 62
positions): a plan today's search scores as losing the HQ that the deep step finds safe.

This term puts the step between "too far to pay" and "can pay next turn" into the
evaluation: a side that could pay for its chain at its turn after next, with one more
turn's income banked, but not at its next, costs the other side a fixed number of points.

## Variants

All against v044, the run's own maps.

| Variant | `TWO_TURN_THREAT` | Other |
|---|---|---|
| p100 | 100 points, the opponent's chance only | |
| p300 | 300, the opponent's only | |
| p1000 | 1,000, the opponent's only | |
| s300 | 300, both sides' | |
| pr150 | none | the pressure term's weight 150 (v044: 97) |

## Screening

[Run 50470073439](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50470073439), 1,600 pairs per variant over 2 shards, the run's own maps, no faults on either side.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E184 | p100 | −55.6 [−64.3, −47.0] |
| E184 | p300 | −91.1 [−100.6, −81.7] |
| E184 | p1000 | −99.5 [−109.2, −89.9] |
| E184 | s300 | −202.9 [−215.8, −190.6] |
| E184 | pr150 | −30.9 [−41.8, −20.1] |

Every variant loses, and the loss grows with the charge: the bot already pays the HQ's
defence as much as it should, or more. A fixed charge whenever the opponent is one income
away from a chain to our HQ acts in far more positions than the races that the deep teacher
loses, and the pressure term at 150 loses as well. Crediting our own one-income chances too
(s300) loses most. The HQ races that the deep step sees are not answered by a static
charge. Dropped; E186 measures the pressure weight both ways, in a designed experiment.

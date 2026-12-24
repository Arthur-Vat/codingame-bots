---
id: E204
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: At the search's leaves, which follow the opponent's reply with us to act, the threats term counts in full the cells of ours that the opponent's level-2 and level-3 units could take at its next turn, even when we can take their cells first; counting those cells less makes the search less afraid of units it can punish, and of the level-2 incursions it can answer, and beats `ice-and-fire-v046`.
short: "At the leaves, counting less of the threats of the opponent's units that we can take first beats `ice-and-fire-v046`"
change: "`KILLABLE_MOVER_PCT`: the share of the threats term for the cells of the side to act that the other side reaches only through its movers on cells the side to act can take; 100 before E204, screened at 0, 50 and 75; 50 in v046 (E211)."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "km50 +5.6 against v046 (800 pairs); +25.7 against v045 (E209)"
decision: promoted (#499)
cg_rank: none
---
## Why

The owner asked to work on level-2 units within the campaign. The threats
term (E023, E037) costs a side `THREAT_QUARTERS` quarters of a point for
each of its active cells the other side can take at its next turn, its
units of level 2 and 3 moving first. At a leaf, the side to act moves
before the other side's threats come due: a unit of the other side on a
cell the side to act can take (by moving a stronger unit there or training
one) may be gone by then, and its threats with it, while the kill threat
(E199) already credits the side to act for being able to take it.

## Change

`eval.rs`: `killable_relief` finds the movers of the side not to act on
cells the side to act can take at its turn, floods that side's reach again
without them, and gives back `100 - KILLABLE_MOVER_PCT` percent of the
threats term for each active cell of the side to act that only those movers
reach. At 100 (the default) it returns before any search: the answers on
the 40 positions of the time bank are those of v046. At 0, 23 of the 40
answers change and the search takes 5.1% more instructions (2,527.4 M
against 2,404.7 M); at 50, 21 change.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v046` (the
candidate's file on the experiment's branch) at CodinGame's speed and time,
on the run's own maps.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50553701484 | km0 | `KILLABLE_MOVER_PCT` 0 | 800 | −5.2 [−17.9, +7.5] |
| | km50 | `KILLABLE_MOVER_PCT` 50 | 800 | +5.6 [−6.7, +18.0] |
| | km75 | `KILLABLE_MOVER_PCT` 75 | 800 | −0.4 [−12.0, +11.1] |

No faults. None stands clear of v046; leaving the threats of such movers
out altogether (km0) trails, counting them at half leads by a little. km50
goes on into E205's screening, with E202's leads.

With E207's two reply climbs (run 50560065435, 1,600 pairs each, against
`ice-and-fire-v046`), this experiment's changes add nothing: two climbs
alone +21.3 [+11.4, +31.3], with them +15.0 to +17.6. Set aside then.

Against `ice-and-fire-v045`, the SPRT's baseline, the half count led again
(E209: km50 +25.7 against the candidate's +18.0), and it goes into
`ice-and-fire-v046` with E211's rko2.

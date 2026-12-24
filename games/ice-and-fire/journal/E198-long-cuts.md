---
id: E198
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v045
hypothesis: zasmu makes the cuts that need more than 5 trainings about twice as often as we do; letting our search's root, and the opponent's replies, find such longer cuts makes fewer of them missed and fewer of theirs unforeseen, and beats `ice-and-fire-v045`.
short: "zasmu makes the cuts that need more than 5 trainings about twice as often as we do; letting our root, and the opponent's replies, find such longer cuts beats `ice-and-fire-v045`"
change: `ROOT_CUTS`, the cut finder's length and limit for the macro cuts of our search's root (5 and 4 in v045, as everywhere), and `REPLY_CUT_EXTRA` (E117), cells added to the length of the opponent's cuts in its replies (0 in v045), screened at 1 and 2.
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

The owner (2026-12-19) asked, among other things, to work on missed cuts.
`ice-and-fire-review codingame-incursions` (E196) also writes, for the side
to act at each turn, the most active cells of the enemy that a cut of at
most 5 trainings it can pay would cut off (the cut finder at length 5, as our
root's macro cuts, and limit 8, where our root keeps 4), the same at length 7 and limit 16, and
the enemy's active cells it took that turn. Over the collected CodinGame
games (collection at `1e12cf29b`), head to head:

- zasmu has a cut of 4 cells or more within reach more often than we do: 64%
  of its turns against 45% of ours at game turns 13 to 20, 79% against 35%
  at 21 to 40.
- When a cut of length 7 cuts off at least 3 cells more than any of length
  5, zasmu takes at least as many of the enemy's active cells as that cut
  that turn 16% to 27% of the time, we 7% to 15% (by game-turn band).

The first is a matter of position (the units E196 counts), the second of
search: our root only offers cuts of at most 5 trainings, 4 of them.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045` at
CodinGame's speed and time, on the run's own maps; no faults on either side.
`rc7` is `ROOT_CUTS` (7, 8), `rc8` (8, 12); `rx1` and `rx2` are
`REPLY_CUT_EXTRA` 1 and 2; `cl48` and `cl56` are E197's `MAX_CLIMBS`.

| Run | Variant | Pairs | Elo [95%] |
|---|---|---:|---|
| 50531496957 | rc7 | 800 | +6.5 [−3.4, +16.5] |
| | rc8 | 800 | +7.8 [−3.0, +18.7] |
| | cl48rc7 | 800 | +11.7 [−0.4, +23.9] |
| | cl48rc8 | 800 | +5.2 [−7.7, +18.1] |
| 50532925167 | rx1 | 800 | −0.0 [−7.9, +7.9] |
| | rx2 | 800 | +10.0 [+2.0, +18.0] |
| | cl56rc7rx2 | 800 | +9.6 [−1.7, +20.8] |
| | cl56rc8rx2 | 800 | +20.0 [+8.1, +32.0] |

Each change leads a little alone; together with more climbs, (8, 12) at the
root and 2 more cells in the replies led by +20.

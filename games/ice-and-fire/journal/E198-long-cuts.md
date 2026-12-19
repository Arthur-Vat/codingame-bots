---
id: E198
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v045
hypothesis: zasmu makes the cuts that need more than 5 trainings about twice as often as we do; letting our search's root, and the opponent's replies, find such longer cuts makes fewer of them missed and fewer of theirs unforeseen, and beats `ice-and-fire-v045`.
change: `ROOT_CUTS`, the cut finder's length and limit for the macro cuts of our search's root (5 and 4 in v045, as everywhere), and `REPLY_CUT_EXTRA`, cells added to the length of the opponent's cuts in its replies (0 in v045).
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

The owner (2026-12-19) asked, among other things, to work on missed cuts.
`ice-and-fire-review codingame-incursions` (E196) also writes, for the side
to act at each turn, the most active cells of the enemy that a cut of at
most 5 trainings it can pay would cut off (the cut finder at length 5 and
limit 8, as our root's macro cuts), the same at length 7 and limit 16, and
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

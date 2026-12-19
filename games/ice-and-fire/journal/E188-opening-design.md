---
id: E188
date: 2026-12-19
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: A designed experiment on 15 constants of the opening, the handover to the search and the evaluation's level-1, mine and idle terms, all moved at once, measures each one's effect on game results, and the constants moved along the measured effects beat `ice-and-fire-v044`.
change: Each run of the design sets 15 constants of the plan bot to a low or a high level around v044's.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

The third of E186's and E187's designs, for the constants that shape game turns 1 to 15 and
that the other two leave out: the opening's plans (E010, E034, E051, E056, E095), the game
turn at which the search takes over (E067), the level-1 cap (E141), the mines' bonus (E033,
E058) and the idle units' charge (E060). Each won a one-at-a-time screening against an older
release; the search has changed much since.

## Design

| Factor | Constant | Low | v044 | High |
|---|---|---|---|---|
| 1 | `OPENING_TURNS` | 8 | 9 | 10 |
| 2 | `OBJECTIVE.cells` | 2 | 3 | 4 |
| 3 | `OBJECTIVE.income` | 0 | 1 | 2 |
| 4 | `OBJECTIVE.reach` | 4 | 6 | 8 |
| 5 | `OBJECTIVE.cut` | 1 | 2 | 3 |
| 6 | `ORDER`'s cap | 6 | 8 | 11 |
| 7 | `OPENING_CROWD` | 1 | 2 | 3 |
| 8 | `OPENING_HORIZON` | 16 | 18 | 20 |
| 9 | `HANDOVER_TURN` | 6 | 7 | 8 |
| 10 | `SPAWN_FROM` | 8 | 9 | 11 |
| 11 | `L1_FREE` | 4 | 5 | 6 |
| 12 | `L1_OVER` | 4 | 6 | 9 |
| 13 | `MINE_PER_CELLS` (and the early mines', which equals it) | 3 | 4 | 5 |
| 14 | `EARLY_MINE_BONUS` | 4 | 6 | 8 |
| 15 | `IDLE_STEP` | 1 | 2 | 3 |

32 runs, the same resolution IV design as E187 (the 16 × 16 Sylvester Hadamard matrix's
columns 1 to 15, then folded). Two controls at v044. Each run plays 400 pairs against
`ice-and-fire-v044` on one runner, on the same maps (seed 188). The analysis is E186's.

---
id: E175
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: Game turns 5 to 15, from the opening's end to the first trades, decide much of a game against bots of our level; a much stronger search in those turns alone, the rest unchanged, beats ice-and-fire-v044 by a wide margin. The gain measures how much a better play of that phase can be worth, and which part of it carries the gain.
change: E118's deep step (8 candidates, 2,000 ms a turn at CodinGame's time scale) only in the game turns of `DEEP_TURNS`; offline, a measure. On this branch only, the screening gives every bot 2,050 CodinGame milliseconds more, told to none.
release: none
sprt: not run: a measure, offline
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) to work on the game's turns 5 to 15 at several levels, expecting a strong gain against our bot from that phase alone. Before choosing where, this measures how much the phase holds. E117 found that time alone buys little (ten times the time and caps, the whole game: +23 Elo over v034), and E118 that depth buys much (the deep step, the whole game: +93 over v034, +84 over v042).

## Variants

All against v044, 800 pairs each, the run's own maps.

| Variant | `DEEP` | `DEEP_TURNS` | Shards |
|---|---|---|---|
| d8p | 8 | 5 to 15 | 4 |
| d8a | 8 | 5 to 9 | 2 |
| d8b | 8 | 10 to 15 | 2 |

## First screening: not a measure

Run [50401162654](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50401162654), on the run's own maps, tolerance 1,664 ms at time scale 0.807. No faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E175 | d8p | +6.5 [-1.5, +14.5] |
| E175 | d8a | -1.7 [-9.4, +5.9] |
| E175 | d8b | -3.0 [-11.1, +5.0] |

The deep step seldom ran. d8a's slowest answer was the first turn's, as the baseline's (514 ms): v044's lean deep step in free time (E120) comes first in `think_in` whenever today's search ends before its limits, which it does in most early turns, and the deep step then does not run. E118 measured the deep step before the lean one existed. The fix leaves the lean step out of the turns where the deep step runs; the second screening adds the deep step in every turn (d8all) as the whole game's reference.

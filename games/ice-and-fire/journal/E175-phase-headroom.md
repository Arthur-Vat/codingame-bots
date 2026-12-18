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

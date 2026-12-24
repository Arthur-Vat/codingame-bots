---
id: E175
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: Game turns 5 to 15, from the opening's end to the first trades, decide much of a game against bots of our level; a much stronger search in those turns alone, the rest unchanged, beats ice-and-fire-v044 by a wide margin. The gain measures how much a better play of that phase can be worth, and which part of it carries the gain.
short: "Our search made much stronger (E118's deep step) in game turns 5 to 15 only beats `ice-and-fire-v044` by a wide margin: how much the phase holds"
change: E118's deep step (8 candidates, 2,000 ms a turn at CodinGame's time scale) only in the game turns of `DEEP_TURNS`; offline, a measure. On this branch only, the screening gives every bot 2,050 CodinGame milliseconds more, told to none.
release: none
sprt: not run: a measure, offline
elo: none
pairs: none
full_time: none
screening: "a measure; one turn deeper in game turns 5 to 15 is worth about +41 over v044 (d8all, every turn, +53.0)"
decision: "dropped: a measure"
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

## Second screening

Run [50405154143](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50405154143), 800 pairs per variant over 4 shards, the run's own maps, the lean step left out of the deep turns, 2,050 ms of extra tolerance a turn (time scale) on this branch only. No faults on either side; the variants' slowest answers 1,895 to 2,583 ms, the baseline's 582 to 798 ms.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E175 | d8p (game turns 5 to 15) | +41.0 [+26.4, +55.8] |
| E175 | d8a (5 to 9) | +3.9 [−10.8, +18.6] |
| E175 | d8b (10 to 15) | +24.4 [+12.2, +36.6] |
| E175 | d8all (every turn) | +53.0 [+37.9, +68.2] |

A search one turn deeper in game turns 5 to 15 alone is worth about +41 over v044, about three quarters of what it is worth in every turn. Most of it lies in turns 10 to 15 (+24); turns 5 to 9 alone are level. The two halves add up to less than the whole phase (+28 against +41), within the intervals. This is the headroom of the phase: the deep step takes about 2 s a turn and can never play on CodinGame, so it is a target for changes that fit in 50 ms, not a candidate.

Dropped as a change: a measure of the phase's headroom, which E176 to E178 followed. The code stays reachable on `claude/archive` (ADR 0065).

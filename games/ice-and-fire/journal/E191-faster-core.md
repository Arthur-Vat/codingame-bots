---
id: E191
date: 2026-12-19
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: A second round of exact speed-ups, on E189's stack, makes the search faster again with the same answers, which E156 values at about 5 Elo for every 10% once the search's caps grow with it.
short: "A second round of exact speed-ups, on E189's stack, makes the search faster again with the same answers, which E156 values at about 5 Elo for every 10% once the search's caps grow with it"
change: The engine's small `State` accessors are marked `#[inline]`; nothing else held up.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "the one speed-up found (inlined engine accessors, 9% on cargo builds) does nothing in a bundle, which is one crate"
decision: dropped
cg_rank: none
---

## Why

E156 measured what time is worth to the search: twice the time and caps about +38 Elo, half
the time about −62. E157 and E182 made it about 30% and 21% faster with the same answers. A
callgrind profile of E189's stack on 12 positions of the speed bank put the evaluation at
49% of the work (the cost floods of `margin_and_reach` 17%), the engine's `apply` at 24%, the
generation of actions at 16% and the cuts at 11%.

## What was done

An `implementer` agent looked for exact speed-ups on the branch
`claude/ice-and-fire-e191-faster-core`, each checked to answer as the stack on the 200
positions of the speed bank at 600 and 2,000 tries.

One held: `#[inline]` on 18 one-line accessors of the engine's `State` (`adc2373e1`), about
9% faster on the speed bank (medians of 7 interleaved runs, 748.6 to 679.8 ms) and 5.7% fewer
instructions. It helps only builds of the workspace's crates, though: a bot pasted on
CodinGame, and the screenings' bundles, are one crate, where the compiler inlines these calls
already. Tried and given up: a fused popcount, incremental income in `apply`, a table for
`joined_around`, a faster `can_enter`, `#[inline]` on the tactics' helpers, a cache for
`reach_and_cost` (13% hits), and larger evaluation caches (faster on warm repeats, slower
on a first search).

## What was learned

The profile is now flat: the largest item, the cost flood, is 15% of the work. More speed
needs a change of method, not of code (an evaluation that floods less, or a search that
evaluates fewer positions), and those can change the answers. Dropped: the bot plays on
CodinGame exactly as without it.

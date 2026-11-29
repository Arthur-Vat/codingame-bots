---
id: E124
date: 2026-11-29
pull_request: "#423"
parent: ice-and-fire-v036
hypothesis: The same search with about a quarter fewer instructions, and every answer unchanged, gets more tries and more free time for E120's deep step in each turn of CodinGame's time, and with E122's earlier stop of that deep step beats ice-and-fire-v036.
change: Three changes that leave every answer as it was (the units of a level read as one bitboard, each side's chain to the enemy HQ and the cells it can take next turn found by one search, each such search stopped where its answer can no longer change), and E122's `m4`, the free-time deep step ending 4 ms before the turn's limit.
release: ice-and-fire-v037
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

E120 found that depth in the time today's search leaves unused pays, so a
faster search gives it more; E100 had made v033's search 45% cheaper with
the same answers and gained +32.7. The owner chose (2026-11-29, "Faster
search") exact-answer speedups, measured first, then (2026-11-29, "Keep
optimizing first") to aim for a quarter before making the candidate with
E122's `m4`, which the owner had chosen to carry into the next release.

A profile of v036's search with callgrind (40 positions of a bank drawn
from 2,400 arena games of E121's variant against v035, 600 tries each:
5.60 billion instructions): the evaluation took 64%, of which the
lookups of each unit's level about 16%, the chain of trainings to the
enemy HQ 15% and the shape term's cut cells 10%.

## The change

On the branch `claude/ice-and-fire-e124-faster`:

1. **Units by level as bitboards.** `State::units_of_level` (engine)
   returns the engine's bitboard of the units of a level; the movers, the
   material parts, the debt, the strong, idle and stuck units, the cut
   search's holdings and the chain's first step read it rather than each
   unit's level: 5.60 to 4.82 billion instructions.
2. **One search for each side's margin and reach.** The evaluation
   searched each side's chains twice, to the enemy HQ for its margin
   (pressure and standing threat) and for the cells it can take next turn,
   from the same units (level 2 and up); `reach_and_cost` finds both in one
   flood.
3. **Each search stopped where its answer stops mattering.** A margin
   below -200 counts as -200 in the pressure term and as nothing in the
   standing threat, so the margin's chain is searched only up to that cost
   (a margin beyond is `i64::MIN`, as for no chain); the check that the
   opponent can take our HQ stops at the opponent's gold. With 2, 4.82 to
   4.29 billion.

In all, 5.60 to 4.29 billion instructions for the same searches (-23%).
And E122's `LEAN_MARGIN_US` at 4,000: the free-time deep step ends 4 ms
before the turn's limit (screened at -2.4 [-8.3, +3.5] against v036, for
fewer CodinGame timeouts; [E122](E122-budget.md)).

## Checks

- The same answers (`speed --expect`, 600 tries) on all 2,000 positions of
  the bank, after each change.
- A new test compares the bounded and joint chain searches with the
  separate ones on 80 random positions, for budgets and limits of every
  kind (negative, multiples of 10 and not).

## SPRT

Pending.

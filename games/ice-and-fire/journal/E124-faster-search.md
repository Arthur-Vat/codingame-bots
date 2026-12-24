---
id: E124
date: 2026-11-29
pull_request: "#423"
parent: ice-and-fire-v036
hypothesis: The same search with about a quarter fewer instructions, and every answer unchanged, gets more tries and more free time for E120's deep step in each turn of CodinGame's time, and with E122's earlier stop of that deep step beats ice-and-fire-v036.
short: "The same search about a quarter cheaper, every answer unchanged, with E122's deep step ending 4 ms early, beats `ice-and-fire-v036` (candidate `ice-and-fire-v037`)"
change: Three changes that leave every answer as it was (the units of a level read as one bitboard, each side's chain to the enemy HQ and the cells it can take next turn found by one search, each such search stopped where its answer can no longer change), and E122's `m4`, the free-time deep step ending 4 ms before the turn's limit.
release: ice-and-fire-v037
shipped_with: E126
sprt: accepted
elo: +8.2 [+2.1, +14.3]
pairs: 3440
full_time: +8.2 [+2.1, +14.3]
screening: "SPRT on #423 at `8edd7b8`"
decision: promoted (ADR 0062)
cg_rank: shipped in ice-and-fire-v037 with E126, whose entry records its rank (Legend, 2nd of 93, score 33.21, 2026-11-30)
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

Accepted on the pull request against `ice-and-fire-v036`
([run 46269457433](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46269457433),
at 8edd7b8), each runner calibrated to CodinGame's speed and real limit, in
blocks of 10 pairs over 8 runners:

```
Smoke test against ice-and-fire-random: 200 wins in 200 games, no fault.
ice-and-fire-v037 vs ice-and-fire-v036: 6880 games, 3440 complete pairs
  ice-and-fire-v037: 3521 wins, 0 draws, 3359 losses (score 51.2%)
  Elo of ice-and-fire-v037 over ice-and-fire-v036: +8.2 [+2.1, +14.3] (95%, from pairs)
  pairs by ice-and-fire-v037's points (0, 1/2, 1, 3/2, 2): [432, 0, 2495, 0, 513]
  ice-and-fire-v037 faults: 8 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v036 faults: 2 timeouts, 0 crashes, 0 invalid answers
  slowest answer: ice-and-fire-v037 425.0 ms, ice-and-fire-v036 427.9 ms
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 3.31 (bounds -2.94, 2.94) after 3440 pairs
Verdict: ACCEPTED: ice-and-fire-v037 is stronger than ice-and-fire-v036
```

A first run at 81877e3, with the same release file (the later commits
changed a test, a doc comment and so the readable copy), had accepted
after 880 pairs: +19.8 [+7.7, +31.8], with 3 timeouts of v037 and 1 of
v036
([run 46267173946](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46267173946)).
Over both runs v037 timed out 11 times and v036 3 times, in about 8,600
games each: within the 1% the SPRT allows, but the wrong way for a change
that includes `m4`; the owner chose (2026-11-29, "Find the timeouts, then
E125") to find why before the next experiment.

## Waiting

Below +15 Elo, so not released alone ([ADR 0062](../../../docs/adr/0062-small-gains-wait-for-the-next-release.md)):
the SPRT above tested `ice-and-fire-v037` as built by pull request #423
at its head commit `8edd7b8`; the next experiment (E125, walls in the
opponent's reply model) builds on it, and a combined release takes that
number. E125 was dropped; E126 (the search a further tenth cheaper, every
answer unchanged) followed and remade `ice-and-fire-v037` with E124
([E126](E126-faster-again.md)). The combined release was accepted against
`ice-and-fire-v036` at +10.9 [+2.2, +19.5] after 2,080 pairs and ships as
`ice-and-fire-v037`.

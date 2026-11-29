---
id: E126
date: 2026-11-29
pull_request: "#423"
parent: ice-and-fire-v036
hypothesis: v037's search (E124) a further tenth cheaper, every answer unchanged, gets more tries in each turn of CodinGame's time; with E124 in the same release (ADR 0062), it beats ice-and-fire-v036.
change: Four changes that leave every answer as it was (the replies of a plan's end position found once for every plan that ends there, the greedy reply's lethal search stopped once every cell left costs more than the gold, a larger cache of the shape term, and only the mover's income recomputed after a command that leaves the opponent's land and units as they were), on E124's v037.
release: ice-and-fire-v037
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

E124 made v036's search 23% cheaper with the same answers and was
accepted at +8.2, below the +15 that ships alone (ADR 0062). After E125
(walls in the reply model) was dropped, the owner chose (2026-11-29, "More
search speed") to continue E124's work, then (2026-11-29, "Cache replies
by end state") to try the largest block of the search, the replies built
for each plan, with answers unchanged.

A profile of v037's search with callgrind (the 40 positions of E124's
bank, 600 tries each: 4.29 billion instructions): the evaluation took 54%
of the time, the replies found for each plan 45%. 14% of the plans whose
replies were searched ended in the same position as a plan before them,
mostly the same commands in another order.

## The change

On the branch `claude/ice-and-fire-e126-faster` (from E124's branch at
`6527076`, then moved onto it, #423):

1. **The replies of an end position found once.** A plan whose end
   position (`State::same_position`, a new engine method: every field but
   the marks of the active cells) is that of a plan whose replies were
   searched takes those replies, which depend on the position alone; the
   memory of replies is updated with them as before: 4.07 to 3.81 billion
   instructions.
2. **The greedy reply's lethal search stops early.** The policy's cheapest
   chain to the enemy HQ (used by the greedy turn among the opponent's
   replies) stops once every cell left costs more than the gold, since the
   HQ then does too.
3. **A larger cache of the shape term,** 32,768 slots rather than 4,096:
   12% fewer searches of the joints.
4. **One income after most commands.** The engine recomputes only the
   mover's income after a command that takes no cell of the opponent's.

With 2 to 4, 4.29 to 4.07 billion; in all, 4.29 to 3.81 billion
instructions (-11%) for the same searches. Two other attempts were
slower or changed nothing and were left out: stopping the shape term's
flood once a cell proves not to be a joint (most candidates are joints,
and the check cost more than it saved), and a lower bound before the
tower variants of the chain to the HQ (it never cut one).

## Checks

- The same answers (`speed --expect`, 600 tries) on all 2,000 positions of
  E124's bank, against v037's own build, after each change.
- The engine's, the policy's, the tactics' and the plan bot's tests, and
  two new engine tests after the rules review: both incomes against the
  rules' formula after every command that succeeds in random games of every
  league, with random commands added, and blue's income right after red's
  cut in `a_capture_that_cuts_territory_kills_the_units_there_at_their_owners_turn`.
  Both fail when the opponent's income is never recomputed, which no test
  caught before.

## Release

`ice-and-fire-v037` is made again from this code (91,227 characters): E124
and E126 together, under E124's number, which no release had taken yet
(ADR 0062). The owner chose (2026-11-29, "Combined v037, SPRT vs v036") to
skip a screening of E126 alone, too small to see, and to run the SPRT of
the combined release against `ice-and-fire-v036` on #423.

## SPRT

Pending.

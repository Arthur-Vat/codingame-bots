---
id: E126
date: 2026-11-29
pull_request: "#423"
parent: ice-and-fire-v036
hypothesis: v037's search (E124) a further tenth cheaper, every answer unchanged, gets more tries in each turn of CodinGame's time; with E124 in the same release (ADR 0062), it beats ice-and-fire-v036.
short: "v037's search (E124) a further tenth cheaper, every answer unchanged, with E124 in the same release, beats `ice-and-fire-v036` (candidate `ice-and-fire-v037`, ADR 0062)"
change: Four changes that leave every answer as it was (the replies of a plan's end position found once for every plan that ends there, the greedy reply's lethal search stopped once every cell left costs more than the gold, a larger cache of the shape term, and only the mover's income recomputed after a command that leaves the opponent's land and units as they were), on E124's v037.
release: ice-and-fire-v037
sprt: accepted
elo: +10.9 [+2.2, +19.5]
pairs: 2080
full_time: +10.9 [+2.2, +19.5]
screening: "accepted in the combined v037 with E124; SPRT on #423 at `5d9bc9d`"
decision: promoted
cg_rank: Legend, 2nd of 93 (2nd of 936 overall), score 33.21, ranking ended 2026-11-30: submitted through the API on the owner's approval, after three test games against the default bot (submission 41852465); none of its 168 ranking games lost to a timeout of ours (v036: 3 of 160)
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

The combined release (E124 and E126) against `ice-and-fire-v036`, accepted
on the pull request
([run 46298340627](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46298340627),
second attempt, at 5d9bc9d), each runner calibrated to CodinGame's speed
and real limit, in blocks of 10 pairs over 8 runners:

```
Smoke test against ice-and-fire-random: 200 wins in 200 games, no fault.
ice-and-fire-v037 vs ice-and-fire-v036: 4160 games, 2080 complete pairs
  ice-and-fire-v037: 2145 wins, 0 draws, 2015 losses (score 51.6%)
  Elo of ice-and-fire-v037 over ice-and-fire-v036: +10.9 [+2.2, +19.5] (95%, from pairs)
  pairs by ice-and-fire-v037's points (0, 1/2, 1, 3/2, 2): [319, 0, 1377, 0, 384]
  ice-and-fire-v037 faults: 15 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v036 faults: 14 timeouts, 0 crashes, 0 invalid answers
  slowest answer: ice-and-fire-v037 291.8 ms, ice-and-fire-v036 297.8 ms
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 2.99 (bounds -2.94, 2.94) after 2080 pairs
Verdict: ACCEPTED: ice-and-fire-v037 is stronger than ice-and-fire-v036
```

Two runs before it passed the strength bound and were rejected for
timeouts over the 1% cap, of both bots: at 273385e (the same minified
release), +21.3 [+7.9, +34.9] after 880 pairs, with 33 timeouts of v037
and 38 of v036 in 1,760 games
([run 46296929595](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46296929595));
at 5d9bc9d's first attempt, +26.7 [+10.4, +43.2] after 560 pairs, with 26
and 17 in 1,120 games. GitHub's runners that evening were two to four
times faster than those ADR 0048 measured (time scales 0.22 to 0.46 rather
than about 0.82), which scales the tolerance down to 3 to 6 ms; in the
second run's games the timeouts of both bots rose as the time scale fell
(about 1% of games at 0.22, 0.3% at 0.46). The owner chose (2026-11-29,
"Rerun, then look at calibration") to rerun once as it was and to study
the calibration on fast runners apart. The accepted rerun drew slower
runners (four of eight at 0.46).

Over the three runs v037 scored +10.9 to +26.7; E124 alone had scored
+8.2 [+2.1, +14.3] and +19.8 [+7.7, +31.8]. A combined release ships once
its SPRT accepts it, whatever its estimate (ADR 0062, decision 3).

## Note (2026-12-24)

From the game's README, whose paragraph on CodinGame gave way to the table of releases (ADR 0072): When v037's ranking ended, zasmu's score was 37.42.

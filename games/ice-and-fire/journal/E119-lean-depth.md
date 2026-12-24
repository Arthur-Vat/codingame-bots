---
id: E119
date: 2026-11-28
pull_request: "#415"
parent: ice-and-fire-v034
hypothesis: A lean version of E118's deep step inside our 45 ms of CodinGame's 50 (today's search cut to part of the turn, a few candidates, their worst replies, and a cheap or short next-turn leaf) keeps part of depth's gain and beats ice-and-fire-v034.
short: "A lean deep step inside our 45 ms of CodinGame's 50, today's search cut to make room, beats `ice-and-fire-v034`"
change: A switch `LEAN_DEPTH: Option<Lean>` (`share` of the turn for today's search, `candidates`, `replies`, `leaf`: `Think`, a whole turn search, or `Climb`, one climb of ours scored by the evaluation), run in the turn after today's search, each leaf in the time left divided by the leaves left; a candidate with a leaf undone is not compared, and today's choice is played when none other is complete.
release: none
sprt: not run: no variant gained in screening
elo: none
pairs: none
full_time: none
screening: "no gain in screening (50% and climbs +5.4, 40% −10.0, 30% −44.5, whole-search leaves −13.0; control −0.7; 1,600 pairs each)"
decision: dropped
cg_rank: none
---

## Why

E118's deep teacher beat v034 by +70.9 and +92.9 with about 1 s a turn.
The owner chose (2026-11-28, "Depth within 50 ms") to fit as much of it as
possible into CodinGame's time, as a possible release.

## The change

On the branch `claude/ice-and-fire-e119-lean-depth` (from E118's): in
`bots/plan/src/search.rs`, `Lean`, `Leaf`, `LEAN_DEPTH`, `lean_limit`
(today's soft and hard limits and tries cut to `share`% of the turn) and
`Search::lean_step`. A candidate's replies are ranked by a fresh evaluation
after each reply for that candidate, not by the damage stored in the
memory for another plan. With the switch off, the answers are v034's byte
for byte (`judge --tries 600`).

Costs measured first, in local games at time scale 0.548: with today's
search at 50% of the turn, 13.0 ms were left at the median (90th
percentile 20.7); a `Climb` leaf took 0.20 ms (90th percentile 0.64), a
`Think` leaf whatever room it had, about 3.2 ms each for 4 leaves.

## Screening

Against `ice-and-fire-v034`, 1,600 pairs a variant, 4 shards, at
CodinGame's real limits, no extra tolerance
([run 46176208077](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46176208077)):

| Variant | Today's search | Candidates × replies | Leaf | Elo over v034 [95%] |
| --- | ---: | --- | --- | ---: |
| `control` | 100% | off | | −0.7 [−6.3, +4.9] |
| `l3c` | 50% | 3 × 3 | climb | +5.4 [−4.6, +15.5] |
| `l6c` | 40% | 6 × 3 | climb | −10.0 [−20.6, +0.6] |
| `l8c` | 30% | 8 × 4 | climb | −44.5 [−55.4, −33.7] |
| `l2t` | 50% | 2 × 2 | whole search | −13.0 [−22.9, −3.2] |

Commits: `control` `342c540`, `l3c` `ffd81e8`, `l6c` `d9ac9a0`, `l8c`
`9c78d34`, `l2t` `6b5789c`. No fault.

## What was learned

Dropped. Cutting today's search to make room costs more than the shallow
leaves give back: the loss grows as the cut and the candidates grow together
(50% level, 40% −10, 30% −44; they were not varied apart). The climb variants answered about 30% faster than v034: their leaves
finished in about a millisecond and handed the rest of the turn back. A
climb leaf is E065's form again (our next turn against no reply), which
had gained nothing; whole-search leaves at about 3 ms each were likely too short.
The way that worked was E120: today's search untouched, the deep step only
in the time it leaves unused. The switch came to `main` with E120 (#413), set
to E120's free-time configuration; the branch keeps the variants (commit
`bb55b99c`, the switch off).

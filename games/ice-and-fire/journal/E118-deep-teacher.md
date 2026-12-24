---
id: E118
date: 2026-11-28
pull_request: "#415"
parent: ice-and-fire-v034
hypothesis: Re-ranking today's best plans by a whole turn search of ours after each of the opponent's replies (four half-turns instead of two, the same evaluation) makes a much stronger offline teacher than wider search at the same time.
short: "Re-ranking today's best plans by a whole turn search of ours after each reply makes a much stronger offline teacher than wider search"
change: An offline switch, `DEEP` (the number of candidates) and `DEEP_MS` (the deep turn's budget): after today's search, its N best plans and today's choice are each searched again after their replies (the memory's and their own) by `think` itself from the start of our next turn, the time left divided evenly over the leaves; a candidate's score is its worst leaf, and the best candidate is played, today's on a tie.
release: none
sprt: not run: an offline teacher, about 1 s a turn
elo: none
pairs: none
full_time: none
screening: "an offline teacher (8 candidates +92.9, 4 candidates +70.9, 44 times wider +16.5; control −2.6; 800 pairs each)"
decision: dropped
cg_rank: none
---

## Why

E117 found that wider search does not make a strong teacher: 10 times the
time and caps gained +23.3 against v034. The search looks two half-turns
ahead (our plan, the opponent's replies) and leaves the rest to the
evaluation; looking one turn further had been tried twice, with our next
turn as five fixed answers (E018, lost) or as a climb against no reply in
the time left (E065, level), never as a search of its own. The owner chose
(2026-11-28, "Design a deeper teacher") the design in
[2026-11-28-deep-teacher.md](../research/codingame/2026-11-28-deep-teacher.md),
and approved it ("Approve, implement").

## The change

On the branch `claude/ice-and-fire-e118-deep-teacher` (from E117's): in
`bots/plan/src/search.rs`, `DEEP`, `DEEP_MS`, `Limit.deep`, `think_in(...,
deep)` and `Search::deepen`; the leaf searches pass `None` for `deep`, so
they never recurse. With `DEEP` off, the answers are v034's byte for byte
(`judge --tries 600`, 2,031 positions). In two local pairs the deep choice
differed from today's in 42% of turns with 4 candidates (median 48 leaves)
and 62% with 8 (96 leaves), about 1 s a turn at time scale 0.548.

## Screening

Against `ice-and-fire-v034`, 800 pairs a variant, 5 shards, extra
tolerance 10,000 ms
([run 46163041336](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46163041336)):

| Variant | What | Elo over v034 [95%] |
| --- | --- | ---: |
| `control` | off | −2.6 [−10.9, +5.6] |
| `d4` | 4 candidates, `DEEP_MS` 2,000 | +70.9 [+56.4, +85.7] |
| `d8` | 8 candidates, `DEEP_MS` 2,000 | +92.9 [+77.0, +109.2] |
| `w44` | 44 times the time and caps, cuts +2 (width) | +16.5 [+0.8, +32.3] |

Commits: `control` `1f88007`, `d4` `0358452`, `d8` `b0efc94`, `w44`
`52bfa47`. No fault. The deep variants answered in about 0.6 to 1.7 s; w44
in about 40 to 70 ms on its median turn, its time mostly unused.

## What was learned

Dropped as a bot (it needs about 1 s a turn), but the strongest teacher
measured: depth gains far more than width at the same evaluation (+92.9
against +16.5 to +23.3), though w44 used little of its time. The
difference from E018 and E065 is a next turn that defends, a search with
its own opponent replies. The owner chose next to bring depth within
CodinGame's 50 ms (E119, then E120). The switches came to `main`, off, with
E120 (#413); the branch keeps the variants (commit `97345fc6`, the switches
off).

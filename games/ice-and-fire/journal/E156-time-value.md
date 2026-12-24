---
id: E156
date: 2026-12-14
pull_request: "#497"
parent: ice-and-fire-v042
hypothesis: A measure, not a candidate. v042 with two and four times its time, its search's caps scaled alike, as a core two and four times faster would allow, gains enough over v042 (about +20 Elo or more at twice) to make a faster core worth building (the audit's bet B); with half its time it shows the other side of the same curve.
short: "A measure: v042 with twice and four times its time and caps, as a faster core would allow, gains enough over v042 to make a faster core worth building"
change: None to keep. On this branch only, variants of v042 with `THINK_SCALE` (the turn's time multiplied, E117) at 0.5, 2 and 4, and `CAP_SCALE` (the climbs, the reply tries, the reply memory and the reply cuts multiplied) at 2 and 4 with the times 2 and 4; a dispatch-only commit gives every bot 6,000 ms more before a timeout, told to no bot.
release: none
sprt: not run: a measure
elo: none
pairs: none
full_time: none
screening: "a measure (twice the time and caps +37.9, four times +55.6, half the time −62.3; control +4.1; 1,600 pairs each)"
decision: "dropped: a measure"
cg_rank: none
---

## Why

After E155, the owner chose (2026-12-14) to measure what more thinking time
is worth before any work on a faster core (bet B of the project audit).

What was already known:

- E117, on v034: three times the time and the caps +17.6 [+7.3, +27.9],
  ten times +23.3 [+12.4, +34.1]; more time alone ran into the climb cap.
- E118: the deep teacher, today's best plans searched again after each
  reply with about 44 times the time, +92.9 on v034, and +84.1 on v042
  (E155): how the time is spent matters more than how much there is.
- E120 since v035 runs a lean deep step in the time today's search leaves
  free, so v042 may turn extra time into depth where v034 could not.
- E119, E150 and E151: sharing the same 45 ms differently gained nothing;
  E122: a turn 2 to 4 ms shorter cost about 9 Elo (3,200 pairs).

So the question is v042's own curve: what twice and four times the time buy
it, with the caps that a faster core would let grow with the time.

## Variants

| Variant | `THINK_SCALE` | `CAP_SCALE` |
|---|---:|---:|
| `control` | 1 | 1 |
| `t05` | 0.5 | 1 |
| `t2` | 2 | 2 |
| `t4` | 4 | 4 |

`THINK_SCALE` multiplies the first turn's time too (capped at 10 there), as
a faster core would. Against `ice-and-fire-v042`, 1,600 pairs a variant,
5 shards.

## Screening

Against `ice-and-fire-v042`, 1,600 pairs a variant, 5 shards, 6,000 ms more
before a timeout for every bot
([run 49286652520](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49286652520)):

| Variant | Time | Caps | Elo over `ice-and-fire-v042` [95%] |
|---|---:|---:|---|
| `control` | 1 | 1 | +4.1 [−3.3, +11.5] |
| `t05` | 0.5 | 1 | −62.3 [−73.4, −51.4] |
| `t2` | 2 | 2 | +37.9 [+26.9, +49.0] |
| `t4` | 4 | 4 | +55.6 [+44.2, +67.1] |

Commits: `control` `588dfe28f`, `t05` `50a2a72e5`, `t2` `409f4b1dc`, `t4`
`c79423246`. No fault in any variant or in the baseline.

## What was learned

v042 turns time into strength far better than v034 did (E117: three times
+17.6, ten times +23.3). Twice the time and caps is worth about +38 Elo, four
times about +56, and half the time costs about 62. Each doubling is worth less
than the one before: −62 → 0 → +38 → +56. The likely
reason for the change since E117 is E120's deep step, which runs in the time
today's search leaves free, but these games do not show it: the variants
change the time and the caps together, and only against v042 in self-play.

What it means for bet B: if a core's speed works as these variants' extra
time did, a core twice as fast would be worth about +38 Elo in self-play,
above the +20 that this entry set as worth building for, and each 10% of
speed about +5 (a doubling's +38 spread on a log scale). Two things are not
measured: how much of the gain the larger caps bring by themselves (E117's
1,000 climbs at today's time brought nothing on v034), and whether the gain
holds against other bots than v042.

Dropped as a change: a measure, whose values serve later experiments (E182, E191). The code stays reachable on `claude/archive` (ADR 0065).

---
id: E205
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: E202's two clear leads hold alone and together: a larger memory of the opponent's replies (`MEMORY_CAP`) and more tries for the opponent's reply climbs (`REPLY_EVALS`) beat `ice-and-fire-v046`, and E204's lead (the threats of movers we can take first counted at half) and the replies' longer cuts add to them.
short: "E202's leads, a larger memory of the opponent's replies and longer reply climbs, beat `ice-and-fire-v046` alone and together"
change: "`MEMORY_CAP` 10, 12 or 14 (8 before E211, 12 in v046), `REPLY_EVALS` 400 (300), and with both at 12 and 400, `KILLABLE_MOVER_PCT` 50 (E204) or `REPLY_CUT_EXTRA` 2 (E201)."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "s4 +7.1 against v046 (2,400 pairs); memory 12 in E211's rko2"
decision: promoted (#499)
cg_rank: none
---
## Why

In E202's design around `ice-and-fire-v046` (15 constants, 32 runs of 400
pairs), two main effects stood clear of the noise: a memory of 10 replies
rather than 6, +15.2 Elo (z 4.2), and reply climbs of 400 tries rather than
200, +7.6 (z 2.1). E201 had a memory of 10 at +9.8 on its own. A larger
memory scores each plan against more of the opponent's replies found for
the other plans, so the plan played is checked against more of what the
opponent may do; it costs a little more a plan. Larger memories than 10
were never screened.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v046` (the
candidate's file on the experiment's branch) at CodinGame's speed and time,
on the run's own maps.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50555351815 | m10 | `MEMORY_CAP` 10 | 1,200 | −8.4 [−19.0, +2.2] |
| | m12 | `MEMORY_CAP` 12 | 1,200 | +2.9 [−7.4, +13.2] |
| | m14 | `MEMORY_CAP` 14 | 1,200 | +7.8 [−2.8, +18.5] |
| | r4 | `REPLY_EVALS` 400 | 1,200 | +3.8 [−2.8, +10.3] |
| | m10r4 | both, memory 10 | 1,200 | −5.2 [−16.0, +5.6] |
| | m12r4 | both, memory 12 | 1,200 | +7.5 [−3.3, +18.4] |
| | m12r4km50 | m12r4, `KILLABLE_MOVER_PCT` 50 | 1,200 | +9.3 [−1.3, +19.9] |
| | m12r4rx2 | m12r4, `REPLY_CUT_EXTRA` 2 | 1,200 | +9.3 [−1.4, +20.0] |

No faults. None stands clear of v046. A memory of 10 alone, which led by
+9.8 in E201, trails here; the larger memories and the combinations lead
by 3 to 9. On the 40 positions of the time bank, a memory of 14 takes 12.2%
more instructions than v046 and memory 12 with 400 reply tries 6.3% more.
A confirmation on other maps follows, with 2,400 pairs a variant and the
four changes together.

Confirmation on other maps (seed 207), with the four changes together:

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50557316021 | s4 | `MEMORY_CAP` 12, `REPLY_EVALS` 400, `KILLABLE_MOVER_PCT` 50, `REPLY_CUT_EXTRA` 2 | 2,400 | +7.1 [−0.5, +14.7] |
| | s4m14 | s4 with `MEMORY_CAP` 14 | 2,400 | +7.4 [−0.5, +15.2] |
| | m12r4km50 | as above | 2,400 | +2.0 [−5.6, +9.6] |
| | m12r4rx2 | as above | 2,400 | +3.6 [−3.9, +11.2] |

`m12r4rx2` timed out once in its 4,800 games; no other faults. The four
changes together lead by about 7, just short of clearing zero; each pair of
them alone by 2 to 4. A small gain, below ADR 0062's +15 on its own.

With E207's two reply climbs (run 50560065435, 1,600 pairs each, against
`ice-and-fire-v046`), this experiment's changes add nothing: two climbs
alone +21.3 [+11.4, +31.3], with them +15.0 to +17.6. Set aside then.

Against `ice-and-fire-v045`, the SPRT's baseline, a memory of 12 goes into
`ice-and-fire-v046` with E211's rko2 (with E206's relative damage); 400
reply tries do not.

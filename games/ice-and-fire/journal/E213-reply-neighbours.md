---
id: E213
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: "Around `ice-and-fire-v046` (E211's rko2), whose gains came from a better model of the opponent's replies, one more step on one of its reply limits, or on the kill share or the climbs, beats `ice-and-fire-v045` by more than v046 does."
short: "Around `ice-and-fire-v046`, one more step on a reply limit (tries, memory, cuts, the opponent's macro cuts), the kill share or the climbs beats `ice-and-fire-v045` by more than v046"
change: "On v046 with an exact speed-up (`killable_relief` reuses the idle side's reach, 1.9% fewer instructions on 40 banked positions, same answers): `REPLY_EVALS` 400 (300), `MEMORY_CAP` 16 (12), `REPLY_CUT_EXTRA` 3 (2), `REPLY_CUTS` 5 (3), `REPLY_MACRO_CUTS` (7, 12) (7, 8), `SKIP_WEAK` 30 with `MAX_CLIMBS` 72 (E200), `KILLABLE_MOVER_PCT` 25 (50); c the base."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "km25 +41.5, rx3 +38.2, mc12 +37.9, control +36.4, rcut5 +28.3, sw30cl72 +25.0 (1,600 pairs each, against v045)"
decision: dropped (its base's exact speed-up ships with E215)
cg_rank: none
---
## Why

v046 was accepted against v045 at +33.4 [+15.4, +51.6] after 480 pairs
(E199), short of the campaign's +40. Its gains over v046's first freeze came
from the opponent's replies: a memory of 12 kept by relative damage, longer
reply cuts, longer cuts in the opponent's climb and a second climb (E205 to
E211). Each of those limits is screened one step further, with E204's kill
share one step lower and E200's skip of weak plans, which led v046 by +6.9
in self-play, now against v045.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045`, on the
same maps (seed 2130), 1,600 pairs each; run 50576991694.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50576991694 | c | v046 with the exact speed-up | 1,600 | +36.4 [+26.0, +46.8] |
| | ev4 | `REPLY_EVALS` 400 | 1,600 | +37.9 [+27.4, +48.5] |
| | m16 | `MEMORY_CAP` 16 | 1,600 | +32.4 [+22.0, +43.0] |
| | rx3 | `REPLY_CUT_EXTRA` 3 | 1,600 | +38.2 [+27.6, +48.7] |
| | rcut5 | `REPLY_CUTS` 5 | 1,600 | +28.3 [+17.8, +38.9] |
| | mc12 | `REPLY_MACRO_CUTS` (7, 12) | 1,600 | +37.9 [+27.7, +48.2] |
| | sw30cl72 | `SKIP_WEAK` 30, `MAX_CLIMBS` 72 | 1,600 | +25.0 [+14.6, +35.5] |
| | km25 | `KILLABLE_MOVER_PCT` 25 | 1,600 | +41.5 [+30.7, +52.3] |

No faults. ev4 is in effect a second control: on the 40 banked positions
it gives the same answers as c, the opponent's climbs ending before 300
tries, so its +1.5 over c is the noise of timing alone. km25 leads c by
+5.1; rx3 and mc12 by less than 2; more reply cuts (−8.1) and E200's skip
of weak plans (−11.4) lose. km25 is confirmed on other maps in E216.

## Decision

Dropped: no step on the reply limits holds (E216: km25 +5.1, +2.0 and
then −5.3 against the control on three sets of maps). The base's exact
speed-up ships in `ice-and-fire-v046` with E215.

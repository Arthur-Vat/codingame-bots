---
id: E213
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: "Around `ice-and-fire-v046` (E211's rko2), whose gains came from a better model of the opponent's replies, one more step on one of its reply limits, or on the kill share or the climbs, beats `ice-and-fire-v045` by more than v046 does."
change: "On v046 with an exact speed-up (`killable_relief` reuses the idle side's reach, 1.9% fewer instructions on 40 banked positions, same answers): `REPLY_EVALS` 400 (300), `MEMORY_CAP` 16 (12), `REPLY_CUT_EXTRA` 3 (2), `REPLY_CUTS` 5 (3), `REPLY_MACRO_CUTS` (7, 12) (7, 8), `SKIP_WEAK` 30 with `MAX_CLIMBS` 72 (E200), `KILLABLE_MOVER_PCT` 25 (50); c the base."
release: none
sprt: none
elo: none
pairs: none
full_time: none
decision: pending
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

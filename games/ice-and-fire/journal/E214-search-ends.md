---
id: E214
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: "With v046's costlier replies, the end of its turn chooses better with a wider near tie or a third candidate in the free-time deep step, and beats `ice-and-fire-v045` by more than v046 does."
short: "With v046's costlier replies, a wider near tie or a third candidate in the deep step chooses better and beats `ice-and-fire-v045` by more than v046"
change: "`NEAR_TIE` (25, 99) rather than (15, 99) (nt25); `LEAN_DEPTH` with 3 candidates rather than 2 (lean3); E213's c the base, on the same maps."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "nt25 +36.8, lean3 +33.8, against E213's control +36.4 on the same maps (1,600 pairs each)"
decision: dropped
cg_rank: none
---
## Why

The near ties of E152 and the free-time deep step of E120 decide among the
plans a turn found; their limits were set before v046 rated plans against
a wider model of the opponent's replies, and E213 screens the search's
other limits at the same time.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045`, on
E213's maps (seed 2130), 1,600 pairs each.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50577342145 | nt25 | `NEAR_TIE` (25, 99) | 1,600 | +36.8 [+26.5, +47.2] |
| | lean3 | 3 candidates in the deep step | 1,600 | +33.8 [+23.1, +44.4] |

No faults. Both are within a point or three of E213's control (+36.4), as
close as E213's second control; neither is kept.

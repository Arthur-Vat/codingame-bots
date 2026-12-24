---
id: E217
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: "With E216's quarter count of the opponent's killable movers, E196's cut threat weighs better at 3 or 6 quarters than at 4, set when the opponent's replies were narrower."
short: "With a quarter count of the opponent's killable movers, E196's cut threat weighs better at 3 or 6 quarters than at 4"
change: "`KILLABLE_MOVER_PCT` 25 with `CUT_THREAT_QUARTERS` 3 (k25ct3) or 6 (k25ct6); E216's km25 the base, on the same maps."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "k25ct3 +30.6, k25ct6 +34.3, against km25 +38.3 on the same maps (1,600 pairs each)"
decision: dropped
cg_rank: none
---
## Why

E196's cut threat was weighed at 4 quarters against v045's narrower model of
the opponent's replies; v046 now foresees more of the cuts the opponent can
make, which may change what the threat term should add.

## Screening

On GitHub (`screen.yml`), against `ice-and-fire-v045`, on E216's maps (seed
2160), 1,600 pairs each; run 50580565521.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50580565521 | k25ct3 | `KILLABLE_MOVER_PCT` 25, `CUT_THREAT_QUARTERS` 3 | 1,600 | +30.6 [+20.3, +40.9] |
| | k25ct6 | 25, 6 | 1,600 | +34.3 [+24.2, +44.4] |

No faults. Both below E216's km25 (+38.3) on the same maps: the cut threat
stays at 4 quarters.

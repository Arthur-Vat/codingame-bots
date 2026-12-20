---
id: E216
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: "E213's lead, `KILLABLE_MOVER_PCT` 25, holds on other maps, a smaller share does better still, and it adds up with E213's small leads and E215's order of replies."
change: "On E213's base with E215's switch off: `KILLABLE_MOVER_PCT` 25, 10 or 0; 25 with `REPLY_CUT_EXTRA` 3 and `REPLY_MACRO_CUTS` (7, 12) (k25rm); 25 with `KILLER_FIRST` (k25kf); all of them (k25all); c the base."
release: none
sprt: none
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

E213's km25 led its control by +5.1, as E209's km50 had led v046's first
settings by +4.6: the opponent's threats through movers that we can take
first may count for less still.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045`, on new
maps (seed 2160), 1,600 pairs each; run 50579503425.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50579503425 | c | E213's base | 1,600 | +36.3 [+26.0, +46.6] |
| | km25 | `KILLABLE_MOVER_PCT` 25 | 1,600 | +38.3 [+27.9, +48.7] |
| | km0 | 0 | 1,600 | +32.9 [+22.2, +43.6] |
| | km10 | 10 | 1,600 | +29.2 [+18.8, +39.5] |
| | k25rm | 25, `REPLY_CUT_EXTRA` 3, `REPLY_MACRO_CUTS` (7, 12) | 1,600 | +31.0 [+20.7, +41.4] |
| | k25kf | 25, `KILLER_FIRST` | 1,600 | +43.3 [+33.1, +53.6] |
| | k25all | all four | 1,600 | +36.9 [+26.3, +47.7] |

No faults. km25 leads c again, by less (+2.0, after +5.1 on E213's maps);
smaller shares lose. E213's two small leads together lose about 7 on top
of km25. E215's order of replies adds +5.0 to km25 (k25kf +7.0 over c),
after +1.3 alone on E213's maps. k25kf, the best of seven here, is checked
on new maps (seed 2180) with c, km25 and kf: run 50582372760.

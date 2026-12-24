---
id: E209
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: The leads of E205 to E208 were screened against v046, whose own play is the climbs the opponent's model imitates; against `ice-and-fire-v045`, the SPRT's baseline, they gain less, and the candidate with E207's second climb gains no more than the first v046.
short: "The leads screened against v046 since E205 gain less against `ice-and-fire-v045`, the SPRT's baseline"
change: "No change of its own: the first candidate v046 (942cd98), the candidate with two reply climbs (46f65e5), E206's relm12k, E205's s4, and E208's rc3, oc, sty and km50, each screened against `ice-and-fire-v045`."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "v046a +21.1, v046b +18.0, relm12k +27.6, oc +25.7, km50 +25.7 against v045 (1,600 pairs each)"
decision: dropped (a measure)
cg_rank: none
---
## Why

The second reply climb (E207) led the first v046 by +19.7 and +21.3 in
screening, yet the candidate that carries it was accepted against v045 at
+15.0 [+4.2, +25.8] after 1,440 pairs, where the first v046 had shown +25.0
[+9.9, +40.2] after 640 pairs. Its gains may not carry from a bot of the same
kind to another: a model of the opponent that climbs as we do predicts best
an opponent that climbs as we do. The screenings of E196 to E199 against
v045 (+28 for the first v046) had matched its SPRT.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045` at
CodinGame's speed and time, all on the same maps (run 50564643471).

| Variant | Change | Pairs | Elo [95%] |
|---|---|---:|---|
| v046a | the first candidate v046 (942cd98) | 1,600 | +21.1 [+11.1, +31.1] |
| v046b | v046a with `REPLY_CLIMBS` 2 (46f65e5) | 1,600 | +18.0 [+7.9, +28.2] |
| relm12k | v046a, `RELATIVE_DAMAGE`, `MEMORY_CAP` 12, `KILLABLE_MOVER_PCT` 50, `REPLY_CUT_EXTRA` 2 | 1,600 | +27.6 [+17.5, +37.8] |
| s4 | v046a, `MEMORY_CAP` 12, `REPLY_EVALS` 400, `KILLABLE_MOVER_PCT` 50, `REPLY_CUT_EXTRA` 2 | 1,600 | +25.0 [+15.2, +34.9] |
| rc3 | v046b with `REPLY_CLIMBS` 3 | 1,600 | +21.7 [+11.7, +31.8] |
| oc | v046b with `REPLY_MACRO_CUTS` (7, 8) | 1,600 | +25.7 [+15.8, +35.6] |
| sty | v046b with E208's `REPLY_STYLE` | 1,600 | +17.8 [+7.9, +27.8] |
| km50 | v046b with `KILLABLE_MOVER_PCT` 50 | 1,600 | +25.7 [+15.6, +35.7] |

No faults. Against v045 the second climb gains nothing over v046a (−3.1,
within the noise), where it led v046a by about +20: the gains of changes to
the opponent's model, measured against a bot of the same kind, did not
carry over. The variants with E204's half count (relm12k, s4, km50) and the
opponent's longer cuts (oc) lead by about +5 to +8, each within the noise.
From here on, screenings are played against `ice-and-fire-v045`.

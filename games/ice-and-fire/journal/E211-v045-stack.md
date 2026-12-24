---
id: E211
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: The changes that led by +5 to +8 against `ice-and-fire-v045` in E209 (E204's half count of killable movers, the opponent's longer cuts, E206's relative damage with a memory of 12 and longer reply cuts) add up, with one reply climb or two.
short: "The leads of E209 against `ice-and-fire-v045` (half count of killable movers, the opponent's longer cuts, relative damage with a memory of 12) add up"
change: "Combinations of `KILLABLE_MOVER_PCT` 50, `REPLY_MACRO_CUTS` (7, 8) and E206's relm settings (`RELATIVE_DAMAGE`, `MEMORY_CAP` 12, `REPLY_CUT_EXTRA` 2), with `REPLY_CLIMBS` 1 or 2; c1 is v046a's settings."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "rko2 +40.6 [+30.1, +51.1], then +35.7 [+25.4, +46.1] on other maps (1,600 pairs each, against v045); in v046 +33.4 (480 pairs, `d592ad1`), then with E215 +52.5 [+28.2, +77.3] (320 pairs, #499 at `932395b`)"
decision: promoted (#499)
cg_rank: none
---
## Why

E209 measured each lead against v045 on the same maps: E204's half count
of killable movers and the opponent's longer cuts led the candidate by
about +7 each, E206's settings with the half count about +6 over v046a,
all within the noise. Together, with one reply climb (v046a) or two, they
may reach what an SPRT needs.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045`, on the
same maps (seed 211), 1,600 pairs each.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50568681809 | c1 | v046a's settings (`REPLY_CLIMBS` 1) | 1,600 | +24.1 [+14.2, +34.1] |
| | k1 | c1, `KILLABLE_MOVER_PCT` 50 | 1,600 | +21.7 [+12.0, +31.5] |
| | o1 | c1, `REPLY_MACRO_CUTS` (7, 8) | 1,600 | +23.9 [+14.3, +33.6] |
| | ko1 | c1, both | 1,600 | +22.2 [+12.2, +32.2] |
| | rk1 | k1, `RELATIVE_DAMAGE`, `MEMORY_CAP` 12, `REPLY_CUT_EXTRA` 2 | 1,600 | +28.3 [+18.1, +38.5] |
| | rko1 | rk1, `REPLY_MACRO_CUTS` (7, 8) | 1,600 | +28.3 [+18.5, +38.1] |
| | ko2 | ko1 with `REPLY_CLIMBS` 2 | 1,600 | +36.0 [+25.6, +46.4] |
| | rko2 | rko1 with `REPLY_CLIMBS` 2 | 1,600 | +40.6 [+30.1, +51.1] |

`rko1` timed out once in its 3,200 games; no other faults. With one reply
climb the changes add little over c1 (−2.4 to +4.2); with two, ko2 and rko2
lead c1 by +11.9 and +16.5. The second climb, which alone gains nothing
against v045 (E209, E210), seems to pay with the opponent's longer cuts and
the larger memory of replies. rko2 is the best of eight here, which flatters
it; a confirmation on other maps follows.

Confirmation on other maps (seed 213):

| Run | Variant | Pairs | Elo [95%] |
|---|---|---:|---|
| 50572121949 | ko2 | 1,600 | +22.0 [+12.1, +31.8] |
| | rko2 | 1,600 | +35.7 [+25.4, +46.1] |

No faults. rko2 holds, about +38 over 3,200 pairs on two sets of maps,
where v046a's settings scored +21.1 to +33.8 in four runs (E209, E211,
E212) and +25.0 in v046's first SPRT; ko2 falls back. rko2 becomes the
candidate `ice-and-fire-v046`.

## SPRT

As `ice-and-fire-v046`, rko2 was accepted on #499 at `d592ad1` against
`ice-and-fire-v045` after 480 pairs, +33.4 [+15.4, +51.6] (E199).

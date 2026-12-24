---
id: E199
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v045
hypothesis: The leads of E196 (cut threat of the side to act), E197 (more climbs) and E198 (longer cuts at the root and in the replies) add up, and so may a threats term that counts the side not to act less, as E196's term gained by doing; together they beat `ice-and-fire-v045` by more than any alone.
short: "The leads of E196, E197 and E198 add up, and so may a threats term that counts the side not to act less; together they beat `ice-and-fire-v045` by more than any alone"
change: One branch with E196's, E197's and E198's switches, `THREAT_IDLE_PCT`, the share of the threats term (E023) counted for the side not to act (100 in v045), and `KILL_THREAT_PCT`, a share of the training cost of the strongest enemy unit the side to act can kill (0 in v045); E196's term also skips the search of a side whose share is 0. The candidate `ice-and-fire-v046` (`s2kt25`): `CUT_THREAT_QUARTERS` 4 with `CUT_THREAT_IDLE_PCT` 0, `MAX_CLIMBS` 56, `ROOT_CUTS` (7, 8) and `KILL_THREAT_PCT` 25; `THREAT_IDLE_PCT`, `CUT_STEPS` and `CUT_THREAT_UNIT_PCT` keep v045's values. The candidate then took E211's rko2: `REPLY_CLIMBS` 2 (E207), `REPLY_MACRO_CUTS` (7, 8) (E208), `KILLABLE_MOVER_PCT` 50 (E204), `MEMORY_CAP` 12 (E205), `RELATIVE_DAMAGE` (E206) and `REPLY_CUT_EXTRA` 2; then E215's `KILLER_FIRST`, with the exact speed-up of E213's base.
release: ice-and-fire-v046
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "SPRT on #499 at `932395b`; earlier freezes +25.0 (640 pairs), +15.0 (1,440 pairs) and +33.4 (480 pairs)"
decision: promoted (#499)
cg_rank: "Legend, 2nd of 104 (2nd of 955 overall), score 34.32 (leader 37.70), ranking ended 2026-12-20: submitted through the API on the owner's approval once its SPRT showed more than 40 Elo, before the merge, from #499's frozen file after 2 test games won against the default bot (the third refused by the test-game limit) (submission 42050282, SHA-256 6abaa677dede11b3afaa885410403bfc96b8b96efdb1966eab0d535c73c69540): 2nd of 104, score 33.55 (leader 38.14), 109 of its 160 ranking games won, 2 of 24 against zasmu; then submitted again unchanged after the merge on the owner's request (submission 42052065): 2nd of 104, score 34.32 (leader 37.70), 114 of 160 won, 8 of 25 against zasmu; none of either's ranking games lost to a timeout of ours"
---
## Why

The owner (2026-12-19) asked to iterate and stack on the campaign's three
directions (unpunishable incursions, level-2 units and missed cuts,
speed-ups that need not be exact) until an SPRT shows +40 Elo. E196, E197
and E198 each led by about +10 in screening; none alone is near +40.

E196's term gained only once the side not to act no longer counted (its cut
waits a turn while the side to act can meet it). The threats term (E023,
E037) counts both sides alike: the cells the side to act can take now, and
the cells the other side could take after the side to act has played.
`THREAT_IDLE_PCT` counts the latter at a share.

With every switch at v045's value the branch plays as v045: same answers on
the 40 positions of the speed bank at 600 tries (callgrind, 2,283.7 million
instructions).

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045` at
CodinGame's speed and time, on each run's own maps, 1,200 pairs a variant;
no faults of the variants (one timeout of `ice-and-fire-v045` against
`s2`, one of `s2ct3`). `st1` is E196's term at 4 quarters with the side not to
act at 0 and E197's `MAX_CLIMBS` 56; `st2` and `st3` add E198's `ROOT_CUTS`
(7, 8) and (8, 12); `x` adds E198's `REPLY_CUT_EXTRA` 2. `s2` is `st2`; the
later variants each change one thing of it.

| Run | Variant | Change | Elo [95%] |
|---|---|---|---|
| 50534398304 | st1 | | +22.9 [+12.0, +33.9] |
| | st2 | | +27.9 [+16.8, +38.9] |
| | st3 | | +26.1 [+14.9, +37.4] |
| | ti50 | `THREAT_IDLE_PCT` 50 alone | +0.6 [−10.7, +11.9] |
| | ti25 | 25 alone | +8.4 [−2.8, +19.6] |
| | c6 | `CUT_LENGTH` 6 alone | −0.6 [−7.8, +6.6] |
| 50535363716 | st2x | | +14.2 [+2.9, +25.6] |
| | st3x | | +15.4 [+4.1, +26.6] |
| 50537155897 | s2 | | +23.8 [+12.5, +35.1] |
| | s2l10 | `LEVEL2_DISCOUNT` 10 | +7.2 [−4.7, +19.2] |
| | s2l20 | 20 | +15.9 [+4.7, +27.2] |
| | s2ti25 | `THREAT_IDLE_PCT` 25 | +3.5 [−8.1, +15.0] |
| | s2cl72 | `MAX_CLIMBS` 72 | +18.0 [+6.6, +29.3] |
| | s2rc5 | `REPLY_CUTS` 5 | +15.4 [+3.7, +27.1] |
| 50539235546 | s2u5 | `CUT_THREAT_UNIT_PCT` 5 | +16.8 [+5.4, +28.2] |
| | s2u10 | 10 | +9.0 [−2.0, +20.0] |
| | s2u20 | 20 | +11.9 [+0.4, +23.3] |
| | s2ct3 | `CUT_THREAT_QUARTERS` 3 | +24.9 [+14.1, +35.8] |
| | s2ct5 | 5 | +16.8 [+5.6, +28.0] |
| | s2i25 | `CUT_THREAT_IDLE_PCT` 25 | +20.6 [+9.5, +31.7] |
| 50540384331 | s2kt10 | `KILL_THREAT_PCT` 10 | +14.8 [+3.5, +26.1] |
| | s2kt25 | 25 | +29.0 [+17.5, +40.6] |
| | s2kt50 | 50 | +20.6 [+9.2, +32.0] |
| 50541302927 | s2cs85 | `CLIMB_SHARE` 0.85 | +12.7 [+1.4, +24.1] |
| | s2cs90 | 0.9 | +16.5 [+5.1, +28.0] |
| 50543108181 | s2 | as above, 1,600 pairs | +19.3 [+9.3, +29.5] |
| | s2kt25 | as above, 1,600 pairs, the same maps | +28.3 [+18.2, +38.5] |

The three leads add up to about +25 (`s2`, twice), while each led by about
+10 alone. Nothing tried on top of `s2` led it clearly: the threats term
of the side not to act at a share, the level-2 discount, more climbs or
reply cuts, the units in the cut threat, its weight, and a longer climb share
all scored at or below it, and the reply cuts 2 cells longer lowered the
stack. The kill threat at 25% led its two neighbours and `s2`; in a confirmation
of both on the same 1,600 pairs of maps, it led `s2` by 9 points (+28.3
against +19.3), a lead within the noise of either estimate alone but in the
same direction as before. `s2` averages about +24 over its three runs
(+27.9, +23.8, +19.3), `s2kt25` about +28.6 over its two.

With `s2`, the turns are bound by the time, not by the cap: in 3 local pairs
of `s2` against itself at a time scale of 0.55, 7 of 216 turns after the
first reached 56 climbs; most ran out of first actions and spent the rest in
E029's forced climbs, stopped by the time. In 4 other such pairs, the plan
played came from a forced climb in 26% to 34% of the turns that ran out of
first actions (by phase of the game).

## Candidate

`ice-and-fire-v046` freezes `s2kt25`: E196's cut threat (4 quarters, for
the side to act alone), E197's 56 climbs, E198's root cuts of 7 cells and 8
cuts, and the kill threat at 25%. With every other switch at v045's value,
its bundle gives the same answers as the screened commit on 40 banked
positions at 600 tries, and uses 5% more instructions there than v045
(2,404.7 M against 2,283.7 M), with its turns bound by the time.

## SPRT

On #499 at `e763403` (run 50546847852), against `ice-and-fire-v045` at
CodinGame's speed and real limit, in blocks of 10 pairs over 8 runners:
accepted after 640 pairs, +25.0 [+9.9, +40.2] (53.6%), LLR 3.38; no faults on
either side. The smoke test against the random bot won 200 of 200.

The candidate then took E207's second reply climb, which led v046 by
+19.7 and +21.3 in screening. Frozen again, it was accepted on #499 at
`46f65e5` (run 50563215737) after 1,440 pairs, +15.0 [+4.2, +25.8] (52.2%),
LLR 3.28; no faults. The second climb did not carry from v046 to v045 (E209);
screened against v045, E211's rko2 did, and `ice-and-fire-v046` was frozen a
third time with it. Accepted on #499 at `d592ad1` (run 50575783128) after
480 pairs, +33.4 [+15.4, +51.6] (54.8%), LLR 3.38; no faults on either side.
The smoke test won 200 of 200; the candidate's answers after the first took
4.2 ms at the median and 51.9 ms at the 99th percentile. The estimate stops
early at the SPRT's bound and so leans high; the two screenings of rko2 gave
+40.6 and +35.7 over 1,600 pairs each (E211).

Then E215's order of replies, which rates each plan first against the
reply that refuted the plan before it, and E213's exact speed-up (the
threats term reuses the idle side's reach), together 9% fewer instructions
on 40 banked positions: kf led rko2 by +1.3 and +3.1 on two sets of maps
(1,600 pairs each). `ice-and-fire-v046` was frozen a fourth time with
them. Accepted on #499 at `932395b` (run 50585373023) after 320 pairs,
+52.5 [+28.2, +77.3] (57.5%), LLR 3.15; no faults on either side. The smoke
test won 200 of 200; the answers after the first took 3.9 ms at the median
and 59.8 ms at the 99th percentile on a runner at time scale 1.466 (about
41 ms at CodinGame's). Stopped early at the SPRT's bound, the estimate
leans high: screened against v045, rko2 with E215 scored +37.7 and +38.2
(1,600 pairs each, E215 and E216).

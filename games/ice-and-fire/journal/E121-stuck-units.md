---
id: E121
date: 2026-11-29
pull_request: "#416"
parent: ice-and-fire-v035
hypothesis: Our level-1 units stand still more than zasmu's, on the border and on a joint above all; charging, from game turn 9, each level-1 unit for its distance to the nearest cell it could take makes them walk to land they can take and beats ice-and-fire-v035.
short: "Level-1 units charged, from game turn 9, for their distance to the nearest cell they could take beat `ice-and-fire-v035` (candidate `ice-and-fire-v036`)"
change: From game turn 9, the evaluation charges each side, for each of its level-1 units on its active land, 2 for every step beyond the first to the nearest cell a level-1 unit could take (a free neutral cell, or an enemy cell with no unit and no tower guarding it), walking over its own land, 4 at most, ours less the enemy's; units near an enemy unit are not exempted.
release: ice-and-fire-v036
sprt: accepted
elo: +15.2 [+4.0, +26.4]
pairs: 1280
full_time: +15.2 [+4.0, +26.4]
screening: none
decision: promoted
cg_rank: Legend, 2nd of 93 (2nd of 936 overall), score 32.66, ranking ended 2026-11-29: submitted through the API on the owner's approval, after v035's ranking ended (submission 41848582); 3 of its 160 ranking games lost to a timeout of ours (v035: 7 of 160)
---

## Why

The study of our level-1 units against zasmu's
([2026-11-28-level-one-units.md](../research/codingame/2026-11-28-level-one-units.md))
found standing still the one gap that holds whatever the controls: in our
games of v033 and later, matched by phase, land lead and distance, our
level-1 units stood still 7.4 points more often than his, 7.0 more on the
border and 10.8 more on a joint. The owner chose (2026-11-28, "Border and
joint units move") to charge units that stand far from anything they could
take.

## The change

On the branch `claude/ice-and-fire-e121-stuck-units`, in
`bots/plan/src/eval.rs`: `stuck` and `stuck_with`, with the switches
`STUCK_STEP` (the charge per step), `STUCK_FROM` (the first game turn),
`STUCK_CAP` (the steps counted), `STUCK_GUARD` (whether a unit with an
enemy unit within 2 steps is exempted, as a guard) and `STUCK_PARK` (a
charge for a unit of the side to act that ends next to a takeable cell
while it could still move). The distance runs over the side's own land and
the takeable cells; a unit with nothing takeable within the cap pays for
the cap. A unit next to a takeable cell pays nothing, one 2 steps away pays
2, any other 4. With `STUCK_STEP` at 0 the answers are those of v035, byte for byte
(`judge --tries 600` on 2,031 positions). The release sets `STUCK_STEP` 2,
`STUCK_GUARD` off and `STUCK_PARK` 0.

## Screening

Against `ice-and-fire-v035`, at CodinGame's real limits:

| Run | Variant | Step | Guard exemption | Parking | Pairs | Elo over v035 [95%] |
| --- | --- | ---: | --- | ---: | ---: | ---: |
| [46201400647](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46201400647) | `control` | 0 | | | 1,600 | −0.2 [−7.4, +6.9] |
| | `s1` | 1 | yes | 0 | 1,600 | +7.8 [−1.5, +17.1] |
| | `s2` | 2 | yes | 0 | 1,600 | −7.4 [−16.6, +1.8] |
| | `s4` | 4 | yes | 0 | 1,600 | −23.1 [−32.7, −13.4] |
| | `s2ng` | 2 | no | 0 | 1,600 | +17.0 [+6.9, +27.0] |
| [46205612364](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46205612364), seed 1221 | `control` | 0 | | | 3,200 | +1.5 [−3.8, +6.8] |
| | `s2ng` | 2 | no | 0 | 3,200 | +19.1 [+12.0, +26.3] |
| | `s2ngp1` | 2 | no | 1 | 3,200 | +20.9 [+13.8, +27.9] |
| | `s2ngp2` | 2 | no | 2 | 3,200 | +12.5 [+5.6, +19.4] |

Commits: first run `control` `4fc50ea`, `s1` `e85fdb7`, `s2` `110de2c`, `s4`
`7fc50c3`, `s2ng` `910d8a6`; second run `control` `e647203`, `s2ng`
`cf83268`, `s2ngp1` `55863fc`, `s2ngp2` `2e7972b`. Faults: one timeout of
the second run's control and two of `s2ngp1` in 6,400 games each; none of
`s2ng`.

`s2ng` was chosen after the first run and held on a fresh seed in the
second. The owner chose (2026-11-29, "s2ng becomes v036") `s2ng` as the
candidate, the parking charge adding nothing at 1 and losing at 2.

## What the units do

In 1,200 local pairs of `s2ng` against v035 (time scale 0.548), matched as
in the study, `s2ng`'s level-1 units stood still about as often as v035's
overall (+0.1 points), but less on the border (−2.7) and on a joint
(−3.0), a quarter to a third of zasmu's gaps; they stood next to a
takeable cell more often (+9.3 points of unit-turns) and took more cells
(+0.08 a unit, half of the v033+ gap to zasmu). With the guard exemption
(`s2`), units drifted towards enemy units instead (+2.6 points of
unit-turns within 2 steps of one), which may be why it lost. Where and how
often level-1 units are trained did not change.

## SPRT

Accepted on the pull request against `ice-and-fire-v035`
([run 46242208904](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46242208904),
at c762fe5), each runner calibrated to CodinGame's speed and real limit, in
blocks of 10 pairs over 8 runners:

```
Smoke test against ice-and-fire-random: 200 wins in 200 games, no fault.
ice-and-fire-v036 vs ice-and-fire-v035: 2560 games, 1280 complete pairs
  ice-and-fire-v036: 1336 wins, 0 draws, 1224 losses (score 52.2%)
  Elo of ice-and-fire-v036 over ice-and-fire-v035: +15.2 [+4.0, +26.4] (95%, from pairs)
  pairs by ice-and-fire-v036's points (0, 1/2, 1, 3/2, 2): [193, 0, 838, 0, 249]
  ice-and-fire-v036 faults: 4 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v035 faults: 4 timeouts, 0 crashes, 0 invalid answers
  slowest answer: ice-and-fire-v036 427.9 ms, ice-and-fire-v035 428.2 ms
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 3.15 (bounds -2.94, 2.94) after 1280 pairs
Verdict: ACCEPTED: ice-and-fire-v036 is stronger than ice-and-fire-v035
```

A first run at 1484153, with the same release file (the commit after it
changed only analysis code), had accepted after 560 pairs: +29.2 [+12.7,
+45.9]
([run 46208216587](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46208216587)).
Over both runs the gain is about +19, as in the screenings.

## What was learned

- Charging level-1 units for standing far from land they can take gains,
  without exempting units near an enemy unit: the exemption made units
  drift towards enemy units, and lost.
- It does not close the standing gap to zasmu overall: units stand about
  as often, but less on the border and on a joint and more next to land
  they can take. A charge for that parking gained nothing.
- The gain sits at the ADR 0062 line (+15.2 against +15), so it ships.

## Note (2026-12-24)

From the game's README, whose paragraph on CodinGame gave way to the table of releases (ADR 0072): When v036's ranking ended, zasmu's score was 37.42.

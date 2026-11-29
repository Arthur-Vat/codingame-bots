# Level-1 units: ours against zasmu's (2026-11-28)

The owner (2026-11-28) asked two questions before any experiment: how do we
use our level-1 units, and do we train them far from the fight? The study
replays 1,204 games against zasmu on the data branch `claude/codingame-games`
(one agent id; our releases v014 to v034 and e069-k1): 213 in v033 and later, 274 in
v030 to v032, 636 older, 81 unlabelled. Zasmu won 1,095 and lost 109. There
are 36,032 level-1 units (zasmu 19,306 trained, us 16,726) and 241,905
unit-turns. Each log is replayed with our engine; all 152,166 level-1 move
destinations match CodinGame's summary frames, training counts match in all
1,204 games, and no replay problem was reported.

## Correction (2026-11-29)

91 of the 1,204 games repeat an earlier game move for move, both sides', on
316 maps in all. Redone without them and resampling whole maps rather than
games ([ADR 0063](../../../../docs/adr/0063-fresh-maps-and-copies-left-out.md);
the scripts of this folder now do so), the estimates move by 0.1 point at
the median (1.9 at most), and the intervals widen by about 40%. The counts
above and the figures below are the first run's, copies included (the
scripts' sample table still counts all 1,204 games); what changes:

- **Far training given availability no longer excludes 0:** preference
  excess, band 6+, +1.9 [-0.1, 4.1] (was +2.2 [0.2, 3.9]); in the games
  zasmu won, -1.9 [-3.6, 0.2] (was -1.5 [-3.0, -0.1]).
- **Turns 5-8, 6+ steps away, holds** (but see the seat correction below:
  it does not hold within a seat): +10.9 [6.5, 15.9] pooled, +18.8
  [12.9, 24.8] in v033+, +26.2 in v030-v032; older +6.7 [-3.8, 13.2], no
  longer clear.
- **Killed by a unit, per unit trained, v030-v032:** -2.5 [-6.5, 1.0].
- **Standing still holds in every release group:** pooled -10.9 [-12.2, -9.5], v033+
  -7.4 [-9.6, -5.2], turns 9-20 in v033+ -9.7 [-12.4, -7.2]; on the frontier
  -10.3 [-12.3, -7.9], on a joint -14.9 [-17.0, -12.2].

## Correction: seat (2026-11-29)

The turn 5-8 result above is the seat, not zasmu. The second seat (blue)
has one more income from game turn 1 (2 against 1, for both bots) and
trains a level-1 unit at turn 5, before any contact; the first seat (red)
does not train at turn 5 and trains more at turn 7. In v033+, level-1
trainings per game at turns 4, 5, 6, 7:

| Seat | Who | Games | Turn 4 | Turn 5 | Turn 6 | Turn 7 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0 (red) | zasmu | 30 | 1.00 | 0.00 | 1.00 | 1.30 |
| 0 (red) | us | 174 | 0.98 | 0.02 | 0.99 | 1.59 |
| 1 (blue) | zasmu | 174 | 1.00 | 0.99 | 0.99 | 0.10 |
| 1 (blue) | us | 30 | 1.00 | 1.00 | 0.37 | 0.83 |

Zasmu was blue in 174 of the 204 games (test games seat us first). Within
each seat, matched as above (copies left out, maps resampled), zasmu does
not train farther in turns 5-8; in seat 1 it trains less far:

| Turns 5-8, trained 6+ steps away | v033+ | pooled |
| --- | --- | --- |
| Both seats (as above) | +18.8 [12.9, 24.8] | +10.9 [6.5, 15.9] |
| Seat 0 only | +2.5 [-5.2, 12.5] | -11.2 [-15.8, -6.0] |
| Seat 1 only | -21.6 [-33.0, -11.5] | -15.1 [-21.6, -9.5] |

The Seat bullet below had flagged the reversal. Within each seat, the
standing-still gap holds in v033+ (all turns -9.6 [-12.6, -5.9] in seat 0,
-7.0 [-11.9, -1.8] in seat 1; on the frontier -10.1 [-15.4, -5.1] and -7.4
[-14.1, -0.5]), but the joint gap does not (+0.0 [-10.3, 0.0] and -0.1
[-12.8, 4.1]). Each seat comparison has one small side: zasmu was red in 30
of these games and we blue in 30. The other far-training figures were not
checked by seat.

## Method

- **Distance bands:** steps over non-void cells from a cell or unit to the
  nearest enemy active cell: 0-1, 2-3, 4-5, 6+. A training is measured just
  before its command.
- **Frontier:** an own active cell with an enemy-owned neighbour. **Joint:** an
  own active cell, not the HQ, whose loss cuts another own active cell off the
  HQ.
- **Stands:** the unit has no command that turn. **Takes a cell:** the move
  enters a neutral (or enemy) cell; a level-1 unit never kills.

Bias controls:

- **Availability:** the legal cells of each training are counted per band.
- **Matched strata:** both sides' rates are averaged inside strata (phase x
  land lead x distance band; trainings: phase x gold x land lead), weighted by
  the pooled counts; strata with under 20 rows a side are left out.
- **Outcome:** games zasmu won, lost and level at turn 8 are separate columns.
- **Seat:** reported, no claim made (108 games with zasmu in seat 0); see the
  seat correction above.
- **Release groups:** v033+, v030-v032 and older; a result counts when it
  holds in each.
- **Survivorship:** per-training denominators and fixed horizons; units that die stay in.
- **Uncertainty:** 95% intervals by resampling whole games (1,000 resamples);
  since the correction above, whole maps, with exact copies left out.

All figures are zasmu minus us, matched, in points unless stated.

## Training far from the fight

| Matched | zasmu | us | difference |
| --- | ---: | ---: | --- |
| Trained 6+ steps away | 31.0 | 28.2 | +2.8 [1.6, 4.0] |
| Preference excess, band 6+ | | | +2.2 [0.2, 3.9] |
| Preference excess, band 0-1 | | | +1.2 [-0.3, 3.0] |
| Trained on an enemy cell | 47.3 | 41.2 | +6.1 [4.4, 7.9] |
| Turns 5-8, 6+ steps away | 33.5 | 21.5 | +12.0 [9.7, 14.1] |

Zasmu has more legal cells (30.6 per training, 50.9% of them 6+ steps away;
us 24.4 and 39.3%), so its raw share overstates its taste for far cells
(raw 31.9% against 28.4%). Given availability the gap is small (+2.2), and
it is not one-sided: in the 1,095 games zasmu won, the 6+ preference excess
is -1.5 [-3.0, -0.1], so there we pick far cells slightly more than zasmu;
the pooled +2.2 comes from the games it lost (+12.2). Far
trainings are normal for both sides: a far-trained unit gains 2.51 cells in
3 turns (zasmu) and 2.70 (us) and dies within 3 turns in 2.3% and 1.6%; a
0-1 step unit gains 0.63 and 0.56 and dies in 54.2% and 56.6%.

The one placement difference is turns 5 to 8 (a seat effect, see the
correction above; +12.0; +19.1 in v033+, +27.4
in v030-v032, +8.1 older). Zasmu's units trained then take 3.59 cells each
against our 2.53 (raw), and it captures by training more on enemy cells.

## Standing still

| Zasmu minus us, matched | pooled | v033+ | v030-v032 | older |
| --- | --- | --- | --- | --- |
| Stands, all turns | -10.6 [-11.7, -9.6] | -7.4 [-9.4, -5.6] | -7.4 [-9.1, -5.7] | -13.9 [-15.9, -11.9] |
| Stands, turns 9-20 | | -9.7 [-12.1, -7.5] | -9.3 [-11.1, -7.2] | -19.3 [-22.0, -16.6] |
| On the frontier | -10.3 [-11.6, -8.9] | -7.0 [-9.8, -4.6] | -7.0 [-8.9, -4.1] | -12.2 [-15.7, -9.2] |
| On a joint | -15.1 [-17.2, -12.8] | -10.8 [-14.7, -7.0] | -11.0 [-13.0, -6.3] | -17.3 [-19.6, -9.3] |
| Free neutral neighbour | -3.6 [-4.6, -2.7] | -1.8 [-3.4, -0.7] | -1.8 [-3.0, -0.5] | -5.7 [-7.9, -3.0] |

Overall zasmu's units stand 33.6% of unit-turns and ours 44.2%. On the
frontier 57.2% against 67.5%; on a joint 23.9% against 38.9%. By phase the
gap is -13.1 in turns 9-14 and -14.8 in turns 15-20 (-3.2 in 5-8). The gap
is smaller in v033+ than in older releases, and v033+ looks like
v030-v032: v033 and v034 did not close it further. With a capturable
neighbour, zasmu stands 22.5% and we 34.8% (-12.3 [-14.9, -9.1]).

## Deaths to units

| Zasmu minus us, matched | pooled | v033+ | v030-v032 | older |
| --- | --- | --- | --- | --- |
| Killed by a unit, per unit trained | -4.7 [-6.0, -3.6] | -3.6 [-6.0, -0.6] | -3.7 [-5.9, -1.2] | -5.0 [-7.2, -2.9] |
| Killed after a unit-turn | -1.0 [-1.3, -0.7] | -0.7 [-1.1, -0.2] | -1.1 [-1.7, -0.7] | -0.9 [-1.6, -0.4] |
| Cells taken per unit | +0.44 [0.39, 0.50] | +0.15 [0.03, 0.29] | +0.15 [0.06, 0.25] | +0.72 [0.62, 0.82] |

16.7% of zasmu's units are killed by a unit against 21.4% of ours. The
gap per unit-turn is -0.5 to -0.7 in turns 5 to 20 and -3.0 from turn 21.
It follows who wins, though: per unit trained, -7.5 in games zasmu won and
+5.9 [0.7, 9.6] in games it lost, so it is not counted among the robust
results.

## Wipe-outs: a symptom

Gold below zero kills the whole army. Zasmu has 6 wipe-outs in 1,204 games
(23 units); we have 135 (951 units). One per game and seat.

| Ours | wipe-outs | median game turn | median turns left | within 3 turns of the end (%) | in lost games (%) |
| --- | ---: | ---: | ---: | ---: | ---: |
| All | 135 | 25 | 0 | 66 | 94 |
| v033+ | 20 | 24 | 0 | 75 | 95 |
| v030-v032 | 25 | 27 | 0 | 72 | 96 |
| Older | 83 | 24 | 1 | 63 | 94 |

Wipe-outs come mostly at the end of games already lost, in every release
group: 94% in lost games, two thirds in the last 3 turns. In lost games we
still wipe out more often than zasmu does in its own (127 of our 1,095
losses, 11.6%; zasmu 4 of 109, 3.7%), so collapse explains most of them,
not all; whether they change any result was not tested.

## What did not survive

- **Seat.** The 108 games with zasmu in seat 0 reverse the far-training results
  (turns 5-8: -32.3 against +18.5 in seat 1). We play seat 0 in test games, so seat and game kind go together; no claim. (Checked
  since: within a seat, zasmu does not train farther; see the seat correction.)
- **Cut deaths.** Died when land was cut, per unit: -0.7 [-2.7, 1.3] pooled, but
  -9.1 in games zasmu won and +30.8 in games it lost. It follows who wins.
- **Deaths to units.** They follow who wins (above).
- **The idle share of trained units.** Its 3-turn gap is -0.9 [-3.4, 1.5]
  in v030-v032 and -4.4 [-6.6, -1.7] in v033+: it moves between groups, so
  no claim. The standing gap, measured per unit-turn, holds in both (-7.4).

## What it suggests

- **Border and joint units stand too often** (frontier -10.3, joint -15.1,
  all release groups; the joint gap does not hold within a seat, see the
  correction; the frontier gap does not hold in the games zasmu
  lost, -3.5 [-8.3, 0.6]). Test: move or reassign such units unless they guard a
  joint; measure cut losses first (they do not differ, +0.3 [-0.3, 0.8] per
  unit-turn). The owner chose this as the first experiment (E121).
- **Idle units in turns 9-20** (-9.7 in v033+, -9.3 in v030-v032, -19.3 older).
  Test: a unit next to a free neutral or capturable cell moves.
- **Early expansion in turns 5-8** (+12.0; 3.59 against 2.53 cells per unit).
  Test: train the second wave on far neutral land. (Not supported within a
  seat: see the correction above.)
- **Training on enemy cells** (+6.1, all release groups). Weak: near-trained
  units die within 3 turns in over half the cases on both sides.
- Wipe-out avoidance is set aside: most wipe-outs come in games already
  lost. The rest (11.6% of our losses against 3.7% of zasmu's) is a lead
  for later.

## Sources

Scripts: `games/ice-and-fire/research/codingame/2026-11-28-level-one-units/`
(`lib.py` loading, bootstrap and matching; `q1.py` units; `q2.py` trainings;
`check.py` replay check against CodinGame's frames; `newgroup.py` release
groups), run with `LEVELONE_ROOT` set to a folder holding `data2/` (the
data branch `claude/codingame-games`) and `levelone/out/` (the replay's
output). The replay code is `levelone.rs` beside them, an example of the
`ice-and-fire-review` crate (`games/ice-and-fire/review/examples/`) when
copied there: `levelone OUTDIR THREADS LOG.json...` writes the CSVs to
`OUTDIR`, the logs being the data branch's `ice-and-fire/logs/<id>.json`.

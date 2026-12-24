---
id: E192
date: 2026-12-19
pull_request: "#498"
parent: ice-and-fire-v044
hypothesis: Around E189's candidate `loi`, some of the constants that no screening design has moved yet (mines early in the game, the opening's end and its first-turn score, the tactics' search bounds, a few generator and evaluation switches) have better values, and a screening design over 15 of them at once finds which way each should move.
short: "Around E189's candidate `loi`, some of the constants that no screening design has moved yet (mines early in the game, the opening's end and its first-turn score, the tactics' search bounds, a few generator and evaluation switches) have better values, and a screening design over 15 of them at once finds which way each should move"
change: None in the bot by itself; 32 design runs, each a commit of the branch with the 15 constants at their low or high level, from E189's candidate `loi` (`ice-and-fire-v045`).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "a screening design; its one lead, `EARLY_MINE_PER_CELLS` 4, gave −3.3 [−12.7, +6.1] over `ice-and-fire-v045` in E193's confirmation"
decision: dropped
cg_rank: none
---

## Why

The designs E188 and E190 found steps worth about 50 Elo together over `ice-and-fire-v044`
(E189), on constants that had each been set once, by a screening of one at a time, long
before the bot around them changed. Other constants of the same kind were left out of those
designs. Around `loi` some of them may also sit away from their best, and a design of 32 runs
measures 15 main effects at once, clear of the two-factor interactions (resolution IV).

## Change

On the branch `claude/ice-and-fire-e192-loi-design`, from E189's candidate. The design is the
16-run Sylvester Hadamard matrix (columns 1 to 15) and its fold-over, 32 runs; each factor at
its low (−1) or high (+1) level, the candidate's value in brackets:

| Factor | Where | Low | High | What it sets |
|---|---|---|---|---|
| `EARLY_MINE_TURN` | plan evaluation | 13 | 17 | the last game turn of E058's early mine bonus (15) |
| `EARLY_MINE_PER_CELLS` | plan evaluation | 2 | 4 | the active cells per extra point of that bonus (`MINE_PER_CELLS`, 3) |
| `GAP` | opening | 2 | 4 | the territories' gap at which the opening stops (3) |
| `STOP_TURN` | opening ties | 6 | 8 | the game turn where E133's tie playout stops (7) |
| `SCORE_TURNS` | opening score | 2 | 4 | the turns into the middle game at which the first turn's score counts the economy (3) |
| `MAX_TOWER_VARIANTS` | tactics | 4 | 12 | the enemy towers the chain to an HQ tries to take (8) |
| `MIN_TURNS_LEFT` | opening | 4 | 8 | the least turns a purchase has to pay back (6) |
| `SURPLUS_SHARE` | plan evaluation | 0 | 20 | E142's cost of banked gold above 30 from game turn 10 (0) |
| `IDLE_LEVEL` | plan evaluation | 2 | 3 | the highest level the idle term counts (3) |
| `OPENING_AFTER_CONTACT` | plan main | 0 | 2 | the cells a unit is expected to take after contact (0) |
| `CUTS_KEPT` | opening score | 4 | 12 | the enemy's cuts the first turn's exposure weighs (8) |
| `MAX_NODES` | tactics | 10,000 | 40,000 | the trainings one call of the cut finder may simulate (20,000) |
| `SHAPE_REACH` | plan evaluation | 1 | 2 | which joints the shape term counts: near ones, or all weighted by distance (1) |
| `BLOCK_NEIGHBOURS` | plan search | false | true | E044's blockers also on our free cells next to the cells replies enter (false) |
| `SPOT_REACH` | plan actions | 0 | 2 | E141's chains to unclaimed mine spots, up to this many trainings (0) |

Each run is screened against `ice-and-fire-v044`, 400 pairs on the run's own maps, with two
controls of the candidate itself.

## Results of the design

Runs 50500175071 (controls), 50500257618, 50501403714, 50502420022 and 50506527137 (the
last part again: its first run was cancelled when the owner stopped the screenings), 400
pairs each against `ice-and-fire-v044`, no faults. The controls, `loi` itself, scored
+45.4 [+23.1, +68.2] and +48.1 [+25.5, +71.0]. The 32 runs:

| | | | |
|---|---|---|---|
| j01 +19.1 [−2.6, +41.0] | j02 +23.5 [+0.8, +46.4] | j03 −8.7 [−31.2, +13.8] | j04 +2.6 [−20.9, +26.2] |
| j05 +38.4 [+15.4, +61.6] | j06 +0.9 [−22.2, +23.9] | j07 +2.6 [−20.2, +25.4] | j08 −9.6 [−32.7, +13.5] |
| j09 +47.2 [+24.3, +70.5] | j10 +22.6 [+0.6, +44.8] | j11 −1.7 [−24.9, +21.4] | j12 −13.0 [−35.8, +9.6] |
| j13 +13.9 [−9.2, +37.1] | j14 +28.7 [+5.7, +52.0] | j15 +1.7 [−20.5, +24.0] | j16 +23.5 [+0.4, +46.8] |
| j17 +19.1 [−3.7, +42.1] | j18 +22.6 [−0.1, +45.6] | j19 +17.4 [−5.5, +40.5] | j20 +30.5 [+8.6, +52.6] |
| j21 +2.6 [−21.6, +26.8] | j22 +30.5 [+8.1, +53.1] | j23 +47.2 [+24.7, +70.1] | j24 +40.1 [+17.3, +63.3] |
| j25 +1.7 [−22.0, +25.5] | j26 +19.1 [−4.4, +42.8] | j27 +28.7 [+6.1, +51.6] | j28 +43.7 [+21.3, +66.4] |
| j29 +34.0 [+11.7, +56.5] | j30 +6.1 [−17.3, +29.5] | j31 +25.2 [+2.8, +47.9] | j32 +3.5 [−19.8, +26.7] |

The runs average +17.6 (standard deviation 17.0 against 11.7 for the binomial error of one
run; the residual after the main effects, 10.8, is at the binomial level, so the main effects
explain the spread). The main effects, high level minus low level, with a standard error of
4.1 from the binomial error:

| Factor | Effect | z |
|---|---|---|
| `EARLY_MINE_PER_CELLS` | +18.6 | +4.5 |
| `SHAPE_REACH` | −14.0 | −3.4 |
| `BLOCK_NEIGHBOURS` | −11.0 | −2.7 |
| `SURPLUS_SHARE` | −6.4 | −1.5 |
| `IDLE_LEVEL` | +5.6 | +1.4 |
| `SCORE_TURNS`, `MAX_TOWER_VARIANTS` | +5.3 each | +1.3 |
| `SPOT_REACH` | −4.9 | −1.2 |
| `GAP`, `MAX_NODES` | +4.6, +4.5 | +1.1 |
| `EARLY_MINE_TURN` | +3.3 | +0.8 |
| `MIN_TURNS_LEFT` | −3.0 | −0.7 |
| `CUTS_KEPT` | +2.6 | +0.6 |
| `OPENING_AFTER_CONTACT` | +0.8 | +0.2 |
| `STOP_TURN` | −0.1 | −0.0 |

Six factors have `loi`'s value at one of their two levels (`SURPLUS_SHARE`,
`OPENING_AFTER_CONTACT`, `SHAPE_REACH`, `BLOCK_NEIGHBOURS` and `SPOT_REACH` at the low one,
`IDLE_LEVEL` at the high one). Five of them are better at `loi`'s level (`SHAPE_REACH` and
`BLOCK_NEIGHBOURS` clearly), and `OPENING_AFTER_CONTACT` is even. The main effects predict
`loi` itself at about +38, near what its controls
measured (+46.8 ± 8.3): the runs' lower average is the cost of moving those six away from
`loi`, not a curvature. The one factor that could move past `loi` is
`EARLY_MINE_PER_CELLS`, centred on `loi`'s 3: 4 (fewer early mines) beat 2 by 18.6, about
+9 predicted for 4 over `loi`.

## The step towards the effects

`mine4` (`EARLY_MINE_PER_CELLS` 4 on `loi`) was screened in E193's confirmation, against
`ice-and-fire-v045` (which is `loi`), 1,600 pairs on fresh maps: −3.3 [−12.7, +6.1], and
−4.6 [−14.2, +5.1] with E193's `f5`. The predicted +9 did not hold: the effect measured
between 2 and 4 is mostly a loss at 2. Around `loi`, these 15 constants have no step worth
taking. Dropped; the design's runs stay on this branch, reachable on `claude/archive` once it
is archived (ADR 0065).

---
id: E129
date: 2026-11-26
pull_request: "#389"
parent: ice-and-fire-v032
hypothesis: Valuing the distinct cells our towers protect (each tower's cell and its neighbours, a cell protected twice counting once), near the enemy or everywhere, instead of or beside a flat value per tower, places towers where they guard the front and coordinates them, and beats ice-and-fire-v032.
short: "Valuing the distinct cells our towers protect, alone (run as E095) or with a guard zone and an early step and guard (run as E096), places towers where they guard the front and beats `ice-and-fire-v032`"
change: The shared evaluation (`tactics/src/eval.rs`) counts 2 for each distinct active cell a side's towers protect (`COVER_WEIGHT`, `covered`) in place of 10 for each of its active towers.
release: none
sprt: inconclusive
elo: "+5.4 [+0.9, +9.9]"
pairs: 8000
full_time: none
screening: "the change alone; the combination was rejected, −7.4 after 1,120 pairs (#389)"
decision: dropped
cg_rank: none
---

*Run on #389 as E095 (2026-11-26) and E096 (2026-11-27); recorded together as E129 when #389 was closed, since main had given E095, E096 and the release number `ice-and-fire-v033` to other experiments. The candidate called `ice-and-fire-v033` below was never released. In the text below, E095 and E096 are this entry's two parts, and E092 to E094 are that day's experiments on the branch `claude/ice-and-fire-e093-early-hold` (the guard zone, the early step and guard, near4-fwd2), not main's entries of those numbers.*

## Why

The owner (2026-11-26): count the cells our towers protect, the cell and
its neighbours, so that towers are coordinated and a cell protected twice
counts once. v032 counts 10 a tower wherever it stands. At the start of
game turn 13 in v032's 195 CodinGame games against zasmu (boards with two
towers or more), v032's 3.3 towers protect 13.4 active cells counted with
overlaps, 12.1 distinct (10% double); zasmu's 3.0 towers 12.5 and 11.5 (8%).
E092 found that removing the flat value alone loses (-34.9): a value per
protected cell gives it back where the tower guards.

## The change

The variants were screened on the branch `claude/ice-and-fire-e093-early-hold`
(with the switches of E092 to E094, the dropped experiments of the same
day, all off), where `COVER_WEIGHT` (0 in v032) counted each distinct
active cell of a side protected by one of its active towers, `COVER_NEAR`
limited them to those near the enemy, and `TOWER_VALUE` and
`EARLY_TOWER_VALUE` held the 10 a tower.

The candidate, `ice-and-fire-v033`, is cover2 alone on `main`:
`tactics/src/eval.rs` counts `COVER_WEIGHT` (2) for each active cell of
`covered` (a side's active towers' cells and the cells next to them, among
its active cells) in place of 10 an active tower. At 300 tries a search, it
chooses the same plan as the screened commit (`fdbf02798bdd`) on 300 of
v032's CodinGame positions out of 300.

## Screening

Each variant against `ice-and-fire-v032`, 1,600 pairs over two shards (the
owner's choice), full games, no faults (run 45911286905):

| Variant | Flat value per tower | Per protected cell | Which cells | Elo |
|---|---|---|---|---|
| cover2 | 0 | 2 | all | +16.3 [+6.2, +26.4] |
| cover3 | 0 | 3 | all | -2.0 [-12.1, +8.2] |
| cover3-near3 | 0 | 3 | within 3 steps of the enemy | -16.5 [-26.6, -6.4] |
| cover5-near3 | 0 | 5 | within 3 steps | -36.4 [-47.2, -25.7] |
| tv10-cover1-near3 | 10 | 1 | within 3 steps | -23.7 [-33.9, -13.6] |
| tv10-cover2-near3 | 10 | 2 | within 3 steps | -20.2 [-31.1, -9.4] |
| tv5-cover2-near3 | 5 | 2 | within 3 steps | -12.6 [-22.7, -2.5] |
| near4-fwd2-cover3-near3 | 0 | 3 | within 3 steps, with E094's near4-fwd2 | -6.5 [-17.1, +4.1] |

cover2, 2 a distinct protected cell in place of 10 a tower, is the first
variant of the day whose interval lies above 0 at 1,600 pairs. Counting
only the cells near the enemy loses in every form, the more the heavier;
3 a cell is level.

## SPRT

On #389 (run 45953687366), against `ice-and-fire-v032`, in blocks of 10
pairs over 8 calibrated runners:

```
ice-and-fire-v033 vs ice-and-fire-v032: 16000 games, 8000 complete pairs
  ice-and-fire-v033: 8124 wins, 0 draws, 7876 losses (score 50.8%)
  Elo of ice-and-fire-v033 over ice-and-fire-v032: +5.4 [+0.9, +9.9] (95%, from pairs)
  ice-and-fire-v033 faults: 3 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v032 faults: 1 timeouts, 0 crashes, 0 invalid answers
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 0.74 (bounds -2.94, 2.94) after 8000 pairs
Verdict: INCONCLUSIVE after 8000 pairs
```

A gain, its interval above 0, but about a third of the screening's +16.3
and below the +10 the test is set for. The owner (2026-11-27): stack E094's
near4-fwd2 on cover2 and screen the combination before a new candidate.

## The combination (E096 on #389)

### Why

E095's candidate, `ice-and-fire-v033` (cover2: 2 for each distinct active
cell a side's towers protect, in place of 10 a tower), ended its SPRT
inconclusive at +5.4 [+0.9, +9.9] after 8,000 pairs (#389). The owner
(2026-11-27) chose to stack E094's near4-fwd2 on it (guard towers only
within 4 steps of the enemy; up to game turn 10, the step and guard also
from units within 2 steps of it) and screen the combination before a new
candidate.

cover2 was chosen on the screening's own games (the game's seed), which is
part of why its screening said +16.3 and its SPRT +5.4. This screening
plays other games (seed 20261127), with cover2 alone as the control.

### The change

The variants were screened on the branch `claude/ice-and-fire-e093-early-hold`,
with the switches of E092 to E095 (the others off). The candidate,
`ice-and-fire-v033`, is cover2-near3-fwd2 alone on #389, the pull request
of E095's first candidate:

- `tactics/src/eval.rs` (E095): `COVER_WEIGHT` (2) for each active cell of
  `covered` (a side's active towers' cells and the cells next to them,
  among its active cells) in place of 10 an active tower.
- `bots/plan/src/actions.rs` (E092): `GUARD_NEAR` (3): E026's guard offers
  a tower for the cells the enemy can take only on cells at most 3 steps,
  over non-void cells, from the enemy's active cells or units
  (`guard_zone`); the HQ guard is not bound by it.
- `bots/plan/src/actions.rs` (E093): up to game turn `EARLY_UNTIL` (10),
  E070's step and guard is also offered from our units on cells at most
  `STEP_GUARD_NEAR` (2) steps from the enemy's active cells or units.

At 300 tries a search, it chooses the same plan as the screened commit
(`2d5027badbcd`) on 300 of v032's CodinGame positions out of 300.

### Screening

Each variant against `ice-and-fire-v032`, 1,600 pairs over two shards,
seed 20261127, full games, no faults (run 45961697357). All carry cover2
(`COVER_WEIGHT` 2, `TOWER_VALUE` and `EARLY_TOWER_VALUE` 0):

| Variant | Added to cover2 | Elo |
|---|---|---|
| cover2 | nothing (the control) | +12.4 [+2.4, +22.4] |
| cover2-near4 | `GUARD_NEAR` 4 | +13.5 [+3.4, +23.6] |
| cover2-fwd2 | `STEP_GUARD_NEAR` 2 | +15.4 [+5.1, +25.8] |
| cover2-near3-fwd2 | `GUARD_NEAR` 3, `STEP_GUARD_NEAR` 2 | +19.1 [+9.0, +29.3] |
| cover2-near4-fwd2 | `GUARD_NEAR` 4, `STEP_GUARD_NEAR` 2 | +9.3 [-0.8, +19.5] |
| cover2-near5-fwd2 | `GUARD_NEAR` 5, `STEP_GUARD_NEAR` 2 | +19.1 [+8.6, +29.7] |
| cover2-near4-fwd3 | `GUARD_NEAR` 4, `STEP_GUARD_NEAR` 3 | +4.1 [-6.2, +14.4] |
| cover2-near4-fwd2-hqnow | the same, `HQ_GUARD_TURNS` 1 | +15.2 [+4.8, +25.6] |

Every variant leans above v032 on these new games, six of eight with an
interval above 0; cover2 alone measures +12.4 here (+16.3 on the
screening's games, +5.4 in its SPRT). The differences between the variants
(4 to 19) are within their intervals: the guard zone and the early step
and guard add little or nothing that this screening can tell from cover2.
The owner chose cover2-near3-fwd2 as the candidate (2026-11-27).

### SPRT

The combination's SPRT against `ice-and-fire-v032`, on #389 at c6f7beb
([run 45965638874](https://github.com/Arthur-Vat/codingame-bots/actions/runs/45965638874)),
was rejected:

```
ice-and-fire-v033 vs ice-and-fire-v032: 2240 games, 1120 complete pairs
  Elo of ice-and-fire-v033 over ice-and-fire-v032: -7.4 [-19.8, +4.9] (95%, from pairs)
  ice-and-fire-v033 faults: 1 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v032 faults: 0 timeouts, 0 crashes, 0 invalid answers
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR -3.13 (bounds -2.94, 2.94) after 1120 pairs
```

## Result

Dropped. Counting the distinct cells towers protect (cover2) was
inconclusive alone (+5.4 [+0.9, +9.9] after 8,000 pairs), and with the
guard zone and the early step and guard it was rejected (-7.4 after 1,120
pairs), though six of eight combinations had screened above v032. The
release number went to E095 (both flanks) on main.

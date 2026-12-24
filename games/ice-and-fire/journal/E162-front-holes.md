---
id: E162
date: 2026-12-17
pull_request: "#497"
parent: ice-and-fire-v043
hypothesis: Charging the evaluation, at game turns 7 to 12, for each hole in our front (an active cell next to the enemy's land with no unit of ours, not the HQ and not guarded by a tower), which an enemy level 1 takes for 10 gold or a move, keeps fewer cheap entries open at the contact and beats `ice-and-fire-v043`.
short: "Charging the evaluation at game turns 7 to 12 for each hole in our front (no unit, no tower guard), which an enemy level 1 takes for 10 gold or a move, keeps fewer cheap entries open at the contact and beats `ice-and-fire-v043`"
change: "`HOLE` and `HOLE_TURNS` in `bots/plan/src/eval.rs`: `HOLE` times the enemy's holes less ours, at game turns `HOLE_TURNS` only; 0 is v043."
release: none
sprt: not run: within noise in screening
elo: none
pairs: none
full_time: none
screening: "within noise in screening (h4 +6.3, h3o +4.8, h3 +3.0, the control −0.0; 1,600 pairs each)"
decision: dropped
cg_rank: not reported
---

## Why

In the study behind E161 (1,361 CodinGame games of v040 to v043 against the top 10),
the cells that zasmu takes from us in game turns 7 to 14 are mostly empty cells of our
front entered by its level-1 units, by a move (2.5 a game) or a training (2.6), against
1.2 and 1.8 the other way; each reply of zasmu's takes 11 to 14% of our front cells,
ours 4 to 6% of its. Its level-3 units also take our towers about once a game (we take
its 0.26 times). The threat term already counts every cell the enemy can take at its
next turn, at any price; this term charges more for those it takes for the least, at
the turns where the contact is decided.

## Variants

Played locally against `ice-and-fire-v043`, 200 pairs each on the maps of seed 31.

| Variant | `HOLE` | `HOLE_TURNS` |
| --- | --- | --- |
| `control` | 0 | (v043) |
| `h3` | 3 | 7 to 12 |
| `h6` | 6 | 7 to 12 |
| `h10` | 10 | 7 to 12 |
| `h6all` | 6 | 7 to 200 |

## Result

Local games against `ice-and-fire-v043`, 200 pairs (400 games) each, two jobs,
CodinGame's limits with a tolerance of 20 ms; no fault on either side. Holes are the mean
holes of a side after its own move at game turns 7 to 12; cells are the active cells at
turn 12 (scratch script, not kept).

| Variant | Maps (seed) | Elo over v043 [95%] | Holes (variant / v043) | Active cells at turn 12 (variant / v043) |
| --- | --- | --- | --- | --- |
| `h3` | 31 | +10.4 [−20.8, +41.8] | 0.16 / 0.21 | 35.1 / 34.4 |
| `h3` | 41 | +12.2 [−17.3, +41.8] | | |
| `h6` | 31 | −20.9 [−51.5, +9.5] | 0.15 / 0.22 | 34.9 / 34.6 |
| `h10` | 31 | −33.1 [−64.8, −2.0] | 0.14 / 0.24 | 35.0 / 34.7 |
| `h6all` | | not run: `h6` already lost at turns 7 to 12 | | |

Holes are rare in v043's play against itself (about 0.2 a position), so the term changes
few decisions. The lightest weight is level or slightly ahead on two sets of maps; the
heavier ones lose, more with the weight.

## Screening

A second round on GitHub against `ice-and-fire-v043` (`screen.yml`, run
[50101512619](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50101512619)),
1,600 pairs in 2 shards, the run's own maps, no faults: `h2`, `h3` and `h4` the weight of a
hole (2 to 4), and `h3w`, `h3l`, `h3o` and `h3t` `h3` with the hole options of commit
`5ab3e3724`.

| Experiment | Variant | Elo over ice-and-fire-v043 [95%] |
|---|---|---|
| E162 | control | −0.0 [−5.4, +5.4] |
| E162 | h3 | +3.0 [−7.8, +13.9] |
| E162 | h2 | +2.2 [−8.2, +12.6] |
| E162 | h4 | +6.3 [−3.9, +16.5] |
| E162 | h3w | +4.6 [−5.8, +14.9] |
| E162 | h3l | +4.3 [−5.9, +14.6] |
| E162 | h3o | +4.8 [−5.4, +14.9] |
| E162 | h3t | +3.3 [−7.5, +14.0] |

Every variant is a few points above the control, all within the noise. Dropped: too small to
follow alone. The code stays reachable on `claude/archive` (ADR 0065).

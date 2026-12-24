---
id: E138
date: 2026-12-03
pull_request: "#444"
parent: ice-and-fire-v038
hypothesis: E068's tower wall, which counts each frontier cell an active tower guards and so counts a tower's own cell when the tower stands on the front, values towers on the front more than towers one step back, which guard the same front cells; counting only the frontier cells next to a tower, not its own, at game turns 7 to 14 or always, beats ice-and-fire-v038.
short: "E068's tower wall not counting a tower's own cell, at game turns 7 to 14 or always, so that a tower on the front counts no more than one a step back, beats `ice-and-fire-v038`"
change: "`wall` (`bots/plan/src/eval.rs`) counts, under `WALL_OWN_CELL` off, the frontier cells next to an active tower, so a tower's own cell only when another tower is next to it (`wall_without_own_cells`), from game turn `WALL_OWN_FROM` to `WALL_OWN_UNTIL`; on a branch of main (v038) with E133's review nits."
release: none
sprt: "not run: level with v038 in the screening"
elo: none
pairs: none
full_time: none
screening: "level with v038 in screening (own14 −4.3, ownall +1.3; control −8.3; 800 pairs)"
decision: dropped
cg_rank: none
---

## Why

After [E137](E137-front-towers.md), the owner suggested reworking tower
placement and the position's evaluation together (2026-12-03). An offline
fit on the towers of
[the comparison with zasmu](../research/codingame/2026-12-03-zasmu-towers.md)
was tried first, but the owner warned that such observational data is
biased: towers on the front stand where the fight is, and a tower that
stood elsewhere cannot say whether this one would have. No causal
conclusion was drawn from it, and the owner chose a plain test of the one
part of the evaluation that favours towers on the front.

E068's wall gives 8 for each frontier cell of ours (next to an enemy cell)
that an active tower guards. A tower on the front guards its own cell too,
so it counts one more cell than the same tower one step back, which guards
the same front cells next to it.

## The variants

| Variant | Change |
| --- | --- |
| control | none (`WALL_OWN_CELL` on: v038 with E133's review nits) |
| own14 | a tower's own cell not counted at game turns 7 to 14 |
| ownall | a tower's own cell never counted |

## Screening

Run [47150341097](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47150341097)
on GitHub, 800 pairs a variant against `ice-and-fire-v038` on the run's own
maps, 4 shards, at CodinGame's speed:

| Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- |
| control | −8.3 [−19.5, +2.9] |
| own14 | −4.3 [−19.5, +10.8] |
| ownall | +1.3 [−13.8, +16.4] |

One timeout in ownall's 1,600 games (v038 two in those games), none
elsewhere.

## What was learned

Level: neither variant differs from v038 or from the control. The owner
asked to keep it open while [E139](E139-structural-towers.md) tried a
structural change to tower placement, and dropped both once E139 was level
too (2026-12-03).

The code stays on the branch `claude/ice-and-fire-e138-wall-own-cell` (the
control at commit `7d5eba03`, the variants after it).

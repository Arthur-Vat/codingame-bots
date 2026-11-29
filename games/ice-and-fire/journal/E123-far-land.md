---
id: E123
date: 2026-11-29
pull_request: "none yet"
parent: ice-and-fire-v036
hypothesis: Zasmu trains its level-1 units in turns 5 to 8 farther from the fight than we do, claiming land the enemy does not contest; counting our land far from the enemy's in the early middle game makes our search spend on that land too, and beats ice-and-fire-v036.
change: From game turn 7 to 14, each active cell of a side at least 4 steps from the enemy's land adds `FAR` (1 or 2) to its score, ours less the enemy's (a new term, off in v036); or E076's Voronoi term at weight 1.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

In our CodinGame games of v033 and later against zasmu, matched by the cells
legal for a training, zasmu trains more of its level-1 units of game turns
5 to 8 at 6 steps or more from the front than we do, though we train
slightly more of them (the level-1 study,
[2026-11-28-level-one-units.md](../research/codingame/2026-11-28-level-one-units.md);
it holds with exact copies left out and maps resampled, ADR 0063). The owner
suggested (2026-11-29) training there too, maybe by favouring more land than
the opponent even away from the fight, and chose this screening ("Screen far
and vor1"). In our own games, training far did not go with winning, so
the land it claims is the more likely reason.

Past attempts: E076's Voronoi term (each cell nearer to a side's land than to
the enemy's counts for it until game turn 14) was level alone (+2.6) and
gained +15.2 at weight 1 in one combination; E095 made the opening hold
both flanks (+49.8), but from game turn 7 the search's evaluation has no
term for land far from the enemy.

## The change

On the branch `claude/ice-and-fire-e123-far-land`, in
`bots/plan/src/eval.rs`: `FAR`, `FAR_STEPS` (4), `FAR_FROM` (7),
`FAR_UNTIL` (14), `far` and `far_cells`; the term is added outside E116's
weights, like E121's, and the analysis mode `terms` counts it in `fixed`.
With `FAR` at 0, the answers are v036's.

## Screening

Pending.

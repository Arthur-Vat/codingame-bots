---
id: E123
date: 2026-11-29
pull_request: "#420"
parent: ice-and-fire-v036
hypothesis: Zasmu trains its level-1 units in turns 5 to 8 farther from the fight than we do, claiming land the enemy does not contest; counting our land far from the enemy's in the early middle game makes our search spend on that land too, and beats ice-and-fire-v036.
short: "Counting land at least 4 steps from the enemy's in game turns 7 to 14 (or the Voronoi term at weight 1) makes the search claim uncontested land as zasmu does, and beats `ice-and-fire-v036`"
change: From game turn 7 to 14, each active cell of a side at least 4 steps from the enemy's land adds `FAR` (1 or 2) to its score, ours less the enemy's (a new term, off in v036); or E076's Voronoi term at weight 1.
release: none
sprt: not run: every variant lost in screening
elo: none
pairs: none
full_time: none
screening: "lost in screening (far land at 1 −7.3, at 2 −14.7, Voronoi at 1 −25.9; control −3.8; 3,200 pairs each)"
decision: dropped
cg_rank: none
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

Correction (2026-11-29, after the screening): the turn 5-8 gap is a seat
effect, not zasmu's play; the blue seat trains at turn 5, whoever plays it,
and zasmu was blue in most of these games
([the level-1 note](../research/codingame/2026-11-28-level-one-units.md),
"Correction: seat").

## The change

On the branch `claude/ice-and-fire-e123-far-land`, in
`bots/plan/src/eval.rs`: `FAR`, `FAR_STEPS` (4), `FAR_FROM` (7),
`FAR_UNTIL` (14), `far` and `far_cells`; the term is added outside E116's
weights, like E121's, and the analysis mode `terms` counts it in `fixed`.
With `FAR` at 0, the answers are v036's.

## Screening

Against `ice-and-fire-v036`, 3,200 pairs a variant, 5 shards, at
CodinGame's real limits
([run 46246335176](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46246335176)):

| Variant | What | Elo over v036 [95%] |
| --- | --- | ---: |
| `control` | off | −3.8 [−9.2, +1.6] |
| `far1` | far land counted 1 more | −7.3 [−14.5, −0.0] |
| `far2` | far land counted 2 more | −14.7 [−22.2, −7.2] |
| `vor1` | Voronoi term at 1 | −25.9 [−33.5, −18.3] |

Commits: `control` `77d0aaf`, `far1` `e5fffff`, `far2` `39a79df`, `vor1`
`3171648`. Faults: two timeouts of `far1` and one of `vor1` in 6,400 games
each.

## What was learned

Every variant lost, and the more land away from the enemy counted, the
more. Valuing land on its own, beyond what the search already counts
(active cells, income, the shape), probably pulls the search away from the
contact in turns 7 to 14, where v036 does better; this was not measured.
Zasmu's far trainings in turns 5 to 8 may rather be a matter of the opening
(our turns 1 to 6 are planned by E095's opening, the search plays from turn
7), not tested here. The Voronoi term, which gained +15.2 in one of E076's
combinations, loses on v036.

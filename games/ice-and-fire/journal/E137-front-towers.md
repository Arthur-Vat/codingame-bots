---
id: E137
date: 2026-12-03
pull_request: "#443"
parent: ice-and-fire-v038
hypothesis: At game turns 7 to 10 at a level lead, our towers on a cell next to the enemy's land stand five turns later in 56% of cases (zasmu's 90%), ours two steps from it in 80%, and those that fall are taken by a level 3 trained on their cell; a tower on the front counted less at game turns 7 to 14 when the enemy can pay a level 3 within two turns makes the search build it one step back (two steps from the enemy's land), and beats ice-and-fire-v038.
short: "A tower on a cell next to the enemy's land counted less at game turns 7 to 14 when the enemy can pay a level 3 within two turns, so that the search builds it one step back, beats `ice-and-fire-v038`"
change: The plan bot's evaluation charges `FRONT_TOWER` for each active tower of a side on one of its frontier cells (next to an enemy cell), counted only when the enemy's gold and two incomes reach 30 (`front_towers`, `bots/plan/src/eval.rs`), ours less theirs (a charge on ours, a credit for theirs), at game turns 7 to 14; on a branch of main (v038) with E133's review nits.
release: none
sprt: "not run: every variant at or below v038 in the screening"
elo: none
pairs: none
full_time: none
screening: "at or below v038 in screening (front10 −6.5, front20 −28.3; control +4.3; 800 pairs)"
decision: dropped
cg_rank: none
---

## Why

The owner asked to improve tower placement and to compare ours with
zasmu's first, then chose this experiment (2026-12-03, "Write it up, then
E137"). The comparison,
[research/codingame/2026-12-03-zasmu-towers.md](../research/codingame/2026-12-03-zasmu-towers.md),
found our towers as useful as zasmu's on the enemy's next turn, but shorter
lived. The gap is widest at game turns 7 to 10 at a level lead, for towers
on a cell next to the enemy's land: 56% of ours stand five turns later,
against 90% of zasmu's, and 80% of ours two steps from the enemy's land.
92% of our towers on the front that fall are taken by a level 3 trained on
their cell, a median four turns
after the build. A tower one step back (two steps from the enemy's land)
still protects the front cells next
to it, and the enemy must first take one of them or bring a level 3 next
to it.

The evaluation values a tower at 10 (at the towers weight) and E068's wall
at 8 for each frontier cell it guards, so a tower on the front, which
guards itself, counts more than one a step back.

## The variants

| Variant | Change at game turns 7 to 14 |
| --- | --- |
| control | none (v038 with E133's review nits) |
| front10 | `FRONT_TOWER` 10: a tower on the front counts 10 less when the enemy's gold and two incomes reach 30 |
| front20 | `FRONT_TOWER` 20 |

## Screening

Run [47143440276](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47143440276)
on GitHub, 800 pairs a variant against `ice-and-fire-v038` on the run's own
maps, 4 shards, at CodinGame's speed:

| Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- |
| control | +4.3 [−6.4, +15.0] |
| front10 | −6.5 [−21.8, +8.8] |
| front20 | −28.3 [−43.3, −13.4] |

## What was learned

Dropped: front10 is level with v038 and 11 below the control, front20
clearly weaker. Our towers on the front are worth what the evaluation gives
them, although they fall more often than zasmu's. Like E075, E110, E112 and
E136, a change of where towers go loses while the evaluation still values
positions the same way. The owner and Claude agreed (2026-12-03) to model
towers in the evaluation instead: what a tower protects, and whether it
stands when the enemy can pay a level 3 in two or three turns, fitted first
on the towers of the comparison (E138).

The code stays on the branch `claude/ice-and-fire-e137-front-towers` (the
control at commit `a4fd2061`, the variants after it).

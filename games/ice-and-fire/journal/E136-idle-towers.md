---
id: E136
date: 2026-12-03
pull_request: "none: the dropped entry lands from a branch of main (ADR 0062)"
parent: ice-and-fire-v038
hypothesis: At game turns 8 to 15 zasmu builds as many buildings a turn as we do but more of them mines (0.32 mines and 0.60 towers as red, v037 0.23 and 0.69); a tower that guards nothing the enemy can take at its next turn counted less there (or the tower wall not counted there) shifts our building budget toward mines while keeping the towers that guard, and beats ice-and-fire-v038.
short: "A tower that guards nothing the enemy can take counted less at game turns 8 to 15, or the tower wall not counted there, so that the building budget goes to mines as zasmu's does, beats `ice-and-fire-v038`"
change: On E133's branch (candidate ice-and-fire-v038, waiting under ADR 0062) with E133's review nits, the plan bot's evaluation charges `IDLE_TOWER` for each active tower of a side whose cell and neighbours hold none of its cells in the enemy's reach (`idle_towers`, `bots/plan/src/eval.rs`), ours less theirs, at game turns 8 to 15; or, with `WALL_OFF_MID`, E068's tower wall counts nothing at those turns.
release: none
sprt: "not run: every variant below v038 in the screening"
elo: none
pairs: none
full_time: none
screening: "every variant lost in screening (idle10 −17.8, idle20 −49.0, the wall off −52.5; control +3.0; 800 pairs)"
decision: dropped
cg_rank: none
---

## Why

The owner chose this experiment (2026-12-03, "Mines over idle towers")
after E135 (more turns of income in the pressure term) lost 42 to 81 Elo,
and after the study of zasmu's mines
([research/codingame/2026-12-03-zasmu-mines.md](../research/codingame/2026-12-03-zasmu-mines.md)):
at game turns 8 to 15 zasmu keeps as much gold as we do and builds as many
buildings, but more mines and fewer towers; with 50 gold or more and a free
spot it builds a mine on 36% of its plies, we on 11% to 15%, and builds a
tower on 48% to 52% against our 60% to 62%. Our losses to older releases
slide from those turns behind in income
([research/2026-12-03-losses-to-older-releases.md](../research/2026-12-03-losses-to-older-releases.md)).

Our towers are valued by the shared evaluation (10 each, at the towers
weight) and by E068's wall: 8 for each frontier cell a tower guards,
whether or not the enemy could take it. A frontier tower guarding three
frontier cells thus counts more than its 15 gold. E075 built towers only
when the enemy's next turn could take what they guard and came out level
or weaker; here only the turns 8 to 15 change, and the gold an idle tower
does not take is left to the search (a mine, a training, or kept).

An idle tower: neither its cell nor a neighbour is one of the side's
active cells that the enemy can take at its next turn (`reach`, the cells
its chains of trainings reach for its gold and income after its units of
level 2 or more step).

## The variants

| Variant | Change at game turns 8 to 15 |
| --- | --- |
| control | none (v038 with E133's nits) |
| idle10 | `IDLE_TOWER` 10: an idle tower counts 10 less |
| idle20 | `IDLE_TOWER` 20 |
| nowall | `WALL_OFF_MID`: the tower wall counts nothing |

## Screening

Run 47114400198 on GitHub, 800 pairs a variant against
`ice-and-fire-v038` on the run's own maps, 4 shards, at CodinGame's speed:

| Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- |
| control | +3.0 [−7.8, +13.9] |
| idle10 | −17.8 [−32.7, −3.0] |
| idle20 | −49.0 [−64.8, −33.4] |
| nowall | −52.5 [−67.9, −37.3] |

Before it, 40 local pairs of each against v038 (seed 136, time scale
0.256), towers and mines built a game at game turns 8 to 15: nowall 2.25
towers and 1.02 mines against v038's 2.79 and 1.23; idle20 2.48 and 1.52
against 2.79 and 1.48. Fewer towers, but the gold did not go to mines.

## What was learned

Dropped: every variant loses, the more the fewer towers (idle10 only
narrowly). Our towers at game turns 8 to 15 are worth more than the measure
of "idle" says, probably because a tower that guards no cell the enemy can
take at its next turn still stops what it could take at the turn after, and
the tower wall that E068 took from zasmu pays at those turns too. The gold
the towers did not take did not go to mines either. zasmu's mines more
likely come with its larger land than from fewer towers: it keeps its own
tower walls too (at game turns 15 to 25 it guards 75% to 85% of its
frontier, E068).

The code stays on the branch `claude/ice-and-fire-e136-idle-towers` (the
control at commit `8cf936a7`, the variants after it).

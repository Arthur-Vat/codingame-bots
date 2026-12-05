---
id: E143
date: 2026-12-05
pull_request: "none yet"
parent: ice-and-fire-v039
hypothesis: The search leaves mine spots unclaimed, near our land or near the front, because a spot we own without a mine counts nothing beyond its cell; counting each owned spot more, from earlier turns and near the front too, makes the search train onto spots sooner and beats ice-and-fire-v039.
change: E141's claimed-spot value (`eval::SPOT_CLAIM`, off in v039) switched on, larger, and widened by two new switches, all in the search's evaluation, none acting before the search: the first game turn it counts (`eval::SPOT_FROM`, 9 in E141) and the share it counts for a spot the enemy can take at its next turn (`eval::SPOT_EXPOSED_SHARE`, 0 in E141).
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The owner (2026-12-05): "could you reward more getting mines spot quicker? I still noticed unclaimed mine spots, or not training directly on mine spots when it was possible", after "I am not talking about chains, just direct train of a single unit (for an unclaimed mine spot)".

The generator already offers the search a single training on every neutral cell next to our active land, mine spots included (`actions::generate`): a direct training onto a spot is never missing from the search's choices. What decides is the evaluation. In v039, a spot we own and have no mine on counts as any other cell; only a built mine counts more (`eval::mines`). So the search takes a spot only when the cell is worth it for itself, and claims it later, if ever, when a mine can be paid for.

E141 had a value per owned spot (`SPOT_CLAIM`), from game turn 9 to 20, only for spots the enemy cannot take at its next turn. At 2, it came out level (+15.6 against +14.6 for the same bot without it); chains of trainings toward spots (`SPOT_REACH`) and a unit sent toward a spot before the search (`SPOT_SEED`) lost. A larger value was not screened.

## Change

Every switch is a constant of the plan bot, set as in v039 on the branch's head (this branch starts from E142's, whose switches stay as in v039 unless a variant says otherwise):

- `eval::SPOT_CLAIM` (0 in v039): what each mine spot on a side's active cells counts for it, with or without a mine, beside the cell itself. The evaluation adds ours and subtracts the enemy's.
- `eval::SPOT_FROM` (new, 9) and `SPOT_UNTIL` (20): the game turns on which it counts. The search plays from game turn 7 (`search::HANDOVER_TURN`).
- `eval::SPOT_EXPOSED_SHARE` (new, 0): the percent of `SPOT_CLAIM` that a spot the enemy can take at its next turn counts.

## Screening

To come: each variant against `ice-and-fire-v039` on GitHub (`screen.yml`), 1,600 pairs in 2 shards, the run's own maps.

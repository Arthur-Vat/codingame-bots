---
id: E142
date: 2026-12-05
pull_request: "#462"
parent: ice-and-fire-v039
hypothesis: In the middle game we leave the mine spots 2 to 5 steps from the enemy empty about twice as often as zasmu and keep the gold; a search that values those mines and charges kept gold spends it on income and beats ice-and-fire-v039.
short: "Mines valued on the spots near the front and kept gold charged, so that the search builds mines where zasmu does, beat `ice-and-fire-v039`"
change: "The candidate (the screenings' `expf`): a mine on a side's active cells that the enemy can take at its next turn counts the same bonus beyond its income as a safe one (`eval::MINE_EXPOSED_SHARE` 100), mines still offered only on the costliest spots for the enemy to reach (`actions::MINE_SPOT`, as in v039). The other switches screened stay in the source, off: `SURPLUS_SHARE` (with `SURPLUS_FROM`, `SURPLUS_GOLD`)."
release: ice-and-fire-v040
sprt: accepted
elo: +12.6 [+3.0, +22.2]
pairs: 1600
full_time: +12.6 [+3.0, +22.2]
screening: "exposed mines at full value; screening: +18.5 alone, exposed mines at half +12.2 and +7.8, kept gold charged −14.3, 1,600 pairs each"
decision: promoted
cg_rank: Legend, 2nd of 96 (2nd of 948 overall), score 33.14 (zasmu 37.65), ranking ended 2026-12-05: submitted through the API on the owner's approval (submission 41920331); none of its 160 ranking games lost to a timeout of ours
---

## Why

The owner (2026-12-05): "we should spend a lot for mines in the middle game when there is no immediate threat (rather than keeping gold)", and "mines spot close to the enemy are never used to build a mine, it should be reconsidered".

Measured on 1,676 CodinGame games of v037 to v039 against zasmu (data branch `claude/codingame-games` at `f27274a59`, `ice-and-fire-review codingame-cuts --routing`, `spots.csv`). The rows are the mine spots on a side's active cells at the start of its plies. The columns are the steps from the spot to the nearest enemy cell. Each cell is the share of those spots that hold a mine. Within each side, both seats:

| Side, game turns | 1 step | 2 steps | 3 steps | 4–5 steps | 6+ steps |
| --- | ---: | ---: | ---: | ---: | ---: |
| v037–v039, 8–12 | 1% | 3% | 10% | 11% | 30% |
| zasmu, 8–12 | 1% | 10% | 18% | 31% | 41% |
| v037–v039, 13–20 | 9% | 20% | 34% | 52% | 84% |
| zasmu, 13–20 | 16% | 42% | 64% | 77% | 88% |

At 3 steps, from game turn 13, we hold an empty spot with 30 gold or more on 55 of 100 such spot-plies, zasmu on 31. Observational: zasmu's opponent is us and ours is zasmu.

Two parts of v039 keep such mines out. The evaluation counts a mine's bonus beyond its income (E033, E058) only when the enemy cannot take it at its next turn. Near the front, the enemy's reach covers most spots, so a mine there counts its income alone, against its price. And E141's `MINE_SPOT` offers a mine only on the free spots the enemy needs the most gold to reach, so a nearer spot is never offered while a farther one is free.

E141's screenings lost every rule that built mines before the search (−9 to −42). The switches here act only through the search's evaluation and the actions it is offered.

## Change

Every switch is a constant of the plan bot; on the branch's head they are set as in the candidate, v040 (`MINE_EXPOSED_SHARE` 100, the others as in v039):

- `eval::MINE_EXPOSED_SHARE` (0 in v039): the percent of a safe mine's bonus that a mine the enemy can take at its next turn counts.
- `eval::SURPLUS_FROM` (10), `SURPLUS_GOLD` (30), `SURPLUS_SHARE` (0 in v039): from game turn `SURPLUS_FROM`, a side's gold above `SURPLUS_GOLD` costs it `SURPLUS_SHARE` percent of that excess, beside the gold's own weight (82% since E116). The terms dump counts it among the unweighted charges.
- `actions::MINE_SPOT` (on since E141).

## Screening

Each variant against `ice-and-fire-v039` on GitHub (`screen.yml`, run [47498540611](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47498540611)), 1,600 pairs in 2 shards, the run's own maps; each variant is a commit of this branch:

| Variant | Commit | Settings | Elo over v039 [95%] |
|---|---|---|---|
| ctl | `9810aa972` | as in v039 | +0.2 [-7.7, +8.1] |
| spot | `3c42b7553` | `MINE_SPOT` off | +6.7 [-2.0, +15.4] |
| exph | `8efa5985f` | exposed share 50 | +12.2 [+2.8, +21.6] |
| spotexph | `86146bfc3` | `MINE_SPOT` off, exposed share 50 | +6.1 [-4.1, +16.3] |
| spotexpf | `e1417a497` | `MINE_SPOT` off, exposed share 100 | +11.3 [+1.2, +21.4] |
| sur30 | `61973cc8b` | surplus 50% above 30 gold | -14.3 [-24.3, -4.4] |
| sur50 | `1d5944c78` | surplus 50% above 50 gold | +2.0 [-7.9, +11.8] |
| mix | `2bfc25df5` | `MINE_SPOT` off, exposed share 50, surplus 50% above 30 | -10.4 [-20.6, -0.2] |

Faults stayed at 0 to 3 timeouts in 1,600 pairs, as the baseline's. The control reads +0.2, so the run is not biased. Valuing exposed mines holds up (exph, spotexpf), with or without `MINE_SPOT`; charging kept gold loses from 30 gold and does nothing from 50, and it spoils the mix. The intervals overlap, so which exposed-mine variant is best is not settled.

A confirmation on fresh maps (run [47499883855](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47499883855), 1,600 pairs in 2 shards), the owner's choice in a form, with a new variant `expf` (commit `aad637a11`): `MINE_SPOT` on, exposed share 100:

| Variant | Elo over v039 [95%] |
|---|---|
| ctl | +4.8 [-2.9, +12.5] |
| exph | +7.8 [-2.0, +17.6] |
| spotexpf | +2.2 [-8.5, +12.8] |
| expf | +18.5 [+8.4, +28.6] |

Faults 0 to 4 timeouts in 1,600 pairs. The controls read +0.2 and +4.8; exph measured +12.2 then +7.8, spotexpf +11.3 then +2.2. Valuing exposed mines with `MINE_SPOT` kept holds up in both runs; `expf` has one run only, and differences of about 10 Elo between variants are within what one bot measures from run to run.

The owner chose in a form (2026-12-05) to run the SPRT of `expf`.

## SPRT

On #462 at head `b736ec4`, at CodinGame's speed and real limit, in blocks of 10 pairs over 8 runners, on the candidate's own seed 1138581726947556709 (ADR 0066) ([run 47502537488](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47502537488)): the smoke test against `random` won its 100 pairs; against `ice-and-fire-v039`, after 1,600 pairs (3,200 games), +12.6 [+3.0, +22.2], LLR 3.20 (bounds ±2.94): accepted. Faults: 8 timeouts of v040 and 8 of v039 in 3,200 games, no crash or invalid answer.

The estimate is below +15, so by ADR 0062 the gain would wait for the next experiment's release; the owner chose (2026-12-05, "Ship v040 alone") to release v040 on its own, as with v038.

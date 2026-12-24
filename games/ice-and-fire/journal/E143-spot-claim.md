---
id: E143
date: 2026-12-05
pull_request: "#497"
parent: ice-and-fire-v039
hypothesis: The search leaves mine spots unclaimed, near our land or near the front, because a spot we own without a mine counts nothing beyond its cell; counting each owned spot more, from earlier turns and near the front too, makes the search train onto spots sooner and beats ice-and-fire-v039.
short: "Each mine spot we own counts more, from earlier turns and near the front too, so that the search trains onto unclaimed spots sooner, beats `ice-and-fire-v039`"
change: E141's claimed-spot value (`eval::SPOT_CLAIM`, off in v039) switched on, larger, and widened by two new switches, all in the search's evaluation, none acting before the search: the first game turn it counts (`eval::SPOT_FROM`, 9 in E141) and the share it counts for a spot the enemy can take at its next turn (`eval::SPOT_EXPOSED_SHARE`, 0 in E141).
release: none
sprt: not run: no variant gained in screening
elo: none
pairs: none
full_time: none
screening: "no variant gains in screening (c4 +3.9, c8x50 +2.4, the control −3.0, c16 −45.2; 1,600 pairs each)"
decision: dropped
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

Each variant against `ice-and-fire-v039` on GitHub (`screen.yml`, run [47500246961](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47500246961)), 1,600 pairs in 2 shards, the run's own maps; each variant is a commit of this branch:

| Variant | Commit | `SPOT_CLAIM` | Game turns | Exposed spot share | Other | Elo over v039 [95%] |
|---|---|---:|---|---:|---|---|
| ctl | `f19324264` | 0 | | | as in v039 | -3.0 [-11.1, +5.1] |
| c4 | `ad40ac0f4` | 4 | 9–20 | 0 | | +3.9 [-6.2, +14.0] |
| c8 | `78136796c` | 8 | 9–20 | 0 | | -6.1 [-16.1, +3.9] |
| c16 | `159dd7962` | 16 | 9–20 | 0 | | -45.2 [-55.7, -34.8] |
| c8f7 | `cc6ce7d2d` | 8 | 7–20 | 0 | | -9.1 [-20.1, +1.8] |
| c8x50 | `a0a8a6546` | 8 | 9–20 | 50 | | +2.4 [-7.4, +12.2] |
| c8u40 | `f843a8b60` | 8 | 9–40 | 0 | | -4.8 [-14.8, +5.2] |
| c8exph | `b4f2923aa` | 8 | 9–20 | 0 | E142's `MINE_EXPOSED_SHARE` 50 | -0.9 [-10.9, +9.2] |

Faults stayed at 0 to 2 timeouts in 1,600 pairs, as the baseline's. No variant gains: up to 8 the value is level within the noise (the control reads -3.0), and 16 loses 45 Elo. Starting at turn 7 or lasting to turn 40 does not help; counting spots the enemy can take at half is level. On E142's exposed mines (exph, +12.2 and +7.8 alone), a claim of 8 reads -0.9. A screening does not say why; the games were not looked at.

## What the games show

The owner chose (2026-12-05) to look at games before deciding. 60 pairs each of c8 and c16 against v039, locally at 1.5 times CodinGame's time limits (at its speed, four games at a time timed out in about half the games on the session's machine), replayed with our engine by a scratch command of the review tool (not committed). For every mine spot that became trainable at level 1 next to a side's land from game turn 7 on (the search's turns), how it was taken, by the steps from it to the enemy's land when it opened:

| Bot | Enemy steps | Spots | By a training | By a move | The enemy took it | Never | Plies it waited (median) |
|---|---|---:|---:|---:|---:|---:|---:|
| v039 (against c8) | 1–2 | 83 | 1% | 82% | 10% | 7% | 1 |
| v039 (against c8) | 3–4 | 56 | 2% | 86% | 0% | 12% | 1 |
| v039 (against c8) | 5+ | 76 | 0% | 89% | 3% | 8% | 1 |
| c8 | 1–2 | 82 | 4% | 71% | 13% | 12% | 1 |
| c8 | 3–4 | 68 | 1% | 85% | 3% | 10% | 1 |
| c8 | 5+ | 77 | 3% | 91% | 1% | 5% | 1 |
| c16 | 1–2 | 80 | 2% | 90% | 5% | 2% | 1 |
| c16 | 3–4 | 54 | 2% | 93% | 0% | 6% | 1 |
| c16 | 5+ | 63 | 5% | 90% | 0% | 5% | 1 |

A spot next to our land is taken at once, in about 85% of cases, and almost always by a unit stepping onto it, not by a training; about 1 in 10 is never taken, and near the front about 1 in 10 goes to the enemy. The claim value changes that little: c16 takes the spots near the front more often (90% by a move against v039's 72% to 82%), and still trains onto them in 2% of cases. A unit standing on a spot keeps a mine off it until it leaves (RULES.md, `BUILD`, check 3): each side has about half a unit on its own spots at any ply. These are 120 games a pairing at relaxed limits, and a description, not a cause of the screenings' results.

## The untaken spots on CodinGame

The owner chose (2026-12-05) to study the spots left untaken before any change. CodinGame games of v037 to v039 (the data of the spread study, `research/codingame/2026-12-05-spread.md`), replayed by a scratch table of the review tool (not committed): 1,681 games against zasmu, only 12 against FrancoisB (too few to read). For each mine spot and side, its state at the side's ply of game turn 20, as a share of all the map's spots, in the games that reached it:

| Side | Games | Ours, with a mine | Ours, empty | Ours, a unit on it | The enemy's | Neutral | Neutral, 1 step from the side's land | 2–3 steps | 4+ steps |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| v037–v039 against zasmu | 1,125 | 20% | 16% | 6% | 50% | 8% | 3% | 2% | 4% |
| zasmu against v037–v039 | 1,107 | 34% | 9% | 5% | 44% | 8% | 4% | 2% | 2% |

And each spot that became trainable at level 1 next to a side's land from game turn 7 on, by the steps to the enemy's land then:

| Side | Enemy steps | Spots | By a training | By a move | The enemy took it | Never |
|---|---|---:|---:|---:|---:|---:|
| v037–v039 | 1–2 | 1,803 | 6% | 73% | 12% | 9% |
| v037–v039 | 3–4 | 1,331 | 3% | 81% | 6% | 10% |
| v037–v039 | 5+ | 836 | 3% | 83% | 2% | 12% |
| zasmu | 1–2 | 1,439 | 2% | 75% | 15% | 8% |
| zasmu | 3–4 | 1,150 | 2% | 79% | 7% | 12% |
| zasmu | 5+ | 1,103 | 1% | 83% | 2% | 13% |

We leave as many spots neutral at game turn 20 as zasmu (8% of the map's spots each), take the spots next to our land as he does (mostly by a move; we train onto them more often than he does), and leave as many untaken (about 1 in 10). The gap is elsewhere: at game turn 20 we hold fewer spots (42% of the map's against his 48%) and fewer of ours carry a mine (20% of the map's, about half of ours, against his 34%, about 70%): spots of ours left empty, which E142 addresses. Observational: zasmu's opponent is us and ours is zasmu.

Dropped: no variant gained in screening. The code stays reachable on `claude/archive` (ADR 0065).

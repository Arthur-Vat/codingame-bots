---
id: E155
date: 2026-12-14
pull_request: "#NN"
parent: ice-and-fire-v042
hypothesis: The evaluation's 17 weights fitted to the values the deep teacher (E118, about 84 Elo stronger than v042) gives middle-game positions make today's two half-turn search score positions more as a search two half-turns deeper would, and beat `ice-and-fire-v042`.
change: Step 2 (this commit) adds no change to play. An analysis mode `teacher` of the plan bot (`bots/plan/src/analysis/teacher.rs`) labels each position of a bank with the evaluation's terms and the teacher's value of it, and a study `teacher` of `scripts/study.sh` plays the bot against releases on GitHub, draws middle-game positions of those games and labels them. The candidate's change, the fitted weights, comes with step 3.
release: none yet
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

After E153 and E154, the owner chose (2026-12-14) a bigger bet than another tie-break
or blend of replies: fit the evaluation to the teacher (plan A, the distilled
evaluation of `research/related-games.md`). The plan, approved as a whole:

1. Measure the teacher against v042. If it is not clearly stronger, stop.
2. Label about 30,000 positions with the teacher, on GitHub (the Study workflow).
3. Fit the 17 weights to the teacher's values, from v042's weights.
4. Screen the fitted weights at 25%, 50% and 100% of the way from v042's.
5. SPRT the best against v042.

## Step 1: the teacher against v042

v042's code with the deep step (E118): after today's search, its N best plans and
today's choice are searched again after each of their replies by a whole turn search
of ours from the start of our next turn, in about 2 s of CodinGame's time a turn
(`DEEP_MS`). It can never play on CodinGame. Screened against `ice-and-fire-v042`,
800 pairs a variant, 5 shards, with 6 s of extra tolerance a turn given on a branch
for this run only (`CG_EXTRA_MS=6000`, never merged)
([run 49242660229](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49242660229)):

| Variant | What | Elo over `ice-and-fire-v042` [95%] |
|---|---|---|
| `d8` | the 8 best plans and today's | +84.1 [+68.0, +100.6] |
| `d4` | the 4 best plans and today's | +50.7 [+34.9, +66.8] |
| `control` | main's code, unchanged | −4.8 [−14.9, +5.3] |

No variant had a timeout, crash or invalid answer. Against v034 the same teacher
scored +92.9 (E118): v042's gains since have not closed the gap. `d8` is the teacher
of the next steps.

## Step 2: the labels

The teacher mode runs the teacher with no clock, from the position itself, as the
deep step's own leaf searches do (E141's mines before the search are not played):
today's search with 3,000 tries (about a turn at CodinGame's limit, E144), then each
leaf with 1,500 (about the half turn a leaf gets in play at `DEEP_MS`). Its value of a
position is the best deep score among the candidates, from the side to act, on the
evaluation's scale; each row also holds the evaluation, its 17 terms and the part no
weight touches, as `terms` gives them (E116), today's score, and whether the teacher
plays another plan than today's. In a local trial on positions of self-play, a position
took about 1.8 s.

The study plays the plan bot of the commit studied against a release (each shard one
of `--opponents`): with the bot against itself, a seat-swapped pair repeats one game
and its positions.

## Step 2: what the study gave

[Run 49254471610](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49254471610):
30,000 rows, the 20 shards whole, 125 pairs a shard against v041, v040, v039 or v038
(results branch `claude/study/49254471610`). The fit kept 29,116 (865 decided games and
19 threats to the HQ left out). A test set never fitted on: 1,000 of our positions of
CodinGame games, one per game drawn at random among 2,674, labelled locally by the same
mode (777 kept).

## Step 3: the fit

`research/codingame/2026-12-14-teacher-fit/fit.py`, k = 0.02 (its report:
`fit-report.md`). The loss is on win chances, on held-out games (split by game, so on
maps the fit never saw) and on the CodinGame test set. Today's one-turn search value is
given as the yardstick of what a deeper look adds; "gap" is the share of the distance
from v042's weights to it that a model closes. `capacity.py` compares models on the
same features:

| Model | Parameters | Held-out | Gap | CodinGame test | Gap |
|---|---|---|---|---|---|
| v042's weights | 0 | 0.0380 | | 0.0445 | |
| Linear fit | 17 | 0.0358 | 14% | 0.0383 | 24% |
| Linear, weights blended by game turn | 34 | 0.0346 | 21% | 0.0371 | 28% |
| Small network, 8 hidden units | 169 | 0.0310 | 43% | 0.0323 | 46% |
| Small network, 32 hidden units | 673 | 0.0307 | 45% | 0.0335 | 42% |
| Today's search value | | 0.0217 | 100% | 0.0182 | 100% |

The fitted weights move cells, idle units, mines and income up and the goal term down,
in the same directions at k = 0.01 and 0.03. `voronoi` and `flank` are zero in every
row, and `standing` and `debt` non-zero in fewer than 30: they keep v042's weights.

## Step 4: screening

The linear fit's weights 25%, 50% and 100% of the way from v042's, against
`ice-and-fire-v042`, 1,600 pairs a variant, 5 shards
([run 49260969175](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49260969175)):

| Variant | Weights | Elo over `ice-and-fire-v042` [95%] | Timeouts (baseline's) |
|---|---|---|---|
| `control` | v042's | +2.2 [−5.2, +9.6] | 1 (0) |
| `w25` | `[81, 114, 137, 87, 79, 93, 123, 90, 92, 109, 136, 123, 118, 89, 90, 100, 100]` | −11.9 [−22.7, −1.2] | 3 (2) |
| `w50` | `[81, 118, 149, 88, 78, 89, 123, 87, 88, 112, 146, 126, 126, 90, 80, 100, 100]` | −11.9 [−23.0, −1.0] | 2 (0) |
| `w100` | `[80, 126, 175, 89, 75, 80, 123, 83, 79, 117, 167, 130, 143, 93, 59, 100, 100]` | −23.9 [−35.4, −12.5] | 1 (0) |

Every fitted variant plays worse than v042, more so the further it goes: a better
prediction of the teacher's value of a position did not make better choices. These
games do not say why.

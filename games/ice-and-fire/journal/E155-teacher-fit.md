---
id: E155
date: 2026-12-14
pull_request: "#497"
parent: ice-and-fire-v042
hypothesis: The evaluation's 17 weights fitted to the values the deep teacher (E118, about 84 Elo stronger than v042) gives middle-game positions make today's two half-turn search score positions more as a search two half-turns deeper would, and beat `ice-and-fire-v042`.
short: "Fitting the evaluation's weights to the deep teacher's values of middle-game positions makes the search score positions more as a deeper search would and beats `ice-and-fire-v042`"
change: None kept; the bot is v042's. The candidates were the evaluation's 17 weights fitted to the teacher, by value (screened, lost) and by ranking (not screened). Tools kept: the plan bot's analysis mode `teacher` (`bots/plan/src/analysis/teacher.rs`: labels, candidate rows, `--weights`), the study `teacher` of `scripts/study.sh`, and the fit and gate scripts in `research/codingame/2026-12-14-teacher-fit/`.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "the teacher is +84.1 [+68.0, +100.6] over v042 (800 pairs); the weights fitted to its values lose in screening (w25 −11.9, w50 −11.9, w100 −23.9, control +2.2; 1,600 pairs each); the ranking fit agrees a little more with the teacher's choice (CodinGame top-1 32.2% to 36.2%, held-out +0.4 point), but the offline gate missed the value fit's screening losses; the ranking fit was not screened"
decision: dropped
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

## Step 5: the ranking target

The owner's next step: fit the weights to the teacher's order of its own
candidate plans rather than to its value of the position, and first check
offline whether the fitted weights agree more often with the teacher's
choice; screen only if they do.

**Labels.** The teacher mode writes one row per candidate of the deep step
(`--rows candidates`): its final score today, its deep score, and the terms
of its worst leaf. Study run
[49272006400](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49272006400)
(branch `claude/study/49272006400`): opponents v041 to v038, 100 pairs and
1,000 positions a shard, seed 255, 20 of 20 shards whole, 160,083 rows
(about 20,000 positions, 8 candidates each). The 1,000 CodinGame positions of
step 3 were labelled the same way locally.

**Fit** ([`rank_fit.py`](../research/codingame/2026-12-14-teacher-fit/rank_fit.py),
[report](../research/codingame/2026-12-14-teacher-fit/rank-report.md)).
A candidate's score under new weights is its score today plus what its
worst leaf's evaluation moves. This is an approximation: the worst leaf and
the plans found are those of v042's search. Every pair of candidates whose
deep scores differ by 20 points or more is a pair to rank (logistic loss,
k = 0.02), each position weighing the same, with a pull towards v042's
weights. Held-out games, 20%. Candidates often tie (plans that differ by a
move that changes nothing), so "top-1" counts a choice with the teacher's
deep score as agreeing:

| Weights | Held-out pairs | Held-out top-1 | CodinGame pairs | CodinGame top-1 |
|---|---|---|---|---|
| v042's | 60.3% | 34.1% | 61.5% | 32.2% |
| Ranking fit (pull 0.0001) | 61.9% | 34.5% | 64.2% | 36.2% |

On held-out games, agreement on the first choice barely moved (+0.4 point).
On the CodinGame positions it rose by about 3 points (910 positions, about
1.6 points of standard error). The fit raises most weights by 1.3 to 2.7
times, which makes the terms count more than the part no weight touches
(E145's credit among others). It lowers `towers` to a quarter.

**Gate** ([`gate.py`](../research/codingame/2026-12-14-teacher-fit/gate.py),
[report](../research/codingame/2026-12-14-teacher-fit/gate-report.md)). A first
version compared each variant's choice with the teacher's candidates. That
favours v042 by construction: the candidates come from v042's search, and
33% of w25's choices and 51% of w100's were none of them. The teacher mode's
`--weights` replaced it. Today's search runs with the variant's weights and
the deep step's leaf searches keep v042's, so the teacher values the
variant's own choice. On the 1,000 CodinGame positions, the change in the
win chance of that value (sigmoid(0.02 × value)) against v042's choice,
paired by position:

| Weights | Win chance vs v042's choice [95%] | Higher | Same | Lower | Screening (step 4) |
|---|---|---|---|---|---|
| w25 (value fit) | +0.07 pts [−0.46, +0.60] | 25.1% | 45.3% | 29.6% | −11.9 Elo |
| w100 (value fit) | +0.25 pts [−0.34, +0.85] | 34.3% | 30.3% | 35.4% | −23.9 Elo |
| r25 (ranking fit) | +0.34 pts [−0.17, +0.85] | 29.7% | 41.5% | 28.8% | not screened |
| r100 (ranking fit) | +0.50 pts [−0.10, +1.11] | 36.7% | 29.3% | 34.0% | not screened |

The leaves average 94 to 95 for every variant and for v042. The yardstick:
the teacher's own choice is +3.25 points over v042's by the same measure
(it plays +84 Elo), though that figure is inflated: the teacher picks the
best of its own noisy values.

**What this says.** The gate does not see the losses the screening
measured: w100 lost 24 Elo in games, yet the teacher values its choices as
well as v042's. Scaled by the teacher's own +3.25 points for +84 Elo, −24 Elo
would be about −0.9 point, outside w100's interval. So a teacher's value of
one turn's choice is not a reliable stand-in for games when the weights
change. These measurements do not say why. Some explanations fit them: the
weights also steer the search's model of the opponent's replies and its
leaves over several turns, which one valued choice does not show; or the
teacher, whose leaves use v042's weights, shares v042's blind spots. Neither
was tested. The ranking fit's small gains in agreement therefore do not
predict a gain in games either way.

## Decision

Dropped by the owner (2026-12-14), with no screening of the ranking fit:
the value fit lost in games, the ranking fit barely raised agreement with
the teacher on held-out games, and the offline gate that was to decide
whether to screen it did not see the value fit's losses, so it could not
vouch for the ranking fit either. The bot stays v042. The teacher's labels,
the candidate rows and the gate remain usable for other questions; what
this experiment showed is that the teacher's value of one turn's choice is
not, as measured here, a stand-in for games when the evaluation changes.

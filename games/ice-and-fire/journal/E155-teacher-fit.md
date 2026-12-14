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

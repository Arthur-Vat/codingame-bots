---
id: E154
date: 2026-12-14
pull_request: "#497"
parent: ice-and-fire-v042
hypothesis: Near ties ranked by a soft worst case of their replies, the worst counting most and milder replies less, the more so later in the game, pick better plans than v042's plain mean, because the soft worst case predicts the damage of real replies better than both the worst case and the mean.
short: "Near ties ranked by a soft worst case of their replies pick better plans than v042's plain mean, because it predicts the damage of real replies better"
change: Two switches beside E152's (`bots/plan/src/search.rs`): `NEAR_SOFT` ranks near ties by the mean of their replies each weighing `exp(-(value - worst) / tau)`, `tau` by game turn; `NEAR_CLIMB` by a mean in which the opponent's climb found for the plan itself weighs more. Both off is v042.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "soft +3.2, climb +0.4, soft100 −6.7, control −3.2 in screening, 2,400 pairs each"
decision: dropped
cg_rank: none
---

## Why

E153 showed that the ranking among near ties carries much information (a random pick
lost 72 Elo), and that the second-worst reply and a mean counting each reply once did not
beat v042's mean of all replies. The owner then chose (2026-12-14) to weight the replies
by how likely they are.

An offline study measured how well each rule predicts the damage of the opponent's real
reply. It covered 32,753 of our moves at game turns 8 to 30 of v041's CodinGame games,
without HQ-threat plies, judged by v042's search at 3,000 tries. Rules were fitted on half
the games and judged on the other half
([the note](../research/codingame/2026-12-14-veto-and-reply-weights.md)):

| Game turns | Moves (test) | Worst case | Mean (v042) | Soft worst case | Weights by kind |
| --- | ---: | ---: | ---: | ---: | ---: |
| 8–12 | 6,144 | 25.4 | 29.4 | **20.7** (τ 30) | 21.9 |
| 13–16 | 4,532 | 53.0 | 47.0 | **40.0** (τ 100) | 43.7 |
| 17–20 | 3,016 | 76.9 | 50.7 | **48.9** (τ 300) | 49.7 |
| 21–30 | 2,575 | 89.8 | 54.9 | 53.9 (τ 300) | **53.3** |

(Mean absolute error of the damage, actual − pass, in the evaluation's units.)

These errors compare positions, not the plans of one position, which is what a tie-break
ranks: the mean has the lowest correlation here yet won E152. The study says the soft worst
case is worth a screening, not that it will win.

## The change

- `NEAR_SOFT: Option<[i64; 3]>`: a near tie's value is the mean of its replies (the
  memory's and its own, as in E152), each weighing `exp(-(value - worst) / tau)`, with
  `tau` the first number up to game turn 12, the second up to 16 and the third after: the
  worst case when `tau` is small, the plain mean when it is large.
- `NEAR_CLIMB: Option<i64>`: the plain mean, but the opponent's climb found for the plan
  itself (not from the memory) weighs this many times each other reply: the kind the
  study's weights favoured most at game turns 8 to 16, at about 8 times the others.
- A reply now records whether it is the opponent's climb (`Reply::climb`).

Only the ranking of near ties changes; the worst-case score, the margin (15 points) and
every other part of the search are v042's.

## Variants and decision rules

Set before the screening, against `ice-and-fire-v042`, 2,400 pairs each over 4 shards:

| Variant | Switches |
| --- | --- |
| `control` | both off (v042) |
| `soft` | `NEAR_SOFT = Some([30, 100, 300])`, as fitted |
| `soft100` | `NEAR_SOFT = Some([100, 100, 100])` |
| `climb` | `NEAR_CLIMB = Some(8)` |

- Worth pursuing: a variant at least 8 Elo above the control, its interval above 0. Then
  an SPRT or a confirmation on a fresh seed.
- Inconclusive: above the control but not clearly. One confirmation, 3,200 pairs on a
  fresh seed.
- Dropped: all variants at or below the control.
- More timeouts than the control count against a variant.

## Results

[Run 49240013737](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49240013737), against `ice-and-fire-v042`, 2,400 pairs each over 4 shards, at CodinGame's speed and real limit:

| Variant | Elo over ice-and-fire-v042 [95%] | Timeouts (variant / v042) |
| --- | ---: | ---: |
| `control` | −3.2 [−9.4, +3.0] | 0 / 0 |
| `soft` | +3.2 [−5.0, +11.4] | 3 / 0 |
| `soft100` | −6.7 [−14.3, +1.0] | 1 / 3 |
| `climb` | +0.4 [−7.6, +8.5] | 0 / 0 |

Commits: `control` `4525292`, `soft` `96a9cd7`, `soft100` `ece7f4c`, `climb` `14f042d`.

- `soft` is about 6 above the control, below the 8 the rules ask, its interval across 0: inconclusive by the rules set before. Its 3 timeouts against none for the control count against it, though 3 in 4,800 games are within noise.
- `soft100` lost to the control by about 3 and to `soft` by about 10: if the soft worst case helps, it is with a small `tau` early in the game, as the study fitted.
- `climb` is level.

## Decision

The owner chose (2026-12-14) not to confirm `soft` and to drop E154: even if real, its gain
would likely be below +15 and wait for another (ADR 0062). The next step is a bigger bet on
the search or the evaluation. The code stays reachable on the branch
`claude/ice-and-fire-e154-soft-worst` (commits above).

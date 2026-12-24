---
id: E153
date: 2026-12-14
pull_request: "#497"
parent: ice-and-fire-v042
hypothesis: E152's gain comes from the information in the mean of a near tie's replies, not only from leaving the worst-case pick, so a near tie picked at random does worse than v042, and a better second criterion (the second-worst reply, or the mean with each reply counted once) does better.
short: "E152's gain comes from the information in the mean of a near tie's replies, so a near tie picked at random does worse than v042, and a better second criterion does better"
change: Three switches beside E152's (`bots/plan/src/search.rs`): `NEAR_RANDOM` picks a near tie at random, seeded by the best plan's commands and score; `NEAR_KTH` ranks near ties by the reply that many places above the worst; `NEAR_DEDUP` counts once an own reply that is also in the memory. All off is v042.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "rnd −72.4, w2 −9.4, dedup −3.2, control +6.2 in screening, 2,400 pairs each"
decision: dropped
cg_rank: none
---

## Why

E152 (`ice-and-fire-v042`, +19.6 [+6.1, +33.1]) keeps the worst-case score, but among
the plans within 15 points of the best it plays the one with the best mean over all its
modeled replies. Two explanations fit that result, and they point to different next
steps (the owner chose, 2026-12-14, to tell them apart with a screening, alongside an
offline study of a deep-cut veto):

- the mean carries information the worst case lacks, and a better second criterion
  would gain more (refining it, then weighting replies by how likely they are);
- or the worst-case pick among near ties was itself a bias, and any other pick among
  them would gain about as much, so the mean adds little.

A near tie picked at random separates the two. Picking at random cannot gain against
an opponent that does not adapt to us within a game, except where our ranking of the
near ties is no better than chance: it is a diagnostic, not a candidate.

## The change

- `NEAR_RANDOM: bool`: the best plan and its near ties (within `NEAR_TIE`'s margin,
  their own replies searched), one of them at random, seeded by the best plan's
  commands and its score, so that a position always gives the same answer.
- `NEAR_KTH: Option<usize>`: a near tie ranked by its reply that many places above the
  worst (0 is the worst; the last one when a plan has fewer replies), rather than by the
  mean.
- `NEAR_DEDUP: bool`: an own reply that is also in the memory counted once among a near
  tie's replies; E152 counts it twice (noted by its review).

As in E152, the rule applies in every search of ours, the leaves of E120's deep step
included.

## Variants and decision rules

Set before the screening, against `ice-and-fire-v042`, 2,400 pairs each over 4 shards
(about ±8 Elo):

| Variant | Switches |
| --- | --- |
| `control` | all off (v042) |
| `rnd` | `NEAR_RANDOM` |
| `w2` | `NEAR_KTH = Some(1)`: the second-worst reply |
| `dedup` | `NEAR_DEDUP` |

- `rnd` clearly below the control (by about 10 Elo or more): the mean carries
  information; refine the second criterion (`w2`, `dedup`, then likelihood weights).
- `rnd` level with the control: the mean adds little over leaving the worst-case pick;
  better criteria have little to give, and the next steps lie elsewhere (the veto
  study, the replies' likelihoods). A gap under about 10 Elo stays unresolved at this
  size.
- `w2` or `dedup` at least 8 Elo above the control, interval above 0: worth an SPRT or
  a confirmation on a fresh seed.
- More timeouts than the control count against a variant.

## Results

[Run 49235307431](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49235307431), against `ice-and-fire-v042`, 2,400 pairs each over 4 shards, at CodinGame's speed and real limit:

| Variant | Elo over ice-and-fire-v042 [95%] | Timeouts (variant / v042) |
| --- | ---: | ---: |
| `control` | +6.2 [+0.1, +12.3] | 1 / 2 |
| `rnd` | −72.4 [−81.7, −63.2] | 0 / 1 |
| `w2` | −9.4 [−17.9, −1.0] | 0 / 0 |
| `dedup` | −3.2 [−10.3, +3.9] | 0 / 1 |

Commits: `control` `5caa568`, `rnd` `3b6954e`, `w2` `b640b1f`, `dedup` `c51474a`.

- The control plays as v042 does, so its +6.2 is noise. Its interval only just excludes 0, a reminder that a screening's single estimate can be off by about 6.
- `rnd` lost by far the most. Near ties are common: in the CodinGame positions of game turns 10 to 20, 86% have another plan within 15 points of the best, about 4.6 plans with the best (at most 6 counted). A random pick therefore changes most moves, where the mean changes about 10%. The ranking among near ties carries much information, and v042's gain is not only from leaving the worst-case pick.
- Neither refinement beat the mean of all replies: the second-worst reply lost (`w2`, about 16 below the control), and counting own replies once was level with v042 and below the control (`dedup`).

## Decision

No variant beat the control, and the diagnostic says the mean among near ties carries
information. The owner chose (2026-12-14) to weight the replies by how likely they are next:
[E154](E154-soft-worst.md), which also carries this entry. The code stays reachable on the
branch `claude/ice-and-fire-e153-tie-source` (commits above).

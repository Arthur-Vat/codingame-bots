---
id: E153
date: 2026-12-14
pull_request: "#NN"
parent: ice-and-fire-v042
hypothesis: E152's gain comes from the information in the mean of a near tie's replies, not only from leaving the worst-case pick, so a near tie picked at random does worse than v042, and a better second criterion (the second-worst reply, or the mean with each reply counted once) does better.
change: Three switches beside E152's (`bots/plan/src/search.rs`): `NEAR_RANDOM` picks a near tie at random, seeded by the best plan's commands and score; `NEAR_KTH` ranks near ties by the reply that many places above the worst; `NEAR_DEDUP` counts once an own reply that is also in the memory. All off is v042.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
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

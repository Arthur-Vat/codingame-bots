---
id: E152
date: 2026-12-13
pull_request: "#NN"
parent: ice-and-fire-v041
hypothesis: When today's best plans are near ties on their worst reply, choosing among them by the mean of their worst replies picks the plan that does better in play, keeps the worst-case score's safety elsewhere, and beats `ice-and-fire-v041`.
change: A switch `NEAR_TIE` (`bots/plan/src/search.rs`, `near_choice`): after today's choice and its check, a plan scored within a margin of the best, its own replies searched, is played instead when the mean of its worst replies (as many as the switch says, among the memory's and its own) is higher; on a tie the best stays. `None` is v041.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

After E150 and E151, the owner asked (2026-12-13) for other ways to score plans, and chose
an offline study of deeper cuts and reply likelihoods, with a screening of near-tie
tie-breaks meanwhile.

- A plan scores its worst modeled reply. E063 blended that with the opponent passing and
  lost steeply (−5, −42 and −134 Elo as the blend grew): the worst case keeps plans safe.
- Today's two best plans are usually near ties on that score, a median of about 1 to 3
  points apart, yet differ in playouts (the study
  [2026-12-13-dynamic-depth.md](../research/codingame/2026-12-13-dynamic-depth.md),
  sections 12 and 14). The worst case cannot tell them apart; a second criterion can,
  without changing the score where the plans differ.

## The change

`NEAR_TIE: Option<(i64, usize)>`: the margin in points, and how many of a plan's worst
replies are averaged (99: all of them). Only plans whose own replies were searched
(E027) can be chosen; the deep step (E120) then starts from the plan chosen.

A local check before the screening (the tests' positions at game turns 8 to 30, 723 turns,
at CodinGame's speed): the mean of all replies changed the move in about 10% of the turns
with a margin of 15 or 30 points, half of them exact ties; the mean of the 2 worst changed
it in about 2%.

## Variants and decision rules

Set before the screening, against `ice-and-fire-v041`, 1,600 pairs each over 4 shards:

| Variant | `NEAR_TIE` |
| --- | --- |
| `control` | `None` (v041) |
| `a3` | `Some((3, 99))`: within 3 points, the mean of all replies |
| `a15` | `Some((15, 99))` |
| `m15` | `Some((15, 2))`: within 15 points, the mean of the 2 worst |

- Worth pursuing: a variant at least 8 Elo above the control, its interval above 0. Then
  a confirmation on a fresh seed, or an SPRT.
- Inconclusive: above the control but not clearly. One confirmation, 3,200 pairs on a
  fresh seed.
- Dropped: all variants at or below the control.
- More timeouts than the control count against a variant.

## Results

Pending.

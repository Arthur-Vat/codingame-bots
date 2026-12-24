---
id: E152
date: 2026-12-13
pull_request: "#484"
parent: ice-and-fire-v041
hypothesis: When today's best plans are near ties on their worst reply, choosing among them by the mean of their worst replies (all of them for `a15`) picks the plan that does better in play, keeps the worst-case score's safety elsewhere, and beats `ice-and-fire-v041`.
short: "When today's best plans are near ties on their worst reply, choosing among them by the mean of their worst replies picks the plan that does better in play and beats `ice-and-fire-v041`"
change: A switch `NEAR_TIE` (`bots/plan/src/search.rs`, `near_choice`): after today's choice and its check, a plan scored within a margin of the best, its own replies searched, is played instead when the mean of its worst replies (as many as the switch says, among the memory's and its own) is higher; on a tie the best stays. It applies in every search of ours, so also in the leaves of E120's deep step, whose values can then be up to the margin below their best plan's. `None` is v041.
release: ice-and-fire-v042
sprt: accepted
elo: +19.6 [+6.1, +33.1]
pairs: 960
full_time: +19.6 [+6.1, +33.1]
screening: "a15, all replies' mean within 15 points; screening: a15 +10.2 and +10.9, a3 +6.5, m15 +6.7, a30 +3.9, a50 −17.0, the controls −2.2 and −0.4, 1,600 pairs each"
decision: promoted
cg_rank: Legend, 2nd of 102 (2nd of 951 overall), score 32.39 (zasmu 38.14), ranking ended 2026-12-14: submitted through the API on the owner's approval (submission 41989431); 3 of its 160 ranking games lost to a timeout of ours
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

The rule sits in `think_in`, so it applies in every search of ours, including the
searches of our next turn at the leaves of E120's deep step: a leaf's value is then the
score of the plan the rule chose there, up to the margin below the best plan's. A plan's
own replies that are also in the memory count twice in its mean. The screenings and the
SPRT measure the bot with both.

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
| `a30` | `Some((30, 99))`, second screening |
| `a50` | `Some((50, 99))`, second screening |

- Worth pursuing: a variant at least 8 Elo above the control, its interval above 0. Then
  a confirmation on a fresh seed, or an SPRT.
- Inconclusive: above the control but not clearly. One confirmation, 3,200 pairs on a
  fresh seed.
- Dropped: all variants at or below the control.
- More timeouts than the control count against a variant.

## Results

Two screenings on GitHub, 1,600 pairs each against `ice-and-fire-v041`, each run on its
own maps, 4 shards, at CodinGame's speed and real limit. The commits are `62d26cb32`
(control), `fc68fdd68` (`a3`), `1142086c6` (`a15`), `147674c5b` (`m15`), `adef08d52`
(`a30`) and `59abcadf9` (`a50`), on the branch `claude/ice-and-fire-e152-near-ties`.

First screening (run 49156305167):

| Experiment | Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|---|
| E152 | control | -2.2 [-9.0, +4.6] |
| E152 | a3 | +6.5 [-3.1, +16.2] |
| E152 | a15 | +10.2 [-0.6, +21.0] |
| E152 | m15 | +6.7 [-2.8, +16.2] |

All three leaned positive, none clearly: inconclusive by the rules above. The owner chose
(2026-12-13) to screen wider margins, with `a15` again as the anchor.

Second screening (run 49157440307):

| Experiment | Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|---|
| E152 | control | -0.4 [-7.9, +7.0] |
| E152 | a15 | +10.9 [+0.1, +21.6] |
| E152 | a30 | +3.9 [-6.6, +14.4] |
| E152 | a50 | -17.0 [-28.1, -5.8] |

At most one timeout a variant in each run, against up to three of v041 in the same games;
no crash or invalid move.

- `a15` came out about 11 Elo above its control in both runs, on different maps; in the
  second its interval is above 0, which meets the rule for an SPRT.
- The margin has a best point among those tried: about +9 over the control at 3 points,
  +11 at 15, +4 at 30 and −17 at 50. A wide margin trades the safest plan for one
  clearly worse in its worst case, as E063's blend did.
- The owner chose (2026-12-13) to run the SPRT of `a15`, frozen as `ice-and-fire-v042`.

## SPRT

On #484 at head `602c573`, at CodinGame's speed and real limit, in blocks of 10 pairs over 8 runners, on the candidate's own seed 850669845047250401 (ADR 0066) ([run 49158662966](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49158662966)): the smoke test against `random` won its 100 pairs; against `ice-and-fire-v041`, after 960 pairs (1,920 games), +19.6 [+6.1, +33.1], LLR 3.08 (bounds ±2.94): accepted. Faults: 8 timeouts of v042 and 4 of v041 in 1,920 games, no crash or invalid answer. The later commits change only documentation and the studio's end-to-end tests, so the result was kept.

The estimate is above +15, so v042 ships on its own (ADR 0062). Its interval is wide: the gain is likely positive, its size less sure (the screenings gave about +11).

## Note (2026-12-24)

From the game's README, whose paragraph on CodinGame gave way to the table of releases (ADR 0072): `ice-and-fire-v042` was submitted after three test games against the default bot.

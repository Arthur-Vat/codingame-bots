---
id: E145
date: 2026-12-05
pull_request: "#467"
parent: ice-and-fire-v040
hypothesis: At game turns 7 to 12 against zasmu, a cut of the opponent's units is there in about three plies of four for both sides, but v039 takes one in 23% of its chances and zasmu in 38%; v039's search rates the cuts it misses, completed, a median 55 below the plan it chose, mostly before any reply (the level-3 cuts 115 of 121 points), through the upkeep, gold and pressure terms. Crediting a plan at the root with a share of the training cost of the opponent's units it removes makes the search take more of these cuts and beats ice-and-fire-v040.
short: "Crediting a plan of our searches with a share of the training cost of the opponent's units it removes makes the search take more of the cuts it misses and beats `ice-and-fire-v040`"
change: "`search::rate`: in our own searches (the turn's, and the whole turn searches at the leaves of E120's lean step, each from its own position; not in the opponent's model), a plan's score, after the worst modeled reply, gains `PREY_SHARE`% of the training cost (10 a level) of the opponent's units at the search's start that the plan removed: their cell is ours or no longer active for the opponent. Screened at 25, 50 and 100%, with a control at 0."
release: ice-and-fire-v041
sprt: accepted
elo: +16.6 [+5.1, +28.1]
pairs: 1280
full_time: +16.6 [+5.1, +28.1]
screening: "p25, 25% of the removed units' cost; screening: p25 +10.4 and +8.3, p15 +1.3, p35 +4.3, p50 +3.0, p100 −14.3, the controls −2.0 and −3.9, 1,600 pairs each"
decision: promoted
cg_rank: Legend, 2nd of 96 (2nd of 948 overall), score 31.99 (zasmu 38.00), ranking ended 2026-12-05: submitted through the API on the owner's approval (submission 41922169); none of its 160 ranking games lost to a timeout of ours
---

## Why

Asked by the owner on 2026-12-05 ("E145: credit at the root"), after the
study of our cuts of zasmu's units in v039's 368 CodinGame games against
him (`research/codingame/2026-12-05-our-cuts.md`). Its findings, all
observations of these games:

- At game turns 7 to 12 a cut of at least one of the other's units is there
  for us in 72% of our plies and for zasmu in 74%, of about the same size
  (17.5 and 18.1 in training cost). zasmu takes a unit in 38% of his, we in
  23% of ours; in game turns 13 to 20 both take about as often (46% and
  43%).
- At the plies where we took none, v039's search (2,000 tries) lists a plan
  that takes a unit among its 8 best in 19%. The finder's cut played first
  and the turn completed by the search scores a median 55 below the plan
  chosen, and the cuts that need a level-3 unit 121 on average, of which 115
  even if zasmu does nothing.
- By the evaluation's terms, with zasmu doing nothing, the level-3 cuts lose
  most through income (+90 for the chosen plan, the unit's upkeep), pressure
  (+44, the gold kept for a strike), the threatened cells (+31) and gold
  (+30), against what they gain in units (−45) and the strong units' term
  (−46, which gives back part of a level-3 unit's upkeep).

E144 charged a plan at the root for our units the enemy could cut off and
did not gain (−6.1 at best). This is the other side: a credit for the
enemy's units we remove.

## The change

`bots/plan/src/search.rs`: `PREY_SHARE`, the share; `prey`, the opponent's
units at the start of a search by cell and cost, kept only when the share
is above 0; `removed_cost`, the cost of those no longer standing at the end
of a plan; `Search::credit` adds the share of it in `rate`, after the worst
reply (the bound of the replies' loop lowered by it). Every search of ours
started by `think_in` keeps prey: the turn's search, and also the whole
turn searches at the leaves of E120's lean step (`Leaf::Think`), which
plan our next turn after the opponent's reply and credit what that turn
removes from its own position. The opponent's model and the climbs of
`Leaf::Climb` and `Leaf::Fit` keep none, so they rate as before. The
review of the pull request found this (the first version of this entry
said the lean step kept no prey); the screenings measured this code. A
test checks the prey's costs and a removal.

## Screening

Variants on `ice-and-fire-v040`, against it, 1,600 pairs, 2 shards
(`screen.yml`).
Run [47523882773](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47523882773):

| Variant | Elo over ice-and-fire-v040 [95%] |
| --- | --- |
| control (share 0) | −2.0 [−9.8, +5.9] |
| p25 (25% of the removed units' cost) | +10.4 [+1.2, +19.7] |
| p50 | +3.0 [−6.8, +12.9] |
| p100 | −14.3 [−24.3, −4.4] |

Three timeouts in p50's 3,200 games, none in the others' (v040 one in the
control's run). The smallest credit gains, and a larger one loses: a whole
credit of the cost (p100) is well below v040. p25 is 12 above the control,
within the noise of one screening.

Second round, on fresh maps, asked by the owner ("Confirm p25, try 15 and
35"): the same four commits again with the shares 0, 15, 25 and 35, 1,600
pairs, 2 shards.
Run [47525111022](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47525111022):

| Variant | Elo over ice-and-fire-v040 [95%] |
| --- | --- |
| control (share 0) | −3.9 [−11.7, +3.9] |
| p15 | +1.3 [−7.9, +10.5] |
| p25 | +8.3 [−1.2, +17.7] |
| p35 | +4.3 [−5.0, +13.7] |

One timeout in p25's games, two of v040's against p15 and one against p35.
p25 again leads, 12 above the control as in the first round: over both
rounds, +9.4 in 3,200 pairs against −3.0 for the control. The shares on
either side of it gain less, so the gain, if real, is small and narrow.

## Candidate

The owner chose an SPRT of p25 ("SPRT p25"): `PREY_SHARE` 25, frozen as
`ice-and-fire-v041` and tested against `ice-and-fire-v040`.

## SPRT

On #467 at head `a4019ea`, at CodinGame's speed and real limit, in blocks of 10 pairs over 8 runners, on the candidate's own seed 737564103538684103 (ADR 0066) ([run 47530480732](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47530480732)): the smoke test against `random` won its 100 pairs; against `ice-and-fire-v040`, after 1,280 pairs (2,560 games), +16.6 [+5.1, +28.1], LLR 3.38 (bounds ±2.94): accepted. Faults: 5 timeouts of v041 and 13 of v040 in 2,560 games, no crash or invalid answer. The SPRT first started on `d3b752c` and restarted on each later commit (documentation, a test and the studio's end-to-end tests; the bot is the same).

The estimate is above +15, so v041 ships on its own (ADR 0062).

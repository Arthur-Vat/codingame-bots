---
id: E140
date: 2026-12-03
pull_request: "none yet"
parent: ice-and-fire-v038
hypothesis: On a lost trade against zasmu, v038's search had foreseen the damage and left more of the modeled threat standing after its move, often after zasmu kept its gold; charging a plan a share of the damage its worst modeled reply does, when the opponent holds 30 gold or more, leaves less of the threat standing and wins more against zasmu, without losing to ice-and-fire-v038.
change: "`search::exposed`: in `rate`, when `EXPOSURE_PCT` is above 0 and the opponent holds `EXPOSURE_GOLD` or more at the end of the plan, a plan's score (the worst over the modeled replies) loses `EXPOSURE_PCT`% of the damage of that worst reply (the plan's evaluation less the worst). On a branch of main (v038)."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---

## Why

After the [study of the signs before lost trades](../research/codingame/2026-12-03-trade-signs.md),
the owner chose (2026-12-03) "Write up, then a test-day candidate": a
candidate for the first test day against zasmu ([ADR 0067](../../../docs/adr/0067-zasmu-test-days.md)),
screened against v038 first.

The study found, from observations of v038's 177 test games against zasmu:
- a lost trade (our unit exchange falls by 20 or more in a turn) follows
  21% of our contact turns after zasmu kept 90% or more of its gold, against
  12% after it spent more than half;
- v038's own search foresaw 77% of the lost trades: the worst reply it
  modeled was about as costly as zasmu's real one;
- on a lost trade, the threat the search modeled after our move was larger
  than on other contact turns (−97 against −78 in evaluation units), and
  zasmu's reply did more damage (−73 against −42).

The search already scores a plan by the worst reply it models, so it
cannot be made more pessimistic about that reply. E140 instead charges the
damage itself: of two plans with the same worst case, the one that stands
to lose less from it scores higher. The charge applies only when the
opponent holds gold, as zasmu does when it has kept it.

## The variants

| Variant | Change |
| --- | --- |
| control | none: the code, switched off (`EXPOSURE_PCT = 0`) |
| k50 | half the worst reply's damage, when the opponent holds 30 gold or more |
| k100 | the whole worst reply's damage, when the opponent holds 30 gold or more |
| k50all | half the worst reply's damage, at any gold |

k50all tells whether the gold condition matters.

v038 keeps less of its gold unspent than zasmu, so a screening against it
mostly says whether a variant loses strength. Whether it helps against
zasmu is for a test day.

## Screening

800 pairs a variant against `ice-and-fire-v038` on each run's own maps,
4 shards, at CodinGame's speed. No timeout, crash or invalid answer in any
variant's games.

E140, run [47200552031](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47200552031):

| Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- |
| control | −7.4 [−17.8, +3.0] |
| k50 | −26.1 [−38.9, −13.4] |
| k100 | −40.1 [−53.6, −26.8] |
| k50all | −70.9 [−87.0, −55.0] |

The more of the damage charged, the more the variant lost, and charging it
at any gold lost far more than charging it only when the opponent holds 30
gold. None of these can pass an SPRT against v038. The owner chose
(2026-12-03) "Screen milder variants": k10 and k20 when the opponent holds
30 gold or more, and k20 when it holds 60 or more.

E140b, run [47201711794](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47201711794):

| Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- |
| control | −9.1 [−19.4, +1.2] |
| k10 (a tenth, opponent at 30 gold or more) | −10.9 [−23.0, +1.2] |
| k20 (a fifth, opponent at 30 gold or more) | −18.7 [−31.3, −6.1] |
| k20g60 (a fifth, opponent at 60 gold or more) | −10.9 [−22.0, +0.2] |

One timeout each in k20's and the control's 1,600 games, none elsewhere.
k10 and k20g60 are level with the control. The owner chose (2026-12-03) a
test day against zasmu ([ADR 0067](../../../docs/adr/0067-zasmu-test-days.md))
for k20g60 once the test-day tool is merged: its charge applies only when
the opponent has saved much (zasmu holds about 90 gold at our turn after
keeping 90% or more of its gold).

## Test day

Pending.

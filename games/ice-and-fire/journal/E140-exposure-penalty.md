---
id: E140
date: 2026-12-03
pull_request: "#466"
parent: ice-and-fire-v038
hypothesis: On a lost trade against zasmu, v038's search had foreseen the damage and left more of the modeled threat standing after its move, often after zasmu kept its gold; charging a plan a share of the damage its worst modeled reply does, when the opponent holds 30 gold or more, leaves less of the threat standing and wins more against zasmu, without losing to ice-and-fire-v038.
short: "Charging a plan a share of its worst modeled reply's damage when the opponent holds 30 gold or more leaves less of the threat standing and wins more against zasmu, without losing to `ice-and-fire-v038`"
change: "`search::exposed`: in `rate`, when `EXPOSURE_PCT` is above 0 and the opponent holds `EXPOSURE_GOLD` or more at the end of the plan, a plan's score (the worst over the modeled replies) loses `EXPOSURE_PCT`% of the damage of that worst reply (the plan's evaluation less the worst). On a branch of main (v038)."
release: none
sprt: "not run: below v038 and v040 in screening, and a partial test day against zasmu inside its noise"
elo: none
pairs: none
full_time: none
screening: "level or below in screening (k50 −26.1, k100 −40.1, k50all −70.9, k10 −10.9, k20 −18.7, k20g60 −10.9 against v038, 800 pairs; k20g60 −10.4 against v040, 1,600 pairs; controls −9.1 to −4.3); a partial test day (141 of 500 games) inside its noise"
decision: dropped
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

The batch `2026-12-05-ice-and-fire-v039-E140-k20g60-zasmu` on the data
branch `claude/codingame-games` (at 6611a56d5): k20g60 and
`ice-and-fire-v039`, each against zasmu on the same maps
([ADR 0067](../../../docs/adr/0067-zasmu-test-days.md)). It stopped at
141 of its 500 games: the 00:04 run played none (CodinGame's 600 test games
a day were spent, less the 100 kept for the owner), and the 07:52 run
stopped when `ice-and-fire-v040` reached `main`, which the batch was not
built on. `ice-and-fire-review codingame-test-day` on what was played:

| bot | games | wins | losses | win rate | 95% interval | land at game turn 14, mean | SD |
|---|---|---|---|---|---|---|---|
| v039 | 71 | 10 | 61 | 0.141 | 0.078 to 0.240 | −9.76 | 11.11 |
| k20g60 | 70 | 16 | 54 | 0.229 | 0.146 to 0.340 | −8.64 | 15.06 |

On the 70 maps both played, k20g60 less v039 (95% percentile interval from
10,000 resamples of the maps): win rate +0.086 [−0.029, +0.200], land at
game turn 14 +1.37 [−1.29, +3.93]. A lean in k20g60's favor, short of the
day's size and inside its noise. The owner chose (2026-12-05) "Record,
rebase, screen": k20g60 rebuilt on v040 and screened against it before an
SPRT or a new test day.

## On v040

The branch merges `main` at `ice-and-fire-v040` (af7dc2c6e, k20g60's
settings), and 496098770 switches the charge off for a control.

Screened against `ice-and-fire-v040`, 1,600 pairs, 2 shards, run
[47523609493](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47523609493):

| Variant | Elo over ice-and-fire-v040 [95%] |
| --- | --- |
| control (the charge off, on v040) | −4.3 [−11.5, +2.8] |
| k20g60 (on v040) | −10.4 [−19.3, −1.6] |

Two timeouts in k20g60's 3,200 games, one in the control's, one in v040's
each time. On v040, k20g60 is below v040 and 6 below its control, within
the noise of each other: no sign of the lean the partial test day showed.

## Decision

Dropped by the owner on 2026-12-05 ("Drop E140"): every charge screened at
or below its control against v038, and k20g60 on v040 at −10.4, with no
sign of the partial test day's lean. The code stays reachable on the branch
`claude/ice-and-fire-e140-exposure` (archived on `claude/archive` once this
entry is merged); `main` keeps none of it.

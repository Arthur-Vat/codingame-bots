---
id: E131
date: 2026-11-30
pull_request: "none: the dropped entry lands from a branch of main (ADR 0062)"
parent: ice-and-fire-v037
hypothesis: The opponent's level-3 cuts that our search misses are mostly found by our cut finder but dropped, or out of its reach for three precise reasons (the kept cuts ranked by gain less gold, chains that cannot pass through the attacker's own cut-off cells, chains of 6 to 8 trainings); fixing these for the opponent's replies only, on E130's symmetric opening, makes the search guard against them and beats ice-and-fire-v037.
short: "The opponent's cuts in our reply model ranked by damage rather than damage less gold, through the attacker's reconnected cells, and up to 8 trainings when it has 60 gold, make the search guard against the level-3 cuts it misses, and beat `ice-and-fire-v037`"
change: In the reply model, the opponent's cuts ranked by the damage they do rather than by damage less gold (`REPLY_RANK_BY_DAMAGE`), chains allowed through the attacker's own cells that a training reconnects (`REPLY_THROUGH_OWN`), and chains of up to 8 trainings when the opponent has 60 gold or more (`REPLY_LONG_CUTS`); our own actions and the opening keep the finder as it was.
release: none
sprt: "not run: each fix lost to the control in screening"
elo: none
pairs: none
full_time: none
screening: "each fix lost to its control (E130's symmetric opening, +16.1): ranked by damage −12.8, through reconnected cells −15.0, up to 8 trainings −14.0, the three −21.3 (3,200 pairs each)"
decision: dropped
cg_rank: none
---

## Why

The owner asked (2026-11-30): "Can you check at cuts using a level 3 units
that destroy a lot in the early / middle game, it seems we miss them".

`codingame-surprise` on v037's 168 ranking games, judged by v037's own
search (scratch work of the session, not committed; the figures of this
section are its), up to game turn 25:

| Opponent's reply | Replies | Cells removed (mean) | Unit value lost (mean) | Large (8+ cells or 40+ value) | Of them missed (50 or more worse than every modeled reply) |
| --- | ---: | ---: | ---: | ---: | ---: |
| trains a level-3 unit | 197 | 6.5 | 34.3 | 86 | 20 (23%) |
| trains none | 1,744 | 1.2 | 6.1 | 103 | 13 (13%) |

The level-3 misses are most frequent early (4 of 11 large replies in game
turns 7 to 12, 13 of 54 in turns 13 to 18), and 13 of the 20 came in games
we lost. Most remove their damage with trainings alone: a level-3 training
that breaks a tower or a unit, then level-1 trainings behind it. Replayed
with the finder at its settings in the search (chains of 5, the 3 best)
and then wider, the 20 split:

| Why the reply model missed it | Misses |
| --- | ---: |
| The finder finds it, at length 5, but ranks it out of the 3 kept (score less gold) | 3 |
| It needs 6 to 8 trainings | 6 |
| The finder finds the trainings' damage, the reply's moves did the rest | 7 |
| Neither: the chain branches or passes through the attacker's own cut-off cells | 4 |

9 of the 20 replies train next to the attacker's own cut-off cells, which
a training reconnects: the finder grows a chain only from the cell trained
last, so it cannot go on from them (game 931198087, game turn 12: red
trains (7, 4), which reconnects its cut-off (7, 5), then a level 3 on our
tower at (7, 6), and cuts our side off).

E064 (longer and moved cuts for every reply) and E125 (walls) found that
modeling more threats costs about what it saves. These fixes add few
replies: the ranking changes which 3 are kept, the path finds chains the
finder already looks for, and the length applies only when the opponent can
pay for a level-3 cut. The owner chose (2026-11-30, "Targeted finder
fixes") to screen them on E130's branch, whose symmetric opening waits to
ship with the next gain.

## The change

On the branch `claude/ice-and-fire-e131-l3-cuts`, from E130's branch with
its symmetric opening on:

- `tactics/src/cut.rs`: `cuts_with(state, max_len, budget, limit,
  CutOptions { rank_by_damage, through_own })`; `cuts` is `cuts_with` with
  both off, unchanged. With `rank_by_damage` the kept cuts are ranked by
  3 x cells + units + 10 x buildings + 2 x income, without the cost (ties to
  the lower cost); with `through_own` a chain may go on from the attacker's
  cells that a training made active, as well as from the cell trained.
- `bots/plan/src/search.rs`: the reply model calls `cuts_with` with the
  switches `REPLY_RANK_BY_DAMAGE`, `REPLY_THROUGH_OWN` and `REPLY_LONG_CUTS`
  (the cut length when the opponent has `REPLY_LONG_GOLD`, 60, or more), all
  off by default. Our own actions (`actions.rs`) and the opening
  (`opening/src/score.rs`) keep `cuts`.

Tests in `tactics/src/cut/tests.rs`: `cuts_with` with no option equals
`cuts` on random positions; every cut found with either option plays as
reported; a hand-made position needs `through_own`; a 30-gold level-3 cut
of 10 cells is kept by damage with a limit of 1, where the score keeps a
cheap cut of 3. With all off, the answers are unchanged (`speed --expect`,
2,000 positions). On that bank, the median time of a search is 8.56 ms for
the control, 8.87 for `long` and 8.77 for all three (+2.5 to +3.6%).

The variants: `control` (`23a89509`, E130's opening, no option), `rank`
(`6f5fa243`), `path` (`81ff96ae`), `long` (8, `51b7c5b0`), `all`
(`eb083570`).

## Screening

Against `ice-and-fire-v037`, 3,200 pairs a variant, 4 shards
([run 46391356544](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46391356544)):

| Variant | Adds to E130's opening | Elo over v037 [95%] | Over the control |
| --- | --- | ---: | ---: |
| `control` | nothing | +16.1 [+7.7, +24.5] | |
| `rank` | `REPLY_RANK_BY_DAMAGE` | +3.3 [−5.1, +11.6] | −12.8 |
| `path` | `REPLY_THROUGH_OWN` | +1.1 [−7.2, +9.4] | −15.0 |
| `long` | `REPLY_LONG_CUTS` 8 | +2.1 [−6.3, +10.4] | −14.0 |
| `all` | the three | −5.2 [−13.6, +3.2] | −21.3 |

Faults: 12 timeouts of `all`, 0 to 2 of the other variants, 0 to 3 of v037,
in 6,400 games each.

Each fix loses to the control, and together they lose most, with
timeouts: like E064's wider cuts and E125's walls, more or heavier threats
in the reply model cost more than they save, even when they are the
replies the search was missing. The control, E130's symmetric opening alone,
measured +16.1 on this seed, after +3.7 and +6.6 in E130's two screenings.

## Decision

The owner chose (2026-11-30, "Drop E131, sym keeps waiting") to drop the
three fixes. E130's symmetric opening, this screening's control, keeps
waiting to ship with the next gain. The code of the fixes stays on the
branch `claude/ice-and-fire-e131-l3-cuts` (ADR 0065).

## What was learned

- Our search misses the opponent's level-3 cuts more often than its other
  large cuts (23% against 13%), for reasons in the cut finder: it ranks the
  kept cuts by damage less gold, it grows a chain only from the cell
  trained last, and it stops at 5 trainings.
- Fixing those for the replies, one at a time or together, loses 13 to 21
  Elo against the same bot without them. A reply model that holds more
  threats, or heavier ones, plays more cautiously and spends more time, and
  that costs more than the missed cuts it now sees, as E064 (wider cuts)
  and E125 (walls) found before.


---
id: E208
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: E207's second climb of the opponent's gained because the memory got replies of other kinds; other ways of widening the opponent's replies (a third climb, longer cuts in its climb, climbs that forget the gains of the first, another style of opponent) gain more on top of the candidate `ice-and-fire-v046`.
short: "Other ways of widening the opponent's replies (a third climb, longer cuts in its climb, fresh climbs, another style of opponent) gain on top of `ice-and-fire-v046`"
change: "`REPLY_CLIMBS` 3; `REPLY_MACRO_CUTS` (7, 8) or (7, 4) rather than (5, 4); `REPLY_FRESH_HINTS`; `REPLY_STYLE`, one more climb with other weights; and E204's `KILLABLE_MOVER_PCT` 50 on the new candidate. All off by default but `REPLY_MACRO_CUTS` (7, 8), on in v046 with E211."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "oc +25.7 against v045 (E209; the candidate +18.0)"
decision: promoted (#499)
cg_rank: none
---
## Why

Since v046, the leads that held came from the opponent's model: a larger
memory of its replies (E202, E205) and a second climb of its own (E207,
+19.7 then +21.3). With two climbs, the larger memory adds nothing (E207's
confirmation): both may buy the same thing, replies of other kinds. This
experiment tries other ways to get them:

- **rc3**: a third climb of 300 tries, barred from the first actions of the
  two before (E207 tried three climbs of 200 tries only).
- **oc, oc74**: the opponent's climb is offered cuts of up to 7 trainings at
  its first step, 8 or 4 of them, as our root is since E198 (zasmu makes
  cuts longer than 5 two or three times as often as we do).
- **fresh**: the second climb starts without the gains the first one found,
  so it orders its actions afresh.
- **sty**: one more climb, from any first action, whose plans are scored with
  other weights: gold at half, cells and units at 1.5 times, an opponent
  that spends to take land and units.
- **km50**: E204's half count of the threats of movers we can take first,
  which led by +5.6 alone, on the new candidate.

## Change

`search.rs`: `REPLY_MACRO_CUTS`, `REPLY_FRESH_HINTS` and `REPLY_STYLE`
(the opponent's model gets a `style`, the weights its evaluation uses when
not the evaluation's own). With every switch off, the answers on the 40
positions of the time bank are those of `ice-and-fire-v046`.

## Screening

A first screening against `ice-and-fire-v046` (run 50564111278: rc3, oc,
oc74, fresh, sty) was cancelled after the candidate with E207's second climb
was accepted against v045 at only +15.0: changes to the opponent's model,
screened against a bot that plays the very climbs the model imitates, may
not carry to other bots. rc3, oc, sty and km50 are screened against
`ice-and-fire-v045` in E209 instead.

Against `ice-and-fire-v045` (E209), the opponent's longer cuts (oc) led the
candidate by +7.7, and they go into `ice-and-fire-v046` with E211's rko2;
rc3 and sty do not.

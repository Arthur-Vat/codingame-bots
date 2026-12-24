---
id: E133
date: 2026-12-03
pull_request: "#438"
parent: ice-and-fire-v037
hypothesis: Which tie order serves blue's opening better, the raw cell index or the half-turn's, depends on the map; a cheap playout of both openings with the greedy opening rule, keeping the order with the higher Voronoi lead at the handover, picks it, and beats both v037 (raw always) and E130's symmetric ties (mirrored always).
short: "Blue's opening ties, raw or by the half-turn, picked per map by a greedy playout of both orders to the handover (the higher Voronoi lead), beat `ice-and-fire-v037` and E130's ties mirrored always"
change: On the opening's first plan, `ties::mirrored_is_better` plays both sides with `econ::turn_with` up to the handover twice, our ties raw and mirrored, the opponent's raw, and sets our side's ties to the order with the higher Voronoi lead (mirrored on a tie), for blue (`TiePick::Blue`) or for either seat (`TiePick::Both`, red's mirrored order through `Params::mirror_red`).
release: ice-and-fire-v038
sprt: accepted
elo: +12.9 [+3.3, +22.4]
pairs: 2000
full_time: +12.9 [+3.3, +22.4]
screening: "screening: the pick +18.3, both seats +18.4, mirrored always +9.1, control +1.7 (3,200 pairs each)"
decision: promoted
cg_rank: Legend, 2nd of 95 (2nd of 945 overall), score 32.05, ranking ended 2026-12-03: submitted through the API on the owner's approval (submission 41902579); 1 of its 160 ranking games lost to a timeout of ours (v037: none of 168)
---

## Why

E130's SPRT rejected the symmetric ties (blue's opening red's mirrored)
at −2.4 after 2,320 pairs, but the gap study found the verdict counted maps
where they did worse; over 8,870 maps they read +10.5 [+6.0, +15.0] over
v037 ([E130](E130-hq-spot.md), "The gap between the screenings and the
SPRT"). Their effect depends on the map: the same map's pair results
correlate 0.31 to 0.41 between runs. As red they play v037's opening, so
the whole effect is blue's: whether, on that map, breaking ties in the
mirrored order serves blue better than the raw one.

The owner asked (2026-12-02) whether we could adapt the opening to the
map, and chose to study it offline first ("Offline study first"), then,
after ADR 0066 gave each SPRT maps of its own, to test the pick as E133
("Fresh-map ADR, then E133"). The study (scratch work of the session, not
committed) used the games already played: in each pair, blue's mirrored
opening (the symmetric bot as blue) and blue's raw one (v037 as blue) met
the same red opening on the same map. Its label for a map is the first's
win less the second's, averaged over the runs that played the map (up to
5). It averages +0.029: about 2.9 points of blue's win rate.

For each map, both openings were planned again up to the handover (game
turn 7, or the middle game's start) against red's v037 opening, and
compared. The difference in Voronoi lead (cells nearer our active land
than the opponent's) told the label best (correlation +0.15; land, income
and the HQ gap less). On the half of the maps not used to choose it, the
rule "mirrored unless its Voronoi lead is lower" gained over always raw:

| Prediction of the order | Cost on CodinGame (turn 1) | Blue's gain over v037, held-out maps |
| --- | --- | ---: |
| None: always mirrored (E130) | 0 | +2.8 points |
| The bot's beam (width 32), red modeled by v037's opening | far over the turn | +4.5 |
| The same, red passing | | weaker (+4.5 against +5.7 with red modeled, on 3,000 maps) |
| The beam at width 4 | about 800 ms | +7.0 (3,000 maps; not the same maps as the other rows: see "Better predictors") |
| Both sides by the greedy opening rule (`econ::turn_with`) | about 2 ms | +5.3 [+4.2, +6.4] |

The greedy playout beat always mirrored by +2.5 points [+1.3, +3.6] on
the held-out maps and picked mirrored on 61% of them. Blue's 5 points are
roughly 2.5 points of a pair's score, around +18 Elo, against about +10 for
always mirrored; the screening judges it.

## The change

On the branch `claude/ice-and-fire-e133-tie-pick`:

- `Params::mirror_red` (opening): red's ties by the half-turn's index, as
  `symmetric` does for blue; `Params::mirrored(seat)` routes both.
- `opening/src/ties.rs`: `rollout_lead` plays both sides with the greedy
  rule up to the handover and returns our Voronoi lead;
  `mirrored_is_better` compares our raw and mirrored orders. Its test
  checks both leads on 200 of the study's maps; all match. Both playouts
  take about 0.4 ms on a machine 4.4 times faster than CodinGame.
- `Planned::with_tie_pick` (`TiePick::{Off, Blue, Both}`): on the
  opening's first plan, the sets' ties follow the pick for the rest of the
  opening. `TIE_PICK` in `bots/plan/src/main.rs`.

The variants, each one constant from `control`:

- `control` (`61c1f25`): `TIE_PICK` off, `SYMMETRIC_TIES` off: v037's
  answers. At 300 tries a turn, 40 games against v037 replayed v037 against
  itself move for move, but for one cut at turn 42 by a timeout of the busy
  machine; `speed --expect` agreed on 200 middle-game positions.
- `sym` (`7970c8c`): `SYMMETRIC_TIES` on, E130's candidate.
- `pick` (`4837fb9`): `TiePick::Blue`.
- `pickboth` (`04190f4`): `TiePick::Both`. Red's mirrored order was never
  played, so this variant tests what the study could not.

The largest bundle, `pickboth`'s, is 92,467 characters.

## Screening

Against `ice-and-fire-v037`, 3,200 pairs a variant, 4 shards, at
CodinGame's speed, on the run's own maps (seed 47069308818, ADR 0066)
([run 47069308818](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47069308818)):

| Experiment | Variant | Elo over ice-and-fire-v037 [95%] |
| --- | --- | --- |
| E133 | control | +1.7 [−3.8, +7.3] |
| E133 | sym | +9.1 [+0.8, +17.4] |
| E133 | pick | +18.3 [+11.0, +25.5] |
| E133 | pickboth | +18.4 [+10.4, +26.3] |

Faults: 4, 1, 0 and 0 timeouts of `control`, `sym`, `pick` and
`pickboth`, 0 to 2 of v037 per variant; no crash or invalid answer.

On maps no screening or SPRT had played, the symmetric ties read +9.1,
as the pooled +10.5 of E130's study, and the pick doubles it, as the
study's held-out maps foretold (about +18). Picking red's order as well
adds nothing (+18.4 against +18.3).

## The release

The owner chose (2026-12-03, "SPRT `pick` as v038") to make `pick` the
candidate: `pickboth` gained no more and changes red's opening, which the
study never measured. `ice-and-fire-v038` is `pick` (`TiePick::Blue`, the
code of `4837fb9`), made with `scripts/new-release.sh`: 92,454 characters.
Its SPRT plays against `ice-and-fire-v037` on maps of its own (ADR 0066).

## SPRT

On #438 at head `8a2098c`, at CodinGame's speed and real limit, in blocks
of 10 pairs over 8 runners, on the candidate's own seed 854398777087864477
(ADR 0066) ([run 47076586199](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47076586199)):
the smoke test against `random` won its 100 pairs; against
`ice-and-fire-v037`, after 2,000 pairs (4,000 games), +12.9 [+3.3, +22.4],
LLR 3.31 (bounds ±2.94): accepted. Faults: 10 timeouts of v038 and 6 of
v037 in 4,000 games, no crash or invalid answer.

The estimate is below +15, so by ADR 0062 the gain waited for the next
experiment's release. E134, E135 and E136 were dropped, and the owner chose
(2026-12-03, "Drop it, ship v038 alone") to release v038 on its own, as
ADR 0062 allows: #438 merges with `decision: promoted`.

Merging main into #438 for that (journal index) brought non-Markdown files,
so the SPRT ran again at head `9431943`, on the same seed and maps, with
other runners and timings
([run 47124463385](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47124463385)):
+21.7 [+7.5, +36.1] after 880 pairs, LLR 3.16: accepted. Faults: 9 timeouts
of v038 and 7 of v037 in 1,760 games. The front matter keeps the first run's
estimate, the longer of the two.

## Better predictors

The owner chose (2026-12-03, "Better per-map predictor") to look for a
better predictor offline before the next experiment. Each predictor was
scored by the same label on the same 3,000 maps (the study's `seeds3k`),
then the most promising on the 5,870 other labelled maps; the rule stays
"mirrored unless its Voronoi lead is lower". Gains are points of blue's win
rate over v037's raw order, and the difference with the greedy rule of
`pick` is paired by map (bootstrap, 95%):

| Predictor | Cost here (ms) | Gain, 3,000 maps | Less the greedy rule |
| --- | ---: | ---: | ---: |
| Always mirrored | 0 | +3.9 | −2.4 [−3.9, −1.0] |
| The greedy rule (`pick`) | 0.5 | +6.4 | 0 |
| The same, stopped at game turn 8, 9, 10 or 12 | 0.7 | +5.3 | −1.0 [−2.1, −0.1] |
| The same, crowd 0, 1, 3 or 4 | 0.5 | +5.9 to +6.4 | −0.4 to +0.1 |
| The same, horizon 12 or 15 | 0.6 | +6.9, +7.0 | +0.5, +0.6 [−0.2, +1.4] |
| A vote of four greedy settings | 2 | +6.7 | +0.4 [0.0, +0.8] |
| Mirrored when the lead falls by at most 1 or 2 | 0.5 | +6.6, +6.7 | +0.2, +0.3 |
| The bot's beam at width 4, red's beam too (the table above) | 192 | +7.1 | +0.7 [−0.6, +2.0] |
| Blue's beam at width 1 or 2, red greedy | 57, 46 | +7.8 | +1.4 [+0.3, +2.6] |
| Blue's beam at width 4, red greedy | 121 | +6.4 | +0.1 [−1.1, +1.4] |

The width-4 beam's +7.0 above was set beside the greedy rule's +5.3 on
other maps; on the same maps it is +0.7 better, within noise. Of 16
predictors, blue's beam at width 2 against a greedy red did best; on the
5,870 other maps it gains +1.0 point [+0.2, +1.9] over the greedy rule
(horizon 15: +0.3 [−0.2, +0.9]). About one point of blue's win rate is half
a point of a pair's score, around +4 Elo, for about 48 ms of one core here,
some 210 ms on CodinGame's first turn, where the solo opening already takes
about 610 ms of the 1,000. The greedy rule is close to what a playout to
the handover can tell.

## Note (2026-12-24)

From the game's README, whose paragraph on CodinGame gave way to the table of releases (ADR 0072): When v038's ranking ended, zasmu's score was 36.66.

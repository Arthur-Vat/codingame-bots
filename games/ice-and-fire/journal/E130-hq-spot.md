---
id: E130
date: 2026-11-30
pull_request: "#435"
parent: ice-and-fire-v037
hypothesis: As blue our opening leaves the mine spot next to our HQ to nobody, because its tie-breaks by cell index favour red's side of the map; tie-breaks that the half-turn keeps (blue plays red's mirror), a weight for that spot, and a charge for safe spots left without a mine make both seats own and build their HQ mine early and build sooner on held spots, and beat ice-and-fire-v037.
short: "The opening's tie-breaks kept by the half-turn, a weight for the mine spot next to the HQ, and a charge for safe spots left without a mine make both seats own and build their HQ mine early and build sooner on held spots, and beat `ice-and-fire-v037`"
change: In the opening, every tie-break by cell index uses the index as seen from the side to act (`SYMMETRIC_TIES`), and the mine spot next to the side's HQ gets an extra value (`HQ_SPOT_WEIGHT`); in the evaluation, from game turn 7, each mine spot on a side's active land with no mine that the enemy cannot take at its next turn costs that side `EMPTY_SPOT_CHARGE`. The candidate carried `SYMMETRIC_TIES` alone (`HQ_SPOT_WEIGHT` at 0, the evaluation unchanged).
release: none
sprt: rejected
elo: −2.4 [−12.1, +7.3]
pairs: 2320
full_time: −2.4 [−12.1, +7.3]
screening: "(symmetric ties alone; screenings +3.7, +6.6, +16.1 and +12.7); the HQ spot on turn 1 −15.5, a charge on empty spots −48.0, mines valued 2 and 4 more −6.3 and −14.4, the HQ spot after the opening +3.3 (3,200 pairs each)"
decision: dropped
cg_rank: none
---

## Why

The study of v037's 52 lost ranking games
([2026-11-30-lost-games.md](../research/codingame/2026-11-30-lost-games.md))
found:
- As blue we build the mine next to our HQ in 33 to 43% of games, against
  92% as red. In most blue games the spot is still nobody's at game turn 12.
  The opening gives mine spots no weight, and breaks ties by cell index,
  which favours (1, 0) for red and works against (10, 11) for blue.
- A spot we hold waits a median 6 to 8 game turns for its mine. zasmu, in
  the games it won against us, waited 5. A mine costs 15 gold and pays 4 a
  turn.
- Class A of the study (the first contact lost by game turn 12) holds 13
  blue losses of 20.

The owner agreed with the analysis, noted that "we do not always take the
mine spot next to the HQ and it seems again more critical", and chose
(2026-11-30, "Symmetric ties + HQ spot") to screen the three changes,
added one at a time.

## The change

On the branch `claude/ice-and-fire-e130-hq-spot`, three switches, all off
in v037:

- `SYMMETRIC_TIES` (opening): every tie-break by cell index in the opening's
  choices uses the half-turn's index for blue, so that blue's opening is
  red's mirrored on a mirrored position.
- `HQ_SPOT_WEIGHT` (opening): an extra value for the mine spot next to the
  side's own HQ.
- `EMPTY_SPOT_CHARGE` (evaluation): from game turn 7, a charge for each safe
  mine spot of a side's active land that holds no mine, ours less the
  enemy's.

The tie-breaks routed are those of `opening/src/econ.rs` (`Turn::best`,
the order of units in `moves`, the walk to the nearest cell, `mine_spot`)
and of `opening/src/assign.rs` (the targets' sorts, `path_gains`, the
units' order, the goals' sort, the move, fallback, training and fill
choices). A new test (`opening/src/econ/tests.rs`) checks on 640 positions
built half-turn symmetric (40 maps) that blue's opening is red's mirror
with `SYMMETRIC_TIES` on, and not always with it off. A game's start is not
itself symmetric: blue starts with one more cell, (11, 10), and one more
gold. `HQ_SPOT_WEIGHT` 6 is twice the least weight with which both seats
take their HQ spot by turn 2 on the test maps; in the bot's opening, both
seats own it on their first turn on 40 maps of 40, against 0 of 40 for blue
with it off. The opening builds no mine, so the search builds the HQ's.

With all three off the answers are v037's (`speed --expect` on 200
positions). The variants: `control` (`5abe4b1`), `sym` (`SYMMETRIC_TIES`,
`bfb86e3`), `symhq` (and `HQ_SPOT_WEIGHT` 6, `f4c2e31`), `symhqm` (and
`EMPTY_SPOT_CHARGE` 4, `7a843ad`).

## Screening

Against `ice-and-fire-v037`, 3,200 pairs a variant, 5 shards, at
CodinGame's real limits
([run 46375936102](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46375936102)):

| Variant | Adds | Elo over v037 [95%] |
| --- | --- | ---: |
| `control` | nothing | +1.3 [−4.2, +6.8] |
| `sym` | `SYMMETRIC_TIES` | +3.7 [−4.6, +12.0] |
| `symhq` | and `HQ_SPOT_WEIGHT` 6 | −15.5 [−23.7, −7.4] |
| `symhqm` | and `EMPTY_SPOT_CHARGE` 4 | −48.0 [−56.4, −39.6] |

Faults: 4 timeouts of `sym`, 3 of `symhq`, 1 of `symhqm`, none of the
control, in 6,400 games each; v037 between 1 and 3 in each.

Symmetric tie-breaks alone are level with v037. Taking the HQ's mine spot
on the first turn loses (−15.5), and charging safe empty spots loses much
more (−48.0).

## The diagnosis

The owner chose (2026-11-30, "Diagnose first") to look before deciding. In
80 local games of each variant against v037 (time scale 0.5), `symhqm`
built more mines (70 gold on buildings in game turns 7 to 12, against 61 for
the control; 2.1 mines at game turn 12 against 1.5) and held as many spots,
yet lost 51 of 80 games (the control 39), its material level with v037's
(−5 at game turn 13). The charge, ours less the enemy's, counted spots
held: taking an enemy cell with an empty spot lowered our evaluation by 4,
and losing one of ours raised it by 4, which misled the search in fights.
Taking the HQ spot on the first turn likely costs blue a step in the
opening's race for land.

## The retry

The owner chose (2026-11-30, "Mine bonus + later HQ spot") to screen
instead, all with `SYMMETRIC_TIES`:

- `MINE_EXTRA` (evaluation): from game turn 7, each safe mine counts this
  much more, a reward for mines built rather than a charge on spots held;
- `HQ_SPOT_LATE` (evaluation): from game turn 7, after the opening, holding
  the mine spot next to the side's own HQ counts this much.

`EMPTY_SPOT_CHARGE` is removed; `HQ_SPOT_WEIGHT` stays at 0. With all off
the answers are v037's (`speed --expect`, 2,000 positions). The variants:
`control` (`6fee1fa`), `sym` (`29f02c3`), `symm2` (`MINE_EXTRA` 2,
`5593952`), `symm4` (`MINE_EXTRA` 4, `c3ca63c`), `symhql` (`HQ_SPOT_LATE`
10, `2635e32`), on a fresh seed, 20261130.

Against `ice-and-fire-v037`, 3,200 pairs a variant, 4 shards
([run 46380409137](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46380409137)):

| Variant | Adds | Elo over v037 [95%] |
| --- | --- | ---: |
| `control` | nothing | −3.0 [−8.3, +2.2] |
| `sym` | `SYMMETRIC_TIES` | +6.6 [−1.7, +14.9] |
| `symm2` | and `MINE_EXTRA` 2 | −6.3 [−14.6, +2.0] |
| `symm4` | and `MINE_EXTRA` 4 | −14.4 [−22.6, −6.3] |
| `symhql` | and `HQ_SPOT_LATE` 10 | +3.3 [−5.0, +11.6] |

Faults: 1 or 2 timeouts of each variant, 0 to 2 of v037, in 6,400 games
each.

Valuing mines more loses, the more the worse: building sooner costs more
than it earns in the game turns where the first fights are decided. Valuing
the HQ spot after the opening adds nothing to `sym`. `sym` leans above
v037 on both seeds, +3.7 and +6.6 (+2.4 and +9.6 over the controls).

## Decision

The owner chose (2026-11-30, "Keep it to ship it together with an other
improvement") to keep `SYMMETRIC_TIES` without an SPRT of its own, as E122's
`m4` was carried into v037: the next experiment builds on this branch with
it on, and its candidate's SPRT judges both. `HQ_SPOT_WEIGHT`, `MINE_EXTRA`
and `HQ_SPOT_LATE` stay at 0: taking the HQ's mine spot on the first turn,
valuing mines more and valuing the HQ spot after the opening did not gain.

## The candidate

`sym` was the control of the next two experiments, and stayed above v037
on both: +16.1 [+7.7, +24.5] in E131's screening and +12.7 [+4.4, +21.0] in
E132's (3,200 pairs each), both of which were dropped. Its four screenings
against v037 read +3.7, +6.6, +16.1 and +12.7. The owner chose (2026-12-02,
"SPRT the symmetric opening") to make it a candidate of its own.

The candidate `ice-and-fire-v038` was v037 with `SYMMETRIC_TIES` on. `MINE_EXTRA` and
`HQ_SPOT_LATE`, at 0, are removed from the evaluation, which is v037's;
`HQ_SPOT_WEIGHT` stays in the opening at 0. The same pull request lands the
tools of the opening study
([2026-11-30-opening-approach.md](../research/codingame/2026-11-30-opening-approach.md)),
which build on `Params::symmetric`: `ice-and-fire-review codingame-approach`,
`opening-proxy` and `opening-study`.

## SPRT

On #435, at CodinGame's speed and real limit, in blocks of 10 pairs over 8
runners: the smoke test against `random` won its 100 pairs; against
`ice-and-fire-v037`, after 2,320 pairs (4,640 games), −2.4 [−12.1, +7.3],
LLR −3.04 (bounds ±2.94): rejected. A local match of the same two files
(200 pairs, 4 games at once on 4 cores) read +33.1 [+1.6, +65.2].

## What was learned

The symmetric ties do what they were made for (blue's opening is red's
mirrored: 0 differences in 960 turns of each planner, the review of #435),
but that does not make the bot stronger: the SPRT reads −2.4, against
screenings of +3.7, +6.6, +16.1 and +12.7. Two of those screenings exclude
the SPRT's estimate from their 95% intervals.

The owner chose (2026-12-02, "Drop it, keep the option off") to drop E130:
no release; `SYMMETRIC_TIES` stays in the opening, off (v037's answers),
so that the opening study's tools, which play it on and off, land with it.

## The gap between the screenings and the SPRT

The owner then chose ("Yes, compare the setups") to find out why the
screenings and the SPRT disagreed. The two use the same setup: each runner
calibrated to CodinGame's speed at 4 games at a time, the same arena, and
the same seeds, `SEED=1` from `evaluation.env` with one seed stream a
shard. The difference is in which games were counted, and on which maps.

- **The verdict counted half the games played.** The SPRT counts complete
  rounds (one block from every runner), so the slowest runner sets the pace
  while the fast ones play ahead. The 29 rounds counted were the first 290
  pairs of each runner's stream; the runners played 4,620 pairs in all:

  | Pairs of the SPRT | Pairs | Elo over v037 [95%] |
  | --- | ---: | --- |
  | Counted (the first 290 of each runner) | 2,320 | −2.4 [−12.1, +7.3] |
  | Played after those | 2,300 | +25.4 [+15.5, +35.4] |
  | All | 4,620 | +11.4 [+4.5, +18.4] |

  All 8 runners read higher on their later pairs than on their first 290.
- **The symmetric opening's effect depends on the map.** On the same map,
  its pair result in one run correlates 0.31 to 0.41 with its result in
  another; between two bots that play alike (the screenings' controls, which
  give v037's answers) the correlation is 0.00. The map holds about a third
  of the variance of a pair's result.
- **The counted maps were unfavourable ones.** The screenings with seed 1
  (E130's first screening, and the controls of E131 and E132) played those
  same maps, and two of the three also read low there: −6.5, −1.2 and +15.3
  on them, against +14.5, +26.2 and +10.5 on the SPRT's later maps. The
  screening on other maps (seed 20261130) shows no such dip early in its
  runs (+3.9 on each runner's first 290 pairs, +8.2 after), so the runners
  are not the cause.
- **Three of the four screenings were not independent:** with seed 1 they
  played the same maps as each other and as the SPRT's first runners.

Pooled over the 8,870 distinct maps of the SPRT and the four screenings
(3.9 games a map, maps weighted equally), the symmetric opening reads
+10.5 [+6.0, +15.0] over v037. Every SPRT plays with `SEED=1`, so its
verdict always counts the first maps of the same 8 seed streams, which the
screenings on the default seed play too: a screening and the SPRT that
follows it are not independent tests.

As red the symmetric bot plays v037's opening (the ties change blue's
only), and it wins as often as v037's controls (54.5% to 56.2% against 54.7%
to 55.7%); as blue it wins 46.5% to 48.4% against 44.4% to 44.7%. The map
effect is therefore which tie order serves blue better on that map.

The owner chose (2026-12-02, "Fresh-map SPRTs, then retest") to give each
SPRT maps of its own, with a decision record, and then to test the
symmetric ties again on fresh maps as a new experiment; and first ("Offline
study first") to study, on the games already played, whether the better
tie order can be told from the map before the game.

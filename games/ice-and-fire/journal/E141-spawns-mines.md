---
id: E141
date: 2026-12-04
pull_request: "#459"
parent: ice-and-fire-v038
hypothesis: From game turn 9, v038 trains about 2 more level-1 units a game than zasmu and builds a third to a half fewer mines; fewer level-1 trainings, and mines built on the spot the enemy needs the most gold to reach, spend the gold better and beat ice-and-fire-v038.
short: "From game turn 9, fewer level-1 trainings and mines built on the spot the enemy needs the most gold to reach spend the gold better and beat `ice-and-fire-v038`"
change: "The candidate (the screenings' `f5s`): from game turn 9, the evaluation charges a side 6 for each of its level-1 units on its active cells beyond 5 (`eval::L1_FREE`, `eval::L1_OVER`), and a mine is offered only on the free spots that the enemy's chains of trainings need the most gold to reach (`actions::MINE_SPOT`). The other switches screened stay in the source, off: `CROWD`, `CROWD_BACK`, `DEAD_END`, `SPOT_CLAIM`, `SPOT_REACH`, `TOWER_TO_MINE`, `INVEST`, `EVEN`, `SPOT_SEED`, with `EVEN_CUT` and `INVEST_CUT`."
release: ice-and-fire-v039
sprt: accepted
elo: +16.5 [+5.8, +27.2]
pairs: 1520
full_time: +16.5 [+5.8, +27.2]
screening: "the level-1 cap with `MINE_SPOT`; screening: the cap alone +14.6 twice, every rule acting before the search lost once it acted (−9 to −42), 1,600 pairs each"
decision: promoted
cg_rank: Legend, 2nd of 96 (2nd of 947 overall), score 33.53 (zasmu 36.86), ranking ended 2026-12-04: submitted through the API on the owner's approval (submission 41913455); none of its 160 ranking games lost to a timeout of ours (v038: 1 of 160)
---

## Why

The owner (2026-12-04): "sometimes irrelevant units are spawned, often in crowded areas"; "it would be much more relevant to try to get mines in the middle game, and maybe try to have a nudge towards building mines", "on the most protected mine spots".

Measured on v038's 382 collected games against zasmu (data branch `claude/codingame-games` at 803b138b, replayed by our engine with no disagreement; the study tool `spawns.rs` was a scratch example of `ice-and-fire-review`), game turns 7 to 20, within each seat (as red: v038's 329 games against zasmu's 53; as blue: zasmu's 328 against v038's 53):

| As red | Turns 9–12 | 13–16 | 17–20 |
| --- | ---: | ---: | ---: |
| Level-1 trainings a game, v038 / zasmu | 2.40 / 1.64 | 2.80 / 2.36 | 2.40 / 1.45 |
| Our units within 2 steps of the new unit | 1.43 / 1.38 | 1.34 / 1.46 | 1.41 / 1.58 |
| Trainings with no takeable cell next to the unit | 11% / 30% | 20% / 24% | 26% / 35% |

| Mines built a game | Turns 7–10 | 11–14 | 15–20 |
| --- | ---: | ---: | ---: |
| As red, v038 / zasmu | 0.87 / 1.11 | 0.86 / 1.17 | 0.43 / 0.89 |
| As blue, v038 / zasmu | 0.57 / 1.42 | 0.45 / 1.33 | 0.38 / 0.83 |
| v038's mine on the spot the enemy's chains need the most gold to reach (red, 2+ free spots) | 82% | 84% | 75% |

Our new units are no more crowded than zasmu's and lead nowhere less often; we train more of them and build fewer mines. zasmu is often ahead when it builds, so these figures do not show that its choices win. Earlier bonuses for mines in the evaluation came out level or weaker (E111, E113, E135): the evaluation values held gold as a threat of a strike. The mine switches here act on the plan, before or after the search, instead.

In forms the owner chose, for spawns: too many level-1 units, units that lead nowhere, units next to many of ours; for mines: a mine instead of a tower, and "more advanced logic: mine when both [sides] protect well (not saving in this case but rather investing if we are in the early/middle game)"; and the spot the enemy needs the most gold to reach as the most protected. After the first screenings: "Make sure to spend instead of saving when even in territory and not at risk", "Mines on the most protected spots [...] Enforce it", and "Could we favor spawning units to get mines too?", meant as "training units to reach unclaimed mine spots that could be reached easily"; then "I would prefer spawning one unit oriented towards a mine spot. Multiple units can be spawned only if there is a lot of territory and both units will be able to conquer a lot of unclaimed territory".

## Change

Every switch is a constant of the plan bot, off in v038; the minifier folds the ones left off out of the release ([ADR 0068](../../../docs/adr/0068-bundler-folds-constant-switches.md)). From game turn 9 (`eval::SPAWN_FROM`):

- **Level-1 units.** `L1_OVER`: each level-1 unit of a side on its active cells beyond `L1_FREE` costs it `L1_OVER` in the evaluation. `CROWD`: each costs `CROWD` for each of the side's units next to it. `CROWD_BACK` replaced it after the owner's "maybe it was not done properly": a level-1 unit at the back (no enemy within 2 steps, no takeable cell next to it, a unit of ours next to it) costs `CROWD_BACK`, once. `DEAD_END`: no single level-1 training is offered on a neutral cell with no takeable neighbour.
- **Mine spots.** `MINE_SPOT`: a mine is offered only on the free spots that the enemy's chains of trainings, after its movers step, need the most gold to reach. `SPOT_CLAIM`: each mine spot on a side's active cells that the enemy cannot take at its next turn counts `SPOT_CLAIM`, with or without a mine, until game turn 20. `SPOT_REACH`: the generator also offers the chains of 2 or more trainings, at most `SPOT_REACH`, to the neutral spots, at every node of the search, until game turn 20 (`SPOT_REACH_UNTIL`).
- **Mines at the root, on the turn the bot plays only.** `TOWER_TO_MINE`: each tower of the plan found is replaced by a mine on the costliest safe spot when that leaves our exposed cells and the enemy's chain to our HQ no worse. `INVEST`: mines before the search when both sides protect well. `EVEN`: mines before the search when the land is even (active cells within `EVEN_MARGIN`) and we are not at risk. Both build on the costliest safe spot, one (1) or as many as the gold allows (2). `SPOT_SEED` (round 4): one level-1 unit before the search on a neutral cell next to our land, at most 3 steps through unclaimed cells from a neutral spot out of the enemy's reach that none of our units is as near to; a second only toward another spot, when each unit has 8 unclaimed cells of its own within 3 steps.

**The risk tests.** `EVEN` and `INVEST` first called a side safe when the enemy could take none of its cells at its next turn (`EVEN_EXPOSED`, `INVEST_EXPOSED`). Logged in 50 games against v038 (fixed tries), that held on 5 of 271 of the bot's turns from game turn 9 to 20 (our cells the enemy could take: quartiles 7, 12, 23), and for both sides on 1 of 271: in rounds 1 to 3, `EVEN` and `INVEST` almost never acted, and their variants played as their controls. From round 4, `EVEN_CUT` and `INVEST_CUT` test instead the cells the enemy's best cut (`tactics::cut::cuts`, up to 5 trainings) would take or cut off if we passed: at most 2 on 58% of those turns, at most 4 on 71%, while our gold stood at 47 (median) and 76 (upper quartile). With `EVEN_CUT` 2 and a margin of 3, `EVEN` built a mine on 20 of 282 turns, `SPOT_SEED` trained on 10, `INVEST` (`INVEST_CUT` 2) on 29, and `TOWER_TO_MINE` changed 3 of 110 plans with a tower.

The terms dump (`analysis::terms::fixed`) counts E141's unweighted charges, so that the terms still add up to the evaluation.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v038` at CodinGame's speed and limits, 1,600 pairs in 2 shards, the run's own maps.

| Round (run) | Variant | Switches | Elo over ice-and-fire-v038 [95%] |
| --- | --- | --- | ---: |
| 1 ([47297946110](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47297946110)) | spot | `MINE_SPOT` | −0.9 |
| 1 | towermine | `MINE_SPOT`, `TOWER_TO_MINE` | −5.9 |
| 1 | invest1 | `MINE_SPOT`, `INVEST` 1 (exposed 0) | −5.6 |
| 1 | investall | `MINE_SPOT`, `INVEST` 2 (exposed 0) | −8.5 |
| 1 | invest1e2 | `MINE_SPOT`, `INVEST` 1, `INVEST_EXPOSED` 2 | +4.8 |
| 1 | deadend | `DEAD_END` | −0.4 |
| 1 | crowd4 | `CROWD` 4 | −16.1 |
| 1 | l1cap | `L1_FREE` 4, `L1_OVER` 6 | +5.9 |
| Tuning ([47301151638](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47301151638)) | f4c4, f4c6, f4c10 | `L1_FREE` 4, `L1_OVER` 4, 6, 10 | +7.8, +13.0, −11.1 |
| Tuning | f5c4, f5c6, f5c10 | `L1_FREE` 5, `L1_OVER` 4, 6, 10 | +7.2, +14.6, −9.1 |
| Confirmation ([47335480827](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47335480827)) | f4c6, f5c6 | confirmation | +5.2, +14.6 |
| 2 ([47338137101](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47338137101)) | ctl | f5c6, `MINE_SPOT` | +9.6 [−0.8, +19.9] |
| 2 | even1, evenall | ctl, `EVEN` 1 or 2 (margin 3, exposed 0) | +17.4 [+7.1, +27.7], +9.1 |
| 2 | even1w, evenallw | ctl, `EVEN` 1 or 2 (margin 6, exposed 2) | +4.1, +1.3 |
| 2 | back2, back4 | ctl, `CROWD_BACK` 2, 4 | +11.7, +13.0 |
| 3 ([47341640141](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47341640141)) | e1 | even1 | +14.6 [+4.3, +24.9] |
| 3 | e1back4 | e1, `CROWD_BACK` 4 | +14.3 |
| 3 | e1c2 | e1, `SPOT_CLAIM` 2 | +15.6 [+5.5, +25.8] |
| 3 | e1r2, e1r2c2, e1r3c2, e1r2c4 | e1, `SPOT_REACH` 2 or 3, `SPOT_CLAIM` 0, 2 or 4 | −13.3, −10.4, −25.5, −31.1 |
| 3 | e1all | e1, `CROWD_BACK` 4, `SPOT_REACH` 2, `SPOT_CLAIM` 2 | −9.6 |
| 4 ([47347465364](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47347465364), [47347482694](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47347482694)) | f5s | ctl | +4.1 [−6.0, +14.3] |
| 4 | ev2 | f5s, `EVEN` 1, `EVEN_CUT` 2 (margin 3) | +2.2 [−8.2, +12.6] |
| 4 | ev2m6, ev4m6 | f5s, `EVEN` 1, margin 6, `EVEN_CUT` 2 or 4 | −10.6, −8.9 |
| 4 | evall4m6 | ev4m6 with `EVEN` 2 | −32.7 |
| 4 | ev4m6dead | ev4m6, `DEAD_END` | −5.0 |
| 4 | ev4m6inv | ev4m6, `INVEST` 1, `INVEST_CUT` 2 | −20.4 |
| 4 | ev4m6seed1, ev4m6seed2 | ev4m6, `SPOT_SEED` 1 or 2 | −35.5, −39.9 |
| 4 | ev4m6mix | ev4m6, `SPOT_SEED` 2, `INVEST`, `DEAD_END`, `TOWER_TO_MINE`, `SPOT_CLAIM` 2 | −41.7 |

What the screenings say:

- **The level-1 cap is the one change that holds up.** `L1_FREE` 5 with `L1_OVER` 6 came out +14.6 twice alone, and with `MINE_SPOT` +9.6, +14.6 (e1, whose `EVEN` almost never acted) and +4.1. The same bot measured from +4.1 to +14.6 in three runs: differences below about 10 Elo between variants say nothing.
- **Every rule that acts before the search lost once it acted, the more the more often:** a mine when even and safe level at its narrowest gate (ev2) and −9 to −11 wider, all the gold in mines −33, a mine when both sides are safe −20, a unit sent toward a spot −36 and −40, all of them −42. Chains of trainings to spots offered in the search lost too (−10 to −31). A screening does not say why; `SPOT_SEED`'s loss is large for a rule that acted on a few percent of turns, and its games were not looked at.
- **Crowding**: a cost per neighbour lost (−16.1); one for crowded units at the back came out level on the cap (+11.7 and +13.0 against +9.6; +14.3 against +14.6). `DEAD_END` level alone and on ev4m6. `MINE_SPOT` level alone (−0.9) and kept, as the owner asked to enforce it. `TOWER_TO_MINE` rarely changes a plan.

The owner chose in a form (2026-12-04) to run the SPRT of `f5s`.

## SPRT

The SPRT workflow on #459, against `ice-and-fire-v038` at CodinGame's speed and real limit, in blocks of 10 pairs over 8 calibrated runners, on maps of the candidate's own (seed 836602452972853572, ADR 0066):

```
Smoke test: ice-and-fire-v039 vs random: 200 games, 200 wins; 0 timeouts, 0 crashes, 0 invalid answers
ice-and-fire-v039 vs ice-and-fire-v038: 3040 games, 1520 complete pairs
  ice-and-fire-v039: 1592 wins, 0 draws, 1448 losses (score 52.4%)
  Elo of ice-and-fire-v039 over ice-and-fire-v038: +16.5 [+5.8, +27.2] (95%, from pairs)
  pairs by ice-and-fire-v039's points (0, 1/2, 1, 3/2, 2): [249, 0, 950, 0, 321]
  ice-and-fire-v039 faults: 8 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v038 faults: 8 timeouts, 0 crashes, 0 invalid answers
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 3.87 (bounds -2.94, 2.94) after 1520 pairs
Verdict: ACCEPTED: ice-and-fire-v039 is stronger than ice-and-fire-v038
```

That run was at 0e2f574 ([run](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47352933372)). The merged head, dd61ce4, rebuilt the readable copy after the review's doc fixes, and the SPRT ran again on it: the same minified release, byte for byte, accepted at +26.7 [+10.3, +43.1] after 640 pairs (LLR 3.11; faults 3 timeouts against v038's 7; [run](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47354717868)). The entry keeps the first, longer run as its result. Its estimate, +16.5, is above +15: the release shipped at once (ADR 0062).

On CodinGame (submission 41913455, 2026-12-04), v039 won its three test games against the default bot and ended its ranking 2nd of 96 in Legend, score 33.53 against v038's 32.05 the day before (zasmu 36.86, 36.66 then); these scores come from games against the league as it stood on each day, so they do not measure the gain by themselves.

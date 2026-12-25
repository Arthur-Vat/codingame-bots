# A Code of Ice and Fire: roadmap

The state of this game in the new-game lifecycle ([playbook](../../docs/NEW_GAME.md), [ADR 0035](../../docs/adr/0035-new-game-lifecycle.md)). The owner decides at the end of every stage; each gate records his answer and its date. Skill `new-game` reads this file to name the next stage.

**Stage in progress:** 10. Iteration
**Owner's stopping rule:** none yet

| # | Stage | Status | Gate: the owner's answer |
| --- | --- | --- | --- |
| 1 | Intake | Done (2026-10-17) | Facts in [guides/facts.md](guides/facts.md), #157 merged; "Merge 157 and go on" (2026-10-17) |
| 2 | Rules | Done (2026-10-17) | [RULES.md](RULES.md), #158 merged; "Merge #158, go on" (form, 2026-10-17) |
| 3 | Model | Done (2026-10-17) | [MODEL.md](MODEL.md), #159 merged; "Merge #159" (form, 2026-10-17) |
| 4 | Framework gaps | Done (2026-10-17) | [ADR 0039](../../docs/adr/0039-ice-and-fire-maps-and-studio.md) merged (#160); "Merge #160" (form, 2026-10-17) |
| 5 | Referee and engine | Done (2026-10-19) | `rules-check` on CodinGame: no difference in 4 Bronze games, both seats ([RULES.md](RULES.md)); "Merge #175, then record (Recommended)" (form, 2026-10-19) |
| 6 | Arena and baseline bots | Done (2026-10-17) | Arena, baselines and the game's numbers, #166 merged; "Merge #166", then "Fresh session, then stage 7" (forms, 2026-10-17) |
| 7 | Studio | Done (2026-10-17) | Adapter, renderer and baseline bots, #167-#169 merged; "The studio works perfectly", with the card's picture changed (2026-10-17) |
| 8 | Research | Done (2026-10-19) | [research/README.md](research/README.md), #177 merged; prototypes "plan + phases (Recommended)", no anneal (form, 2026-10-19) |
| 9 | Approach and first bot | Done (2026-10-22) | `plan` is the approach: [E002](journal/E002-plan.md), `ice-and-fire-v002`, #182 merged; "Merge #182 (Recommended)" (form, 2026-10-22) |
| 10 | Iteration | In progress | |
| 11 | Retrospective | Not started | |

Status is `Not started`, `In progress`, `Waiting for the owner` or `Done (YYYY-MM-DD)`.

## Current stage

Iteration: one experiment per pull request ([journal](journal/README.md)).

- [x] E003, the early game: research ([research/early-game.md](research/early-game.md)), an opening benchmark, the openings inside the `plan` bot, the best as `ice-and-fire-v003` through the SPRT against v002: accepted, +299.8 Elo ([E003](journal/E003-opening.md), #183)
- [x] E004, the early game planned on the first turn: a crate for the opening, a heuristic score of the middle game and an in-process harness (#184); tuned weights, a portfolio of weights chosen per map and five turn-1 planners compared at equal time by a heuristic score (the economy, then the Voronoi share); the portfolio, the best against v003 in the arena, inside the `plan` bot as `ice-and-fire-v004` through the SPRT against v003: accepted, +51.9 Elo ([E004](journal/E004-planned-opening.md), #184, #185)
- [x] E005, more time and other heuristics for the first turn's choice, and a study of what decides games ([research/game-study.md](research/game-study.md)): no gain, dropped ([E005](journal/E005-first-turn.md))
- [x] E006, a plan search that guards its necks: two penalties and neck-safe growth, all weaker than v004, dropped ([E006](journal/E006-necks.md))
- [x] E007, a gold reserve in the middle game: the plan search kept 20 gold after its turn except for attacks, as `ice-and-fire-v005`; SPRT rejected against v004, −15.9 Elo, dropped ([E007](journal/E007-reserve.md), #186)
- [x] E008, a seat-symmetric opening (ties broken by the cell's index as red sees it), after the first review batch: level with v004 (+5.2 Elo, 200 pairs), dropped; blue's missing mine comes from its extra starting cell and costs it nothing ([E008](journal/E008-symmetric-opening.md))
- [x] E009, an upkeep check in the plan search (no action that makes income negative): debt wipe-outs fell from 31 to 1 in 400 games but results did not change (+1.7 Elo, 200 pairs), dropped; the wipe-outs come at the end of games already lost ([E009](journal/E009-upkeep-check.md))
- [x] E010, the early game planned for our side alone (compact, no thin lines, toward the enemy HQ; an anytime beam over 7 turns) and a shape term in the middle-game evaluation, as `ice-and-fire-v005` through the SPRT against v004: accepted, +44.1 Elo ([E010](journal/E010-solo-opening.md), #194)
- [x] E011, a red-seat opening that pulls harder toward the enemy HQ and penalizes shape less, after the first metrics report: four forms; the best (+16.5 Elo, 400 pairs) lost on 600 new pairs (−18.5), dropped ([E011](journal/E011-red-opening.md))
- [x] E012, a middle-game shape term on the cuts the enemy can reach instead of the joints, after the first metrics report: three forms, all pointing lower than v005 (−10 to −23 Elo, 400 pairs) and the one without joints clearly weaker, dropped ([E012](journal/E012-cut-off-term.md))
- [x] E013, the opening's length and replans, after the time per move of the first metrics batch: nine variants against v005 (400 pairs each); the mine fix and no replans level (−10 Elo), shorter openings −52 to −300, longer ones −92 to −460, dropped ([E013](journal/E013-opening-length.md))
- [x] E014, a middle-game search that climbs again from other first actions until its time is up, with cuts of up to 5 trainings, as `ice-and-fire-v006` through the SPRT against v005: accepted, +74.1 Elo ([E014](journal/E014-search-restarts.md), #204)
- [x] E015, the cheapest chain to an HQ on bitboards in the evaluation (the same costs, 10 to 20 times faster), after a profile of the middle game, as `ice-and-fire-v007` through the SPRT against v006: accepted, +57.7 Elo ([E015](journal/E015-path-cost.md), #206)
- [x] E016, longer cuts (to 8 or 10 trainings) when the climbs find nothing new, and 45 ms turns: four variants against v007 (400 pairs each), all level (−8.7 to +4.3 Elo) though they think 2 to 4 times longer, dropped ([E016](journal/E016-deeper-cuts.md))
- [x] E017, the evaluation's weights fitted to 1,000 v007 self-play games (logistic regression on 26,889 positions): barely better at predicting the winner, and clearly weaker in play (−37.5 to −78.6 Elo against v007, 400 pairs each), dropped ([E017](journal/E017-fitted-weights.md))
- [x] E018, the best plans scored one turn deeper (the opponent's reply, then our best answer): top 2, 4 or 8 plans or all against v007 (400 pairs each, top 4 again on 600), from −43.7 (all) to level, dropped ([E018](journal/E018-two-turn-look.md))
- [x] E019, the opponent's own climbed plan (moves, trainings, cuts) among the replies the search plans against, after a study of v007's lost games, as `ice-and-fire-v008` through the SPRT against v007: accepted, +78.5 Elo ([E019](journal/E019-opponent-plan.md), #210)
- [x] E020, a level-2 unit counted at 5 rather than 20 in the evaluation, after a study of v008's losses (towers counted more were clearly weaker), as `ice-and-fire-v009` through the SPRT against v008: accepted, +39.8 Elo ([E020](journal/E020-level-two-units.md), #213)
- [x] A study of towers, HQ threats and cuts in 1,000 v009 self-play games, with tools for the next experiments (the review tool's `towers`, `bank` and `screening`, the plan bot's analysis mode): a threat's urgency falls by about 0.42 a turn, half of the towers answer threats 5 or more turns away, and the parameters proposed for E021 to E025 ([research/towers-and-threats.md](research/towers-and-threats.md), #215)
- [x] Evaluations at CodinGame's speed and real limit, calibrated on each machine with the timing bot's workload ([ADR 0048](../../docs/adr/0048-ice-and-fire-codingame-speed.md), #233): the calibration in the SPRT and league scripts, `scripts/calibrate.sh` for screenings, and the League replay workflow
- [x] The league's 105 stored pairings replayed at those settings (League replay run 41204625632, 15 shards in 52 minutes, owner's go-ahead "Start the replay (Recommended)"): the new `league.jsonl` and `LEADERBOARD.md`, same order of the bots
- [ ] E032: the plan bot's hard limit at 56 ms by its clock, every phase bounded, screened and tested at the calibrated settings against v014
- [x] E033, mines in the middle game, the first experiment proposed by the report on 2,177 CodinGame games: a mine the enemy cannot take at its next turn counted a quarter of its side's active cells above its income, as `ice-and-fire-v015` through the SPRT against v014: accepted, +11.4 Elo ([E033](journal/E033-middle-game-mines.md), #293)
- [x] E034, an opening for expansion, after the owner's question on E033: no mine in the opening and its planner weighing cells 3 and income 1 rather than 4 and 3, as `ice-and-fire-v016` through the SPRT against v015: accepted, +31.0 Elo ([E034](journal/E034-expansion-opening.md), #294)
- [x] E037, units' moves in the threatened cells, one of three middle-game experiments run in parallel (E035, gold in the pressure term; E036, upkeep of strong units): the enemy's units of level 2 or 3 step first, for free, in the cells it can take at its next turn, each counted 5/4 rather than 7/4, as `ice-and-fire-v017` through the SPRT against v016: accepted, +15.0 Elo ([E037](journal/E037-unit-moves.md), #295)
- [x] E036, upkeep of strong units, the second of the three middle-game experiments: a level-3 unit charged one turn of upkeep rather than three, as `ice-and-fire-v018` through the SPRT against v017: accepted, +7.6 Elo ([E036](journal/E036-unit-upkeep.md), #296)
- [x] E042, a standing threat on the enemy HQ, after the study of chains and trades in v014's CodinGame games (E038 to E041, the study's other experiments, dropped): a side that can pay at its next turn for its chain to the enemy HQ counts the gold it would have left, up to 100, as `ice-and-fire-v019` through the SPRT against v018: accepted, +20.3 Elo ([E042](journal/E042-hq-pressure.md), #304)
- [x] E043, units' moves in the chain to the enemy HQ, after E042: the chain behind the pressure term and the standing threat lets each side's level-2 and level-3 units step first at no cost, as `ice-and-fire-v020` through the SPRT against v019: accepted, +29.9 Elo ([E043](journal/E043-moving-margin.md), #307)
- [x] E044, blockers of the remembered replies, after a study of defensive turns in the collected CodinGame games: the search is also offered a tower on each of our free cells that the opponent's remembered replies enter, as `ice-and-fire-v021` through the SPRT against v020: accepted, +31.4 Elo ([E044](journal/E044-blockers.md), #312)
- [x] E045, no units on our own cells, after a study of the gold spent per turn in the collected CodinGame games: the search is offered no training on our own empty active cells, as `ice-and-fire-v022` through the SPRT against v021: accepted, +30.5 Elo ([E045](journal/E045-own-cell-units.md), #314)
- [x] E055, the opening's units spread and its plan over 9 turns, after a study of the first 10 turns against the top 10 (E051 and E052 combined; E046 to E050, E053 and E054 dropped): a cell worth 2 less to the opening for each of our units next to it, the plan over 9 of our turns rather than 7 and 45 ms a turn rather than 40, as `ice-and-fire-v023` through the SPRT against v022: accepted, +44.5 Elo (a first run +65.9) ([E055](journal/E055-spread-and-horizon.md), #324)
- [x] E056, spending in the opening on top of v023's spread units (gold weighed less lost again): the opening's purchases pay back by game turn 18 rather than 15, as `ice-and-fire-v024` through the SPRT against v023: accepted, +19.7 Elo ([E056](journal/E056-opening-spend-v023.md), #326)
- [x] E058, mines early in the middle game, after the study of v023's CodinGame games (E057, blue's opening, and E059, exposure before the cut, dropped): a safe mine counts 6 more until game turn 15, as `ice-and-fire-v025` through the SPRT against v024: accepted, +15.6 Elo ([E058](journal/E058-early-mines.md), #331)
- [x] E060, idle units, after an analysis of income, upkeep and units in v024's and v025's CodinGame games (units that walk to free land, as the top 1's do): each unit costs its side 2 for every step beyond the first to the nearest cell not its side's, up to 4 steps, as `ice-and-fire-v026` through the SPRT against v025: accepted, +59.2 Elo ([E060](journal/E060-idle-units.md), #332)
- [x] E067, game turn 7 played by the search, after an analysis of v025's and v026's CodinGame games against the top 5 in both seats (E065, a two-turn check of the final choice, and E066, blocked units, dropped): the opening ends at game turn 6 at the latest, as `ice-and-fire-v027` through the SPRT against v026: accepted, +32.7 Elo ([E067](journal/E067-turn-seven.md), #344)
- [x] E076, fall back and guard, after an analysis of v029's and v030's CodinGame games against zasmu's first contacts (E075, towers just in time, dropped, #376): a unit on a cell the enemy can reach steps along the border and a tower goes on the cell it leaves, and E073's goal counts until game turn 14, as `ice-and-fire-v031` through the SPRT against v030: accepted, +11.7 Elo ([E076](journal/E076-fall-back.md), #375)
- [ ] The frontline plan, the owner's three goals of 2026-11-20 (a frontline unit per objective, the race for the centre, room for the back line), in eight steps ([research/codingame/2026-11-20-frontline-plan.md](research/codingame/2026-11-20-frontline-plan.md)):
  - Step 1 done, the goals measured in the games against zasmu with `codingame-roles` (no bot change; [research/codingame/2026-11-20-roles-step1.md](research/codingame/2026-11-20-roles-step1.md));
  - Steps 2 and 3 done, switched off (`bots/plan/src/strategy`, the plan bot's analysis mode `strategy`): objectives valued by the land the side gains, ranked without a cut, a race of both sides' arrivals that names the first holder of 74 to 78% of the objectives in the games against zasmu, roles kept between turns with one training per cell within the gold;
  - Step 4 (E077, [journal](journal/E077-strategic-turn.md)) parked after two screening rounds: the strategic turn's steps opened cut-offs (fixed by roles only for units the enemy cannot reach and a safe-step filter; leader +14.8 on one seed, unconfirmed), and the race is mostly decided before game turn 7; its code left `main` on 2026-12-25, last in the tag `ice-and-fire-v050`;
  - Step 7 (E080, the opening by roles) in progress, on the owner's choice.
  - E081 (2026-11-21), found on E080's boards: the shape term counts only joints within 3 steps of the enemy, so the search no longer trains units behind its lines (`ice-and-fire-v032`, SPRT +51.4 over v031; [journal](journal/E081-reachable-joints.md))

Approach and first bot: the list in the [playbook](../../docs/NEW_GAME.md).

- [x] Shared tactics: cheapest chain with towers, cut finder, evaluation (`tactics/`)
- [x] The ladder of reference bots, each adding one step to the one before ([E001](journal/E001-ladder.md), `ladder/`): `chain`, `guard`, `cutter`, `banker`, all published as baseline bots
- [x] ice-and-fire-v001 from `banker`: SPRT accepted against `bronze`, +196.5 Elo, +207.0 at CodinGame's limits (#179)
- [x] `plan`: the plan search with a memory of opponent replies, compared with v001: `ice-and-fire-v002`, SPRT accepted against v001, +126.4 Elo at CodinGame's limits ([E002](journal/E002-plan.md), #182)
- [ ] The owner pastes v001 on CodinGame

Research: the list in the [playbook](../../docs/NEW_GAME.md).

- [x] The contest's post-mortems (the forum, read in full on 2026-10-19) and papers on turns of many commands: 4 forum threads with 15 post-mortems, and 7 papers (one could not be opened) ([research/README.md](research/README.md))
- [x] The approaches ranked by expected strength and cost; the generic method in [docs/research/multi-action-turns.md](../../docs/research/multi-action-turns.md)
- [x] The owner's gate: the prototypes of stage 9 chosen: plan and phases (2026-10-19)

Referee and engine: the list in the [playbook](../../docs/NEW_GAME.md).

- [x] Readable referee and map generator (#161)
- [x] Map generator reproducing the source's maps ([ADR 0041](../../docs/adr/0041-ice-and-fire-source-maps-from-a-spec.md)), checked against maps printed by the source
- [x] A fast, standard-library engine; parity tests against the referee on many random games; property tests (#162)
- [x] A speed baseline ([guides/speed.md](guides/speed.md)) (`cargo run --release -p ice-and-fire-engine --example speed`)
- [x] One bot per league (`wood3`, `wood2`, `wood1`, `bronze`) to climb to Bronze, where the `rules-check` bot can run (owner: never played the game, and one bot per league, 2026-10-17)
- [x] A `rules-check` bot (skill `rules-check`), written (`bots/rules-check/`)
- [x] Each league's bot against the source's boss of that league, run outside the repository: 200 of 200 games won in each league ([guides/bots.md](guides/bots.md), 2026-10-19)
- [x] The `rules-check` bot pasted by the owner on CodinGame in Bronze, where the full rules apply: 4 games as red and blue, 0 differences, the longest 95 turns and 4,045 checks; the maps CodinGame sent hold every map fact of RULES.md (2026-10-19)

Arena and baseline bots: the list in the [playbook](../../docs/NEW_GAME.md).

- [x] The game's arena binary (`arena/`) and `evaluation.env`
- [x] Baseline bots: `random` (the anchor of the ratings) and the greedy `bronze`; a first-valid bot is not needed, since `wait` is always valid (the checklist's "first valid, random, greedy")
- [x] The game's numbers from the arena: seat advantage, game length, draw rate, and how the SPRT's seeds are drawn ([guides/facts.md](guides/facts.md#numbers))
- [x] CI: `ci.sh` plays the arena's games and the evaluation controls (`scripts/ci-scopes.sh` picks up the game's folder by itself)
- [x] The owner's gate: a pull request for stage 6 merged (#166)

Studio: the list in the [playbook](../../docs/NEW_GAME.md).

- [x] The adapter crate `studio/` (`ice-and-fire-studio`) and the board renderer in `studio/web/src/games/ice-and-fire/`; bot seats only, no human play (ADR 0039, decision 4)
- [x] The game's baseline bots in the studio, so that it has bots before its first release ([ADR 0040](../../docs/adr/0040-baseline-bots-in-the-studio.md))
- [x] The owner's gate: the game tried in the studio (2026-10-17), and the home card's picture of the game

## Open questions

- Leagues above Bronze today, and how many players the leaderboard and Legend hold (asked 2026-10-17): answered through the API on 2026-10-31: Wood 3 to Gold, then Legend; 917 ranked players, 83 in Legend, 250 in Gold.
- Whether equal military power after 100 turns is a draw on CodinGame (asked 2026-10-17): not seen in the `rules-check` games. The seats (either) and CodinGame's referee (no difference from the source's) were settled on 2026-10-19 ([RULES.md](RULES.md#platform-facts-to-check)).

## Decisions

- 2026-10-31: evaluations at CodinGame's speed and real limit: "I want to make sure we are closer to codingame limits obviously!"; forms "CG's real limit and speed (Recommended)", "56 ms (Recommended)" (the plan bot's hard limit by its clock), "Calibrate each run (Recommended)" (the time scale measured on each machine with the timing bot's workload); the league's history replayed in parallel: "Replay the whole history with many runners in parallel, it should not take such a long time. Recall you have lets say 15 runners available (5 others for regular CI jobs)" ([ADR 0048](../../docs/adr/0048-ice-and-fire-codingame-speed.md)).
- 2026-10-22: the early game before anything else: "Before implementing anything, I would like you to think about strategies for the early game ... The goal is to maximize the expansion to generate the most income, while also being safe when the middle game begins. You should consider several approaches from a theoretical point of view, then benchmark them. Once best candidates are selected you can use them as part of a full bot, and then you can pick the best" (E003).
- 2026-10-22: stage 9 passed: #182 merged ("Merge #182 (Recommended)", form); `plan`, as `ice-and-fire-v002`, is the approach.

- 2026-10-21: official time limits in all games and 800 pairs per league pairing: "I would like to have the official time control in all games"; "What about 800 pairs? Is it within the job limit? If yes go on with this" ([ADR 0042](../../docs/adr/0042-official-time-limits-and-800-pairs.md)), superseding the 0.2 scale of 2026-10-17.
- 2026-10-19: the first bot is a ladder of reference bots rather than one bot called `phases`: `chain`, `guard`, `cutter`, `banker`, each adding one step to the one before and all published as baseline bots in one pull request; only `banker` is released, as v001 (the owner disliked the name `phases`).
- 2026-10-19: stage 9 releases early (form: "Release early (Recommended)"): shared tactics first, then `phases` as v001 once it beats `bronze`, then `plan` as v002 if it beats v001; the owner wants several modest versions in several pull requests rather than one strong bot at once.
- 2026-10-19: stage 8 passed: #177 merged; prototypes `plan` and `phases`, no `anneal` (form: "plan + phases (Recommended)").
- 2026-10-19: the arena's maps become exactly the source's, rebuilt from a written spec ([MAP_GENERATOR.md](MAP_GENERATOR.md)) by an implementer that never reads the source, and checked against maps printed by the source run unchanged ([ADR 0041](../../docs/adr/0041-ice-and-fire-source-maps-from-a-spec.md); forms: "Clean-room spec (Recommended)", then "Go, in this session (Recommended)").
- 2026-10-19: the owner pasted CodinGame's Wood 3 page, recorded as a source of RULES.md (it agrees with it), and asked for the source's league bosses to be played locally, unchanged and outside the repository (form: "Play bosses locally (Recommended)", "Record the pasted page").
- 2026-10-17: stage 7 passed: "The studio works perfectly"; the owner asked for a picture of the game on its home card, in the style of the others. Stage 8 in a fresh session (form: "Stage 8, fresh session (Recommended)").
- 2026-10-17: the studio also offers each game's baseline bots, so that this game can be watched before its first release (form: "Baseline bots (Recommended)", [ADR 0040](../../docs/adr/0040-baseline-bots-in-the-studio.md)).
- 2026-10-17: stage 6 passed: "Merge #166", then stage 7 in a fresh session (form: "Fresh session, then stage 7").
- 2026-10-17: evaluation time scale 0.2 (10 ms of 50, plus 5 ms tolerance), as ADR 0013 (form: "0.2: 10 ms, as ADR 0013").
- 2026-10-17: stage 6 started while the owner climbs the Wood leagues (form: "Stage 6: arena").
- 2026-10-17: stage 5 go-ahead, in this session (form: "Go, in this session").
- 2026-10-17: framework gaps (form): (1) cg-search and multi-command turns: "Decide at stage 9"; (2) maps: "Own generator + check" ([ADR 0039](../../docs/adr/0039-ice-and-fire-maps-and-studio.md)); (3) studio: "No human play for this game, replay first play later" (ADR 0039).
- 2026-10-17: stage 3 passed: "Merge #159" (form).
- 2026-10-17: stages 3 and 4 in one pull request, the gaps listed, each then brought to the owner (form: "One PR, gaps listed").
- 2026-10-17: stage 2 passed: "Merge #158, go on" (form).
- 2026-10-17: stage 1 passed: "Merge 157 and go on".
- 2026-10-17: the forum thread is read later, for stage 8 (research), not at intake.
- 2026-10-17: the rules come from the source's statement template (`config/statement_en.html.tpl`) rather than a pasted CodinGame page; stage 5's `rules-check` bot checks them against CodinGame's real games.
- 2026-10-17: folder name `ice-and-fire`, the scope of the game's pull requests and decision records.
- 2026-10-17: the owner named A Code of Ice and Fire as the second game.

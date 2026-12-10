# The owner's guidelines for the area bank

What good play is, in the owner's words, for the area bank ([areas.md](areas.md)) and its tools: the generators that propose labels, the models that check them, and the scoring of releases. The plan that uses them is the Claude Docs page [Area bank: detailed plan](https://claude.ai/artifact/3NC666MwNQb4dpKNfaP8nJ) (2026-12-10).

Three lists:

- **Guidelines (G):** what the owner said, quoted with its date and where it was recorded. They change only when the owner says something new.
- **Mistake taxonomy (T):** the kinds of mistakes a model may name when it checks a proposal; each points to the guidelines it breaks.
- **Rules (R):** a guideline made exact enough for code to apply it the same way to every position. Each is drafted from a guideline and has a status: `draft` until the owner approves it in the conversation, then `approved` with the date. A rule's numbers are drafts too.

## Guidelines

| Id | Area | Guideline | The owner's words, date, record |
| --- | --- | --- | --- |
| G1 | Opening | More land than the opponent after the early game: the most cells, then the Voronoi share | "the final goal is to be able to have more territory (maybe max number of cells, then voronoi share) than the opponent after the early game", 2026-11-21 ([E080](https://github.com/Arthur-Vat/codingame-bots/blob/008a4b6a21fe570060ed0b069771c1d721b0ee31/games/ice-and-fire/journal/E080-opening-roles.md), kept on `claude/archive`) |
| G2 | Opening | Rush the centre without neglecting a free mine on the way | "The race should rush towards the center but not neglect the mine"; "2 mines and get close to the center"; "move towards the center while getting a free mine", 2026-12-10 (pilot labels, [labels.jsonl](area-bank-pilot/labels.jsonl)) |
| G3 | Opening, free territory | Leave no hole: no empty cell that can only be reached through our own land | "leaves an empty cell that can only be reached by crossing our territory", 2026-12-10 (pilot labels) |
| G4 | Opening, free territory | Fronts come from the map and are ranked per map; entrances on our side; each area has an entrance, a centre and an offensive cell; one step can bring a unit nearer two goals; the units are coordinated | "the goals should be prioritized carefully depending on the map"; "Also the entrance should be on our side right?"; "multiple coordinated snakes that must not collide", 2026-11-21 and 2026-11-26 (E080) |
| G5 | Opening, free territory | Take both flanks early | the flank study, 2026-11-27: both flanks held by turn 8 in 12 to 14% of our games against 33 to 41% for the top players (HANDOFF, early game study) |
| G6 | All | Train from the tip of the land; match units to targets so that they do not cross | "also spawn from the tip"; targets matched so that two units do not cross, 2026-11-21 (E080) |
| G7 | Opening, free territory | A little land now may be given up for more captured in the next turns | in E080's words (a summary, not a quote): the room term must not cost much territory, but a little land at the end of the early game may be given up for more captured in the turns after, 2026-11-26 |
| G8 | Free territory | A target region reached within 3 turns, scored by the share of it held after 3 turns, distant cells worth more | "identify areas that are targeted (will be reached within 3 turns)", the conversation, 2026-12-10; "we should measure that we have a large share of the cells I identified after 3 turns. Distant cells may value more", 2026-12-10 ([areas.md](areas.md)) |
| G9 | Free territory | After the early game, grow behind our front line | in E080's words (a summary, not a quote): the room is within our territory; past the early game we cannot grow toward the enemy's HQ, so we grow behind our front line, 2026-11-26 |
| G10 | Mines | Spend on mines in the middle game when nothing threatens, rather than keeping gold | "we should spend a lot for mines in the middle game when there is no immediate threat (rather than keeping gold)", 2026-12-05 ([E142](../journal/E142-front-mines.md)) |
| G11 | Mines | The most protected spot first; spots near the front deserve another look | "on the most protected mine spots", 2026-12-04 ([E141](../journal/E141-spawns-mines.md)); "mines spot close to the enemy are never used to build a mine, it should be reconsidered", 2026-12-05 (E142) |
| G12 | Mines, spawning | Do not claim mechanically when the opponent stacks gold: keep what defence needs | "if the opponent is stacking money we may not want to get a mine spot in a deterministic way and not taking into account that we could need this extra gold to defend next", 2026-12-05 ([E148](../journal/E148-home-spot.md)) |
| G13 | Mines | A mine on a chosen spot within 3 turns, unless a hard cut comes first | "a goal for X turns (a mine should be built there - unless we get hard cut within X turns)", the conversation, 2026-12-10; "3 turns (Recommended)", a form answer the same day; the resulting choice is in [areas.md](areas.md) |
| G14 | Spawning | Level-1 units for quiet, long-term economy | "Spawning units should be about spawning level 1 unit for quiet long term moves related to our economy", 2026-12-10 (areas.md) |
| G15 | Spawning | No units in crowded areas or leading nowhere; not too many level-1 units; a number of units that fits the map's size | "sometimes irrelevant units are spawned, often in crowded areas", 2026-12-04 (E141); "It seems we don't adapt on the size of the map for the number of units we train", 2026-12-05 ([E144](../journal/E144-unit-losses.md)) |
| G16 | Cuts | Label the cuts automatically from positions that are clearly winning or losing | "it can be automated based on positions that are clearly winning or losing", the conversation, 2026-12-10; the resulting choice, decisive teacher swings, is in [areas.md](areas.md) |
| G17 | Method | Be careful with conclusions; no bias in the position checks | standing instruction |
| G18 | Method | Understand first, then propose several variants, then build | "first trying to have a good understanding even from a theoretical point of view, then propose multiple variants and then implement it", 2026-12-05 (E144) |
| G19 | Opening | Toward the centre first, for the unit closest to it, throughout the opening; the opening spans game turns 1 to 5, before any contact, and each of its turns is judged for consistency with the plan, the areas of interest included | "The top priority for turn 1 is to go towards the center. Also opening is not just about turn 1"; "I would prefer to evaluate if a turn within an opening is consistent"; "From turn 1 to 5 instead, there should be no contact in this phase. However indirectly we should evaluate areas of interest here too", 2026-12-10 (gate 1 of the plan); "Towards the center first (for the closest unit) during the full opening", 2026-12-10 (after gate 1) |
| G20 | Cuts | A cut counts only if its effect on the opponent is decisive, not a small loss | "Its effect should also be decisive, otherwise we could cause a very small loss to the opponent and count it", 2026-12-10 (gate 1) |

## Mistake taxonomy

A model checking a proposal names each mistake by its kind, the guidelines it breaks, the cells involved and the computed fact it relies on. A claim without a fact is dropped.

| Id | Kind | Guidelines | Source of the kind |
| --- | --- | --- | --- |
| T1 | Expansion direction: away from the centre or the contested fronts, a large region left to the enemy, growth from the wrong unit | G1, G4, G9 | the owner's early-game study, 2026-11-27 (7 of 10 game notes) |
| T2 | A flank abandoned | G5 | the flank study, 2026-11-27 |
| T3 | A hole left in our land | G3 | pilot labels, 2026-12-10 |
| T4 | A free mine neglected, or a mine at the wrong time or on a weak spot | G2, G10, G11, G13 | pilot labels; E141, E142 |
| T5 | Gold kept with nothing to fear, or spent when defence needed it | G10, G12 | E142, E148 |
| T6 | Units that serve nothing: crowded, leading nowhere, more level-1 units than the land repays, too many for the map | G14, G15 | E141, E144 |
| T7 | Units that cross or chase the same goal | G4, G6 | E080 |
| T8 | A cut taken that the position allowed to prevent, or a cut missed | G16 | the owner's early-game study (6 of 10 game notes) |
| T9 | Exposure in a fight: units or links left where the enemy takes them | G16 | the owner's early-game study (3 of 10) |
| T10 | Towers far from the front | none yet | the owner's early-game study (2 of 10) |
| T0 | Other: a mistake none of the above describes, in one sentence | none | where new guidelines surface |

## Rules

Drafted 2026-12-10 and brought to the owner at gate 1 of the plan the same day: R1 to R7 approved as written, R8 dropped, R9 rewritten and R10 added from his answers. A rule is used to label positions only once approved.

| Id | From | Rule | Status |
| --- | --- | --- | --- |
| R1 | G2 | In the opening, a mine counts as 4 cells (its +4 income equals four cells'). Proposal B maximises cells plus 4 per mine at game turn 8, on condition that its distance to the middle front's centre at game turn 6 is at most one step more than proposal A's (the most cells). | approved 2026-12-10 |
| R2 | G3 | A hole is a group of neutral cells none of which has a neighbour that is neither ours nor void: only our land reaches it. Each hole cell at the horizon counts as not held and costs 1 more. | approved 2026-12-10 |
| R3 | G8 | A target cell's weight is 1 plus half its distance, in steps over non-void cells, from the side's active land at the start. The plain share is reported beside the weighted one. | approved 2026-12-10 |
| R4 | G5 | A flank is the cells with x − y ≤ −4 or ≥ 4 (the lanes of E080's flank study). A flank is held when the side has an active cell in it; opening proposal C adds 1 per flank held at game turn 8. | approved 2026-12-10 |
| R5 | G10, G12, G13 | The mine rule: within 3 turns, build on the free spot with the highest protection the side can afford, unless the teacher's 3-turn line has a cut of 8 or more cells against the side, or the opponent's gold plus income is at least the gold the side keeps after paying (E148's guard). A second mine on the same terms when the gold allows. | approved 2026-12-10 |
| R6 | G11 | A spot's protection is the gold the enemy needs to take its cell in one turn (the cut finder's cheapest chain to it). A spot within 2 steps of enemy land is still proposed when its protection is at least 30 gold. | approved 2026-12-10 |
| R7 | G14, G15, G12 | The spawn rule: a pocket is a group of at least 3 quiet free cells (no enemy cell or unit within 2 steps) that no unit of the side covers (a unit covers the free cells nearer to it than to the side's other units). One level-1 unit per pocket, trained at the tip facing it, when the pocket's cells repay 10 gold plus 1 a turn within 10 turns; at most as many as the gold left after keeping the opponent's gold plus income allows. | approved 2026-12-10 |
| R8 | G15 | ~~The side's level-1 units stay at most 1 per 12 non-void cells of the map.~~ R7's payback and gold reserve limit spawning instead. | dropped 2026-12-10 |
| R9 | G16, G20 | A cut is decisive when the teacher's swing (`swing_cut` or `opp_cut`) is beyond the 90th percentile of the bank's swings and moves at least 8 cells, and its effect stands after the teacher's 3-turn line: the opponent has lost at least a quarter of its income or of its active cells, or units worth at least 30 gold. The 3 turns let the opponent rejoin the cut cells; a cut undone by then does not count. | approved 2026-12-10 (the horizon of 3 turns chosen by the owner; the quarter and 30 gold proposed and not changed; both checked at calibration) |
| R10 | G2, G19 | Opening positions are taken at game turns 1 to 5, before any contact. Each is judged as a single turn: the proposals are moves for that turn alone, and the question is whether the turn is consistent with the opening plan. Throughout the opening, the side's unit closest to the centre heads toward it first (the centre: the non-void cells nearest the middle of the board, (5.5, 5.5), a definition to confirm at gate 2). The areas of interest (R3's weighted share of the target cells) are part of the score, indirectly. How R1's and R4's game turns 6 and 8 fit single turns from 1 to 5 is to settle in step 2 of the plan. | approved 2026-12-10 (the owner's rewording; the closest unit's rule added by him the same day) |

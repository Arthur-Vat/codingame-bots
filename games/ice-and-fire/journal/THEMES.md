# What the experiments taught, by theme

E001 to E218. Read a theme before proposing an idea. The index is [README.md](README.md). Updated when a campaign ends.

How to read the numbers:

- Elo is against the baseline named in the entry, with its 95% interval when the entry has one. A screening figure without an interval is a pointer, not a result.
- A result whose interval includes 0 is "not established".
- An SPRT stops early, and the best of many screened variants is partly luck. Both estimates lean high ([E037](E037-unit-moves.md), [E116](E116-weight-fit.md), [E199](E199-stack.md)).
- Controls (no change) have come out at +11.3 and −7.8 with intervals that left out 0 ([E101](E101-full-turn.md)).
- From late November to E157, evaluations played at only part of CodinGame's time ([E157](E157-exact-speed.md), [ADR 0070](../../../docs/adr/0070-ice-and-fire-frozen-calibration-workload.md)).
- Since `ice-and-fire-v047` a network scores the search's leaves ([E218](E218-learned-evaluation.md)). Every evaluation term below was measured on the hand-made evaluation.
- "Handoff" marks notes that are not in the journal: `HANDOFF.md` at `ecde27b32` (branch `claude/handoff`), measured on 2026-12-14/15 on `v042`, local, on unmerged code, with no SPRT or review.

## The releases that moved strength most

SPRT of +39.8 Elo or more, against the previous release (`v001` against the `bronze` bot).

| Release | What changed | SPRT Elo [95%] | Entry |
| --- | --- | --- | --- |
| v003 | An opening by rules, and a debt check | +299.8 [+212.9, +435.6] | [E003](E003-opening.md) |
| v001 | Lethal chains, HQ defence, cuts, banking | +196.5 [+137.4, +268.4] | [E001](E001-ladder.md) |
| v002 | A search over the whole turn (`plan`) | +126.4 [+83.8, +173.0] | [E002](E002-plan.md) |
| v008 | The opponent's own climbed plan among the replies | +78.5 [+47.2, +111.2] | [E019](E019-opponent-plan.md) |
| v006 | Restarted climbs, cuts of up to 5 trainings | +74.1 [+43.5, +106.0] | [E014](E014-search-restarts.md) |
| v029 | One action: a unit steps, and guards the cell it leaves | +71.9 [+46.6, +98.0] | [E070](E070-step-and-guard.md) |
| v026 | Idle units charged for their distance to land to take | +59.2 [+36.4, +82.6] | [E060](E060-idle-units.md) |
| v007 | Path costs on bitboards, 10 to 20 times faster | +57.7 [+31.5, +84.6] | [E015](E015-path-cost.md) |
| v047 | A learned network at the leaves | +57.0 [+32.0, +82.6] | [E218](E218-learned-evaluation.md) |
| v046 | A bundle: cut threat, longer cuts, a wider opponent model | +52.5 [+28.2, +77.3] | [E199](E199-stack.md) |
| v004 | Opening weights chosen on turn 1 | +51.9 [+27.1, +77.3] | [E004](E004-planned-opening.md) |
| v032 | Only reachable joints count in the shape term | +51.4 [+26.8, +76.5] | [E081](E081-reachable-joints.md) |
| v033 | Both flanks held early | +49.8 [+28.0, +72.1] | [E095](E095-both-flanks.md) |
| v023 | Spread units and a 9-turn opening | +44.5 [+22.1, +67.4] | [E055](E055-spread-and-horizon.md) |
| v005 | A solo opening over 7 turns | +44.1 [+21.4, +67.2] | [E010](E010-solo-opening.md) |
| v030 | Opening ranked by most land, then central cells | +43.7 [+21.7, +65.9] | [E073](E073-lexicographic-opening.md) |
| v010 | A cell the enemy can take counts 0.75 | +43.2 [+20.8, +65.8] | [E023](E023-safe-territory.md) |
| v028 | A tower wall on the frontier | +41.9 [+20.9, +63.2] | [E068](E068-tower-wall.md) |
| v009 | A level-2 unit counted at 5, not 20 | +39.8 [+18.6, +61.3] | [E020](E020-level-two-units.md) |

`v047` ranked 3rd of 105 in Legend, score 33.39, leader 38.20 ([E218](E218-learned-evaluation.md)).

## Opening and first turns

Held:

- Planning the opening: rules ([E003](E003-opening.md)), weights chosen per map ([E004](E004-planned-opening.md)), a solo plan ([E010](E010-solo-opening.md)), 9 turns and spread units ([E055](E055-spread-and-horizon.md)), most land then central cells ([E073](E073-lexicographic-opening.md)), both flanks ([E095](E095-both-flanks.md)).
- No mine in the opening, and land above income: +31.0 [+13.1, +49.1] ([E034](E034-expansion-opening.md)).
- A purchase horizon of 18: +19.7 [+6.9, +32.7] ([E056](E056-opening-spend-v023.md)). The peak is sharp: 17 did not gain and 19 lost.
- The search takes over at game turn 7: +32.7 [+14.8, +50.7] ([E067](E067-turn-seven.md)).
- With a network, the search plays from the first turn and the planned opening is gone: about +19 over a search from turn 2 (screened +83.2 against +63.8 over v049, [E221](E221-time-left-over.md)).
- Blue's opening ties picked per map by a greedy playout: +12.9 [+3.3, +22.4] ([E133](E133-tie-pick.md)). Mirroring them always was not established, −2.4 [−12.1, +7.3] ([E130](E130-hq-spot.md)).

Failed:

- Ending the opening earlier, or holding it past first contact ([E013](E013-opening-length.md)). Later, [E067](E067-turn-seven.md) handed turn 7 to the search and gained.
- Spending sooner by weighing gold less, or mines in the opening ([E046](E046-opening-spend.md), [E054](E054-opening-mines.md), [E056](E056-opening-spend-v023.md)). E046's reason: the gold kept pays for the first contact's trainings and towers; E054's: a mine costs land the opening cannot make up. In [E108](E108-opening-economy.md), forced trainings at turns 5 and 6 gave −12.6 [−21.4, −3.8]; no mine before turn 7 was not established, +1.7 [−4.3, +7.7].
- A racing opening reached the centre no sooner: it already goes as fast as its gold allows ([E086](E086-racing-opening.md), [early fights](../research/2026-11-26-early-fights-lessons.md)).
- Matching units to goals: up to −121.1 [−159.5, −85.3] in cut duels, the best variant not established, −20.9 [−53.8, +11.7]. The entry's reason: the objective misled, not the search ([E072](E072-frontier-assignment.md)).
- Fewer backyard gaps cost reach toward the front: `by2` −54.3 [−88.8, −20.8] ([E161](E161-backyard-opening.md)).
- Time on the first turn: the weight search saturates by 100 ms ([E005](E005-first-turn.md)).

Open: the turn-1 planner of front goals is not on `main`; only parts were tried ([E083](E083-race-and-hold.md)).

## Economy: mines, gold, unit levels

Held:

- Safe mines on a large territory: +11.4 [+2.3, +20.5] ([E033](E033-middle-game-mines.md)), more early in the middle game: +15.6 [+4.0, +27.3] ([E058](E058-early-mines.md)).
- Fewer level-1 units past five, and mines on the costliest spot: +16.5 [+5.8, +27.2] ([E141](E141-spawns-mines.md)). Mines near the front at full value: +12.6 [+3.0, +22.2] ([E142](E142-front-mines.md)).
- Lower charges for strong units: level 2 valued at 5 ([E020](E020-level-two-units.md)); level 3 charged one turn of upkeep, +7.6 [+2.1, +13.1] ([E036](E036-unit-upkeep.md)). Charging more upkeep lost again ([E050](E050-level3-upkeep.md)).
- Gold kept for a strike is near its best value against `v034`: 50% of it −10.2, 125% −11.5 ([E113](E113-invest.md), [E115](E115-strike-gold.md)).

Failed:

- Counting two or three turns of income: k2 −41.9, k3 −81.4 ([E135](E135-income-horizon.md)). The search then keeps less strike gold.
- A higher gold weight: not established at first, +10.4 [−4.3, +25.1] and +12.2 [−3.0, +27.4], level on fresh maps ([E180](E180-gold-value.md)). Keeping gold among near ties did not help either ([E181](E181-gold-tie.md)).
- Claiming mine spots by a value or a rule: level or lower across [E143](E143-spot-claim.md), [E146](E146-spot-exception.md), [E147](E147-spot-value.md), [E148](E148-home-spot.md). The search already builds a mine on about three spots in four that it takes.
- A bonus did not make the search build more mines, because spent gold lost both its material and its pressure value ([E111](E111-mid-game-mines.md)).

Small and unshipped: less gold counted when behind (see the last table).

## Territory, shape and units

Held:

- Cells the enemy can take count less ([E023](E023-safe-territory.md)), after its units' free steps: +15.0 [+4.1, +26.0] ([E037](E037-unit-moves.md)).
- No trainings on our own cells: +30.5 [+14.1, +47.0] ([E045](E045-own-cell-units.md)).
- Units that walk to free land ([E060](E060-idle-units.md)), and level-1 units charged when stuck: +15.2 [+4.0, +26.4] ([E121](E121-stuck-units.md)).
- Narrowing a term: joints counted only near the enemy ([E081](E081-reachable-joints.md)).
- Level-3 units at the front once 30 free cells are left: +23.9 [+10.5, +37.4] ([E163](E163-level-three-front.md)).

Failed:

- Terms for land not yet held lost: secure territory −100 to −235, the search stopping taking land ([E085](E085-secure-territory.md), [early fights](../research/2026-11-26-early-fights-lessons.md)); sealed land −25.2 to −60.5, the search closing safe pockets instead of fighting ([E094](E094-sealed-land.md)); far land, probably by pulling away from contact, not measured ([E123](E123-far-land.md)).
- Safety terms did not gain. Guarding necks lost growth ([E006](E006-necks.md)). A gold reserve was rejected at −15.9 [−32.7, +0.9], difference not established; the turns not spent growing let the enemy cut more often ([E007](E007-reserve.md)). Units at risk counted a danger the replies already weigh ([E039](E039-units-at-risk.md)). Charging for units cut off was at best −6.1 ([E144](E144-unit-losses.md)). Charging for units the worst reply kills: k100 −20.9 [−36.0, −5.8], k200 −95.3 [−111.0, −79.9]; lost units seem mostly the price of land ([E173](E173-reply-kills.md)).
- Imitating a top player by a rule: unit kinds keep 2 −175.5 ([E106](E106-type-climb.md)), purchases keep 4 −29.4 ([E109](E109-spending-table.md)).
- Moving rear units toward far land (terms, or a layer before the search) won nothing ([E096](E096-centre-approach.md), [E097](E097-sweeper.md)).
- Many small terms around first contact stayed in the noise ([E162](E162-front-holes.md), [E164](E164-level-three-walls.md), [E166](E166-units-at-risk.md), [E168](E168-capture-ready.md), [E169](E169-free-land.md), [E170](E170-turn-six.md), [E174](E174-cell-credit.md)).

## Cuts

Held:

- Longer cuts in the search itself ([E014](E014-search-restarts.md)).
- Crediting 25% of the cost of enemy units a plan removes: +16.6 [+5.1, +28.1] ([E145](E145-unit-credit.md)).
- The most cells one capture can cut off, for the side to act only: ct4i0 +10.9 [−3.1, +24.8] then +9.3 [−1.9, +20.5], not established alone ([E196](E196-cut-threat.md)). Counting the other side, or the cut units' cost, lost or did nothing.
- Root cuts up to (8, 12) and replies' cuts 2 cells longer, with more climbs: `cl56rc8rx2` +20.0 [+8.1, +32.0] ([E198](E198-long-cuts.md)). Both ship inside `v046`.

Failed:

- Earlier cut terms lost in screening: cut-off threats, `cuts` (−35.7, 37% slower), best cut (−20.0, 20% slower) ([E038](E038-cut-off-threats.md), [E090](E090-cut-threats.md), [E092](E092-best-cut.md)). [E090](E090-cut-threats.md) said the idea was not refuted, its cost being in the way; [E092](E092-best-cut.md) found speed only part of the loss, and the threat family "exhausted at this weight".
- Heavier threat weights did not gain ([E091](E091-threat-margin.md), [E093](E093-cell-importance.md), [E059](E059-early-exposure.md)). Safe salients: every variant scored below `v046`, four clearly, from −13.9 [−26.8, −1.0] to −3.0 [−16.0, +10.0], on top of terms that already see them ([E203](E203-safe-salients.md)).
- A cut threat of 3 or 6 quarters rather than 4: no difference established (+30.6 [+20.3, +40.9] and +34.3 [+24.2, +44.4] against `km25`'s +38.3 on the same maps), so 4 stays ([E217](E217-cut-threat-weight.md)).

## Lethal chains and HQ defence

Held:

- A standing threat on the enemy HQ: +20.3 [+6.6, +34.0] ([E042](E042-hq-pressure.md)), with units' moves counted: +29.9 [+14.2, +45.6] ([E043](E043-moving-margin.md)).
- A reachable HQ counted as won: w1k +5.9 in screening, shipped in a bundle ([E185](E185-win-first.md)).

Failed:

- Discounting far HQ threats ([E021](E021-discounted-pressure.md)).
- A strike reserve: level on `v028` and 4th of 88 on CodinGame against v028's 5th ([E069](E069-strike-reserve.md)), weaker on `v029`, −13.5 [−24.8, −2.2] ([E071](E071-reserve-on-v029.md)).
- A charge for chains two turns away: every variant lost, p100 −55.6 [−64.3, −47.0] ([E184](E184-threat-horizon.md)).
- Wins through a tower that the static price misses: −5.4 [−11.2, +0.3], not established ([E194](E194-tower-wins.md)).

## Towers

Held:

- Towers only where they guard: +24.9 [+8.8, +41.2] ([E026](E026-guarding-towers.md)).
- Towers where the remembered replies enter: +31.4 [+14.4, +48.5] ([E044](E044-blockers.md)).
- The wall ([E068](E068-tower-wall.md)), step and guard ([E070](E070-step-and-guard.md)), towers left by units that fall back: +11.7 [+3.4, +20.1] ([E076](E076-fall-back.md)).

Failed: changing what a tower is worth or where it may go, on the same evaluation:

- Static value removed −46.3 [−67.1, −25.8] ([E021](E021-discounted-pressure.md)). A cap ([E024](E024-tower-cap.md)).
- Fewer or moved towers: idle towers counted less −17.8 to −52.5 ([E136](E136-idle-towers.md)), bans near our HQ ([E110](E110-hq-towers.md)), and level or lower in [E075](E075-towers-in-time.md), [E112](E112-threat-towers.md), [E137](E137-front-towers.md), [E138](E138-wall-own-cell.md), [E139](E139-structural-towers.md).
- A weaker wall: `tw1` −45.4 [−77.4, −14.2] ([E163](E163-level-three-front.md)).
- Tower weight 40 to 81: no visible difference ([E171](E171-early-towers.md)).

Protected cells: inconclusive alone, rejected with a guard zone at −7.4 [−19.8, +4.9] ([E129](E129-protected-cells.md)).

## The opponent's model and replies

Held:

- The opponent's own climb ([E019](E019-opponent-plan.md)); each plan against its own replies, +33.3 [+14.0, +52.8] ([E027](E027-own-replies.md)).
- The worst reply decides. A blend with "the opponent passes" lost 42 Elo at half ([E063](E063-reply-blend.md)).
- A lazier opponent costs a lot: −73.5 [−102.7, −45.2] ([E103](E103-reply-reuse.md)). The replies of unplayed plans are needed too ([E030](E030-skip-replies.md), [E200](E200-weak-plans.md)).
- In `v046`: two reply climbs, longer and macro cuts, a half count of killable movers, a memory of 12 kept by relative damage, killer reply first ([E204](E204-killable-movers.md) to [E208](E208-reply-breadth.md), [E211](E211-v045-stack.md), [E215](E215-killer-first.md)). `rko2` scored +40.6 [+30.1, +51.1] then +35.7 [+25.4, +46.1] against `v045` ([E211](E211-v045-stack.md)). Each part's own share is small or not established.

Failed:

- Harder or wider replies did not gain: [E040](E040-long-chain-replies.md), [E064](E064-wider-cuts.md), [E087](E087-move-cuts.md), [E104](E104-stronger-reply.md), [E125](E125-all-in-walls.md), [E131](E131-level-three-cuts.md), [E167](E167-reply-cuts.md). E131's −12.8 to −21.3 are differences from its screening's control, without intervals; against `v037` its variants scored +3.3 to −5.2, all intervals including 0.
- The reasons differ. [E064](E064-wider-cuts.md), [E125](E125-all-in-walls.md) and [E131](E131-level-three-cuts.md): an added threat makes play cautious, and pays only if likely and rare. [E040](E040-long-chain-replies.md): the optimism does not come from too few tries. [E104](E104-stronger-reply.md): climbing harder on our own measure does not come closer to a real opponent. [E167](E167-reply-cuts.md): the replies modelled are not what holds the bot back.
- A restricted opponent hides real attacks ([E105](E105-frugal-opponent.md)).
- Gains of opponent-model changes did not carry from a bot of the same kind to another: the second climb led by about +20 against `v046`, and gained nothing against `v045` ([E207](E207-reply-climbs.md), [E209](E209-transfer.md)). Screen such changes against a different bot.

## Search shape: climbs, tries, memory, order

Held:

- Restarts ([E014](E014-search-restarts.md)); climbs forced to start with each untried action, +14.4 [+3.4, +25.4] ([E029](E029-forced-starts.md)).
- Near ties (within 15 points) ranked by the mean of their replies: +19.6 [+6.1, +33.1] ([E152](E152-near-ties.md)). A random pick among them lost −72.4, so the mean carries information ([E153](E153-tie-source.md)).

Failed or level:

- Using spare time with more climbs, second looks or restarts, on `v034`: not established, −0.6 [−8.5, +7.2] ([E101](E101-full-turn.md)). More action groups ([E102](E102-action-groups.md)).
- Other starts: spending splits −22.6 to −47.2 ([E127](E127-search-exploration.md)), repair against the worst reply ([E128](E128-repair.md)), matched turns ([E107](E107-matched-turns.md)), warm start from last turn: +13.0 did not hold ([E177](E177-warm-start.md)).
- Other tie-breaks ([E154](E154-soft-worst.md)), wider tie or third deep candidate ([E214](E214-search-ends.md)).
- Pruning far trainings or offers by our own measure was level; by another player's habits it lost ([E101](E101-full-turn.md), [E106](E106-type-climb.md)).

Note: `MAX_CLIMBS` was level on `v034` ([E101](E101-full-turn.md)) and gained on `v045`: `cl56` +13.9 [+4.8, +23.0] ([E197](E197-approx-speed.md)).

## Depth and looking ahead

Held:

- Depth buys far more than width at the same evaluation: against `v034`, a whole turn of ours after each reply +92.9 [+77.0, +109.2], 44 times wider search +16.5 [+0.8, +32.3], too slow to play ([E118](E118-deep-teacher.md)).
- A lean version in the time left unused: +29.4 [+13.2, +45.7], shipped with new weights ([E120](E120-free-depth.md)).

Failed:

- A follow-up of ours that does not defend: level or worse ([E018](E018-two-turn-look.md), [E065](E065-two-turn-check.md)).
- Paying for depth with the climbs' time: [E119](E119-lean-depth.md), [E150](E150-guaranteed-depth.md) (−11.5, −17.6), [E151](E151-close-calls.md), [E178](E178-phase-lean.md).
- Other depth at contact turns ([E159](E159-contact-depth.md)).

Headroom: the deep step in every turn +53.0 [+37.9, +68.2] against `v044`; in turns 5 to 15 alone +41.0 [+26.4, +55.8] ([E175](E175-phase-headroom.md)). `v047`'s network aims at this ([E218](E218-learned-evaluation.md)).

Handoff (200 pairs, time not bounded): a rollout of both sides' searches at game turns 7 to 10 scored +92.5 [+61.6, +124.8] (6 plans, 5 plies, 400 tries, ~300 ms) and +161.9 [+127.4, +199.7] (10 plans, 1,500 tries, ~1,200 ms); its control −15.6 [−40.0, +8.6]. One ply only +1.7. Cheap rollouts scored below, without intervals (opening rules −63.2, greedy −43.7, climbs −27.9). Gain over `v042` against other opponents, without intervals: against v036 +86, v033 +55, v030 +5 and +71. It needs about 10x the turn's time.

## Time and speed

Held:

- Speed with the same answers: [E015](E015-path-cost.md); [E028](E028-faster-search.md) +12.2 [+2.5, +21.9]; [E100](E100-exact-speedups.md) +32.7 [+15.7, +49.7]; [E124](E124-faster-search.md) +8.2 [+2.1, +14.3] and [E126](E126-faster-again.md) +10.9 [+2.2, +19.5]; [E157](E157-exact-speed.md) +8.4 [+1.8, +15.0].
- Value of time (the entries differ by version). On `v042`: twice the time and caps +37.9 [+26.9, +49.0], four times +55.6 [+44.2, +67.1], half −62.3 [−73.4, −51.4] ([E156](E156-time-value.md)). On `v034`, three times gave +17.6 [+7.3, +27.9] and ten times +23.3 [+12.4, +34.1] ([E117](E117-teacher-time.md)). E156 gives E120's deep step as the likely reason, which its games do not show.
- A 4 ms margin before the limit shipped with E124 ([E122](E122-budget.md)). That it cuts CodinGame timeouts is not shown: `v037` timed out 11 times to `v036`'s 3 in SPRT games ([E124](E124-faster-search.md)).

Failed or small:

- More of the turn (no climb cap, 48 ms): not established, −0.4 [−8.8, +8.0] in the SPRT at runner speed, +17.4 [+3.6, +31.2] screened at CodinGame's ([E031](E031-full-budget.md)).
- [E182](E182-faster-eval.md) +3.5 [−3.8, +10.7], not established, shipped in a bundle. [E191](E191-faster-core.md): the profile is flat; more speed needs a change of method.
- Handoff (200 pairs): exact caches not established, −17.4 [−43.9, +8.9]; lazy passes only −101.8 [−133.0, −72.2] for our climbs and not established for the opponent's, +8.7 [−18.3, +35.8]; scoring far tries without the replies not established, −12.2 [−41.0, +16.5]; far units in a second pass not established, −31.4 [−63.2, +0.0]. Patching unchanged evaluation parts has a ceiling of 1.64x, about 1.3x expected; not built.

## The learned evaluation and fitted weights

| Try | Result | Entry |
| --- | --- | --- |
| Logistic fit on self-play outcomes, `v007` | weaker in screening | [E017](E017-fitted-weights.md) |
| A quarter of the way to a joint fit, `v034` | +7.9 [+1.8, +14.0]; the fit from CodinGame games −74.5 | [E116](E116-weight-fit.md) |
| Fit on turns 7 to 12 only | −4.5, −9.3, −24.3 (control +12.7) | [E132](E132-early-weights.md) |
| Fit again on `v038`'s games | level or below | [E134](E134-weight-fit-2.md) |
| Fit to the deep teacher's values (teacher +84.1 [+68.0, +100.6]) | −11.9, −11.9, −23.9; ranking fit not screened | [E155](E155-teacher-fit.md) |
| Small network on the 13 terms, offline | 0.623 of pairs ranked as the teacher against 0.605; not built | [E183](E183-eval-network.md) |
| Network on the board, fitted on search scores | +57.0 [+32.0, +82.6] | [E218](E218-learned-evaluation.md) |
| A network taught by the mean of two, alone, over `v050` | +55.7 [+41.1, +70.5]; a wider one that learned alone +13.2 [−1.8, +28.3] | [E222](E222-own-games.md) |
| Three networks with the others asked only when the first is not sure, over `v050` | +83.1 [+74.3, +92.0] | [E222](E222-own-games.md) |

From the entries:

- A better predictor of who wins is not a better guide for moves ([E017](E017-fitted-weights.md), [E132](E132-early-weights.md)).
- The hand terms do not hold what the teacher knows ([E183](E183-eval-network.md)).
- For the network, the target (search score, not game result) mattered most, then the number of positions: on results alone −322.7, final fit +44.5 [+21.2, +68.3] at equal tries. It gained more with more tries: +67.4 [+48.8, +86.5] at 1,000 ([E218](E218-learned-evaluation.md)).

## Tuning methods

Screening designs:

- Worked: around `v044`, ten factors moved ([E190](E190-internals-design.md)) and the opening's low corner ([E188](E188-opening-design.md)); stacked in [E189](E189-stack.md): +28.5 [+11.7, +45.5].
- Did not carry: weights ([E186](E186-weight-design.md)), search limits ([E187](E187-knob-design.md)), [E192](E192-loi-design.md), [E210](E210-weight-design.md) then [E212](E212-material-step.md) (every step below its control). Factors interact.
- Balance matters more than level: 30 runs moving weights by a quarter averaged −66 ([E195](E195-phase-design.md)).

Noise and method:

- Screening error: about ±12 at 800 pairs ([E062](E062-later-mine.md)); about ±15 whatever the pairs ([E101](E101-full-turn.md)); 10 to 15 ([E102](E102-action-groups.md)).
- Confirm a first leader on fresh maps; many did not repeat ([E177](E177-warm-start.md), [E180](E180-gold-value.md), [E193](E193-opening-step.md), [E216](E216-confirmation.md)).
- A local look of 150 pairs misled ([E033](E033-middle-game-mines.md)). Duels cut at turn 12 did not track full games ([E077](E077-strategic-turn.md)).
- The teacher's value of one turn is not a stand-in for games when weights change ([E155](E155-teacher-fit.md)).
- Screen against a bot unlike the candidate ([E209](E209-transfer.md)).
- Stacks can lose a part: `u75` +9.6 twice alone, then `tu` −23.1 against `t` +9.6 in the stack ([E172](E172-unit-value.md), [E189](E189-stack.md)).

## Findings from CodinGame games

- In `v004`'s games the decision came later than the opening, by a cut through a neck in the early middle game; a score at the opening's end cannot see it ([E005](E005-first-turn.md)).
- `v032` against `zasmu` was behind from the opening, in won and lost games alike ([E085](E085-secure-territory.md)). Over all its opponents, its search foresaw the large removals of turns 9 to 12, and more time played the same plan in 84% of the plies of turns 7 to 12 ([E084](E084-cut-threat.md)).
- The [meta-analysis](../research/codingame/2026-11-28-meta-analysis.md): copying a top player works better as a value than as a rule. Mines ([E033](E033-middle-game-mines.md)), idle units ([E060](E060-idle-units.md)) and the wall ([E068](E068-tower-wall.md)) won as values; one copied rule won too, no trainings on our own cells ([E045](E045-own-cell-units.md)).
- By kind of action our units already play much as zasmu's: its three likeliest kinds hold 87.7% of ours ([E106](E106-type-climb.md)).
- `v037`'s 52 ranking losses: the material lead had turned for good a median 4 turns before the decisive moment (a large cut or an HQ threat) ([lost games](../research/codingame/2026-11-30-lost-games.md)). For the losses at first contact and the collapses, no single change of the model or weights fixes the cause, and no setup signal was both rare and likely ([first contact](../research/codingame/2026-11-30-first-contact-and-collapses.md)).
- Ranks: `v046` 2nd of 104, score 34.32 (leader 37.70) ([E199](E199-stack.md)); `v047` 3rd of 105 ([E218](E218-learned-evaluation.md)).

## Never tried or left open

### Named as a next step, not taken up

Up to E222; "no entry" means none was found.

1. A network taught by the mean of several others is worth two that learned alone ([E222](E222-own-games.md)); taught by better teachers, or trained longer: not settled. The opponent's actions that are rarely chosen tried last: +5.6 [-8.7, +19.8] and +9.7 [-4.3, +23.8] on one machine, not settled either.
2. Around the network, 32 search settings ([E220](E220-network-from-the-start.md)) then those of the deep step, the memory and the time left over ([E221](E221-time-left-over.md)) were measured at once in games that draw them all: the near ones look spent.
3. The ranking fit to the teacher: never screened ([E155](E155-teacher-fit.md)).
4. Speed by another method: an evaluation that floods less, or fewer positions searched ([E191](E191-faster-core.md)). The second half is partly taken up: fewer macro cuts in a climb lost ([E197](E197-approx-speed.md)), skipping replies did not gain ([E200](E200-weak-plans.md)), a better order of replies shipped, 7.0% fewer instructions ([E215](E215-killer-first.md)). No entry for flooding less in the hand-made evaluation.
5. A better guess of which cut the opponent will choose ([E064](E064-wider-cuts.md)). Tried since as tie-breaks: a soft worst case and the climb's weight ([E154](E154-soft-worst.md): +3.2 [−5.0, +11.4] and +0.4 [−7.6, +8.5]), and another opponent style ([E208](E208-reply-breadth.md), level with its base in [E209](E209-transfer.md)). Weights for every kind of reply, fitted offline, were judged not stable enough and not screened ([veto study](../research/codingame/2026-12-14-veto-and-reply-weights.md)).
6. Whether a tower stands when the enemy can pay a level 3 two or three turns ahead ([E137](E137-front-towers.md)). The next-turn form was tried and lost: the wall counted only out of the enemy's reach, −45.4 [−77.4, −14.2]; in reach at half, not established, −27.9 [−58.2, +2.0] ([E163](E163-level-three-front.md)). What a tower protects was tried as a term before ([E129](E129-protected-cells.md)).
7. Towers away from the front were tried broadly ([E102](E102-action-groups.md)): on every border cell lost, −28.9 [−38.7, −19.3]; wall towers were not established, +7.6 [−0.5, +15.7] then −4.8 [−10.7, +1.2]. Only narrower ways of offering the top players' towers remain open.
8. From the [dynamic depth study](../research/codingame/2026-12-13-dynamic-depth.md): cutoffs in the deep step; a last check of the best plans against every reply found; seeding the memory with the replies to passing. No entry tests them. Its offline yardstick (a teacher scoring choices) was built as [E155](E155-teacher-fit.md)'s gate, which missed losses that games showed.
9. The strategic turn `t2bs`: screen on two new seeds, then SPRT ([E077](E077-strategic-turn.md), parked).
10. A 56 ms hard limit by the bot's clock, planned as E032 and never run ([E031](E031-full-budget.md)).
11. A smaller-step design (5 to 10%) on the weights of turns 5 to 15 ([E195](E195-phase-design.md)); its gain would probably be small.
12. A cell's opening value used in the opening's choice of where units go, not in the search: "if it helps at all" ([E094](E094-sealed-land.md)).
13. Do not force a first action again when its plan already taught the memory: "a behaviour change to screen" ([E029](E029-forced-starts.md)).
14. The threat's decay over later incomes (0.6 a turn) ([E023](E023-safe-territory.md)); NRPA for the opening ([E004](E004-planned-opening.md)).

### Dropped on weak evidence

Weak: the interval includes more than +10, few pairs, or a much changed base.

| Idea | Numbers | Base | Entry |
| --- | --- | --- | --- |
| Search rollout at turns 7 to 10 (handoff) | +92.5 [+61.6, +124.8], 200 pairs, time unbounded | v042 | handoff |
| More of the turn | +17.4 [+3.6, +31.2] screened; SPRT −0.4 [−8.8, +8.0] | v014 | [E031](E031-full-budget.md) |
| Strategic turn `t2bs` | +14.8 [+1.0, +28.6], one seed; −3.9 cut at turn 12 | v031 | [E077](E077-strategic-turn.md) |
| Goal cells that move with the front | +4.3 [−17.3, +26.0] alone; with the centre pull −42.8 [−66.1, −19.8], 400 pairs | v032 | [E083](E083-race-and-hold.md) |
| Centre pull and kept gold | +10.4 [−2.0, +22.9], 1,200 pairs | v032 | [E088](E088-leaners.md) |
| Front holes, `h3` | +10.4 [−20.8, +41.8] and +12.2 [−17.3, +41.8], 200 pairs; `h4` +6.3 [−3.9, +16.5] on GitHub | v043 | [E162](E162-front-holes.md) |
| Level 3s through walls, `w2b` | +8.7 [−15.6, +33.1] and −15.6 [−36.4, +5.0], 200 pairs | v044 | [E164](E164-level-three-walls.md) |
| 12 reply cuts | +8.7 [−3.8, +21.2], 800 pairs; 6 cuts below, not established | v044 | [E167](E167-reply-cuts.md) |
| Unit weight 75 | +9.6 [−1.0, +20.1], 1,600 pairs; lost in the stack | v044 | [E172](E172-unit-value.md) |
| Later early mine, `r10` | about +7 over 4,000 pairs; each round not established | v026 | [E062](E062-later-mine.md) |
| Soft worst case for ties | +3.2 [−5.0, +11.4] | v042 | [E154](E154-soft-worst.md) |
| Nearest mine spot valued, `n10` | +5.2 [−3.7, +14.1], control −0.9 | v041 | [E147](E147-spot-value.md) |
| Less gold when behind (below +10, never shipped) | +6.0 [+2.0, +9.9], 8,000 pairs | v022 | [E049](E049-behind-gold.md) |
| Protected cells (below +10, never shipped) | +5.4 [+0.9, +9.9], 8,000 pairs | v032 | [E129](E129-protected-cells.md) |

Some ideas lost or were level once, then shipped inside a bundle: a cut term ([E090](E090-cut-threats.md), then [E196](E196-cut-threat.md)); longer cuts ([E016](E016-deeper-cuts.md), then [E198](E198-long-cuts.md)); more climbs ([E101](E101-full-turn.md), then [E197](E197-approx-speed.md)); a second reply climb ([E104](E104-stronger-reply.md), then [E207](E207-reply-climbs.md)). Their own share of the later gain is not established.

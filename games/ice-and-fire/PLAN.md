# A Code of Ice and Fire: plan, version 1 (2026-12-10)

The plan in phases that the project audit of 2026-12-09 proposed and the owner approved on 2026-12-10, combined with the research on related games ([research/related-games.md](research/related-games.md)). It is ordered by what each step needs, not by dates: a phase ends when its checks are done, each bet is judged at its gates, never by a single screening, and the plan is reviewed with the owner at each gate or phase end. A new version of this file is approved by the owner.

**Goal:** the gap to zasmu on CodinGame (6.0 points at the audit) and the win rate against the five highest-ranked players, from repeated ranking runs. **Target:** open (the audit's decision 2, the owner's to set).

**Proxy:** the SPRT against the latest release, plus the gauntlet of older releases (v032, v035, v038) and the [area bank](capabilities/areas.md).

## Decisions taken (2026-12-10)

By form, in the conversation:

- **Bets:** "A, plus C study (Recommended)". Bet A in two gated steps; the C study measures only; B (a faster core) is dropped as a bet, and speed work comes only if A needs it.
- **Phase 1 starts with** "Area bank first (Recommended)", its areas, judges and rules as in [capabilities/areas.md](capabilities/areas.md).
- **The audit's decisions 1, 4, 5, 6 and 7:** "Accept recommended":
  1. progress is measured by the gauntlet of older releases for every candidate, plus three or four ranking runs of every release read against the top five;
  2. the tweak track is capped at 40% of screening time, two rounds a tweak, and themes are retired after three drops;
  3. routine approvals become standing approvals inside the plan, with one digest per round (a decision record amending ADR 0023 comes first);
  4. evaluation settings: an A/A test, 4-shard screenings and map-paired controls now, ADR 0062 revised, SPRT bounds of [0, 5] only after decision 1 is in place;
  5. cleanup: switched-off experiments moved off main, Ultimate Tic-Tac-Toe's nightly league paused.
- **Open:** decision 2, the target.

## Phase 1: foundations (no bot change)

| Step | What | Done when |
| --- | --- | --- |
| Research | The game's own sources and related games | Done: [research/related-games.md](research/related-games.md) (#474) |
| Area bank | Positions by area, labelled by the deep teacher and the opening oracle ([specification](capabilities/areas.md)) | Drawn, frozen, and the latest two releases scored |
| Yardstick | The gauntlet of older releases; practice opponents of fixed styles (economy only, aggressive, bank and strike); three or four ranking runs per release read against the top five | Every candidate is played against it, and the first release's runs are recorded |
| Evaluation settings | An exact A/A test of the arena; the parallel SPRT's blocks sized by each runner's measured speed if the logs show a slow runner; 4-shard screenings with map-paired controls | A/A recorded; screenings report map-paired controls |
| Workflow | Decision record for standing approvals; the gate before screening; one digest per round; one weekly journal pull request | Merged |
| Cleanup | `LESSONS.md`; switched-off experiments off main; the stale WORKFLOW line; Ultimate Tic-Tac-Toe's nightly league paused | Merged |

## Phase 2: the bets

| Bet | Evidence | Stages and gates | Rough cost | Stop rule |
| --- | --- | --- | --- | --- |
| **A**, an evaluation that ranks plans as the deep teacher does | Width saturated; depth with the same evaluation +71 to +93 (E118); the evaluation blind at turns 7–9; fits to game outcomes failed (E017), which fitting to a search avoids; NNUE's history in chess (research note) | **Step 1:** refit today's 17 weights with a ranking loss on the teacher's choices. Gate: the teacher's regret on the bank's held-out part falls by 30% or more. **Step 2:** a small model packed in the bot, at most about 20,000 weights. Gate: held-out regret below step 1's, within the bot's time. A step that passes its gate goes through the area bank's report and the side-effect report, then a screening and the SPRT | Step 1 about a day of labels and a week of work; step 2 two to four weeks | Below 15% at step 1's gate, A stops and the review decides what its labels serve |
| **C study**, macro decisions (measurement only) | Most top post-mortems of 2019 describe a form of it; fixed forms close to ones that lost on our bot (E007, E113, E115); the research note's state-aware forms | On the C set of the area bank: does a different macro choice (bank, spend, strike), searched by the teacher, score better than the release's plan? Gate: better in 20% or more of the positions | A few days | Below the gate, C is not proposed; above it, the review decides whether C becomes the next bet |

**A's data rule.** Positions where the evaluation changes much over one turn teach a fit badly; chess's NNUE keeps quiet positions. That rule does not carry over: from game turn 5 or 6 nearly every position has a cut open to one side (the owner, 2026-12-10). A uses one of two forms, chosen on the bank at step 1, both untested: **resolve** (train on the state at the end of our turn after the opponent's reply, rather than on the position) or **filter by size** (leave out positions where a one-turn search moves the evaluation by more than a margin set on the bank).

**Weight refits are a retired theme** (one gain, E116; three losses, E017, E132, E134). A is a new mechanism for it: labels from a deeper search, a ranking loss on sibling plans, and a held-out gate before any screening.

## Tweaks

At most 40% of screening time, two screening rounds each. Retired themes (three drops or more): mine spots, towers, gold and pressure weights, the reply model, and weight refits other than A. A new try on a retired theme needs a new mechanism and a written diagnosis.

## Review at each gate or phase end

Each bet continues, changes or stops; the goal is read against the target (once set); `LESSONS.md` is pruned; the next bets are chosen. If A fails its gate and the win rate against the top five has not moved, the review reconsiders the approach, including the zasmu proxy, SPSA and C.

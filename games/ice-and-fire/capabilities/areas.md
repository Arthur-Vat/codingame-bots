# The area bank: a specification

The bank of positions by area of play that phase 1 of the [plan](../PLAN.md) builds. The owner chose to build it first (2026-12-10, "Area bank first (Recommended)") and chose its areas, judges and rules in the conversation of that day (forms quoted below). It scores each release area by area, gives bet A its labels and its held-out gate, and gives the C study its banking positions. This is the specification; the tools that sample and label the positions come in later pull requests, and the bank itself is frozen once drawn (a new draw is a new file, as the [capability suite](README.md) is).

## How the labels are made (2026-12-10)

The owner found labelling position by position too slow and asked for a pipeline (2026-12-10): generators propose labels from his written [guidelines](guidelines.md) (the opening planner with mines, E080's planning applied from a position for free territory, rules for mines and spawning, the teacher's 3-turn line as a control, and a model's pick from a menu of simulated options); three Haiku models and a Sonnet reviewer check each proposal blind, reading a position file and the [primer](primer.md); the owner picks among the proposals in one round, which calibrates the tools, then sees only flagged positions and a 10% audit. Easy positions, from games against weaker opponents, are a separate floor scored apart. The steps, thresholds and gates are in the plan [Area bank: detailed plan](https://claude.ai/artifact/3NC666MwNQb4dpKNfaP8nJ) (Claude Docs). Where this section and the sections below differ, this one holds: the owner's review of single key moves ("The owner's review") is replaced by picks among proposals. At gate 1 (2026-12-10) the owner approved the rules R1 to R7, dropped R8, and reshaped two: a cut counts only if its effect is decisive (R9), and the opening is single turns at game turns 1 to 5, before any contact, judged for consistency with the plan (R10); the opening rows of the table below, turns 1–4 judged from game turn 1, give way to R10 in step 2 of the plan, which also settles the overlap with free territory at turn 5. He also chose that accepted picks feed a catalogue of mistakes by kind (T0–T10) once the panel is calibrated ("Yes, after calibration").

## Why

A screening or an SPRT gives one number for the whole game. The audit (2026-12-09) found behaviour that appeared without gain (E103, E135, E148) and gains whose source was not known. The bank says, release by release, where the play gets better or worse, judged against a stronger search than the bot's own (E118's deep teacher, +70.9 to +92.9 Elo over today's search at the same evaluation, [E118](../journal/E118-deep-teacher.md)), or against the exact early game of one side ([the opening oracle](../research/codingame/2026-11-19-optimal-early-plans.md)).

## Where the positions come from

- **Games:** the CodinGame games of the data branch `claude/codingame-games` that our engine replays as CodinGame did, between our releases and the five players ranked highest when the bank is drawn. The five names, the data branch's commit and the draw's seed are written in the bank's header.
- **Both seats** ("Both seats (Recommended)"): positions where our release moved and positions where the top player moved. Each area reports the two apart, and together.
- **The side to judge** is the side to move in the position, whoever plays it. "We" in an area's name means that side.
- **At most two positions per game and area**, drawn at random with the seed, so that a few long games do not fill an area.
- **Held-out split, by game:** a game's positions all fall on one side. One game in three, chosen by a hash of its game id fixed before any label exists, is held out. Bet A fits on the rest and is gated on the held-out part; nothing is tuned on it.

## The areas

Each area draws its own positions from those that meet its rule, so a position may belong to several areas (a cut at turn 9 is also a free-territory position, say); the report counts it in each, and the bank's total counts it once. Areas taken in an order, each from the positions left by those above, would leave the narrow areas nearly empty: free territory alone takes most positions of turns 5 to 12. The turn ranges are game turns (each side plays once in a game turn).

| Area | Turns | Selection rule | Judge | Measures | Size |
| --- | --- | --- | --- | --- | ---: |
| Opening race | 1–4 | Game turn 1 of each seat (the opening is planned on turn 1 and plays until turn 6) | Opening oracle | Cells short of the oracle's most at turns 6, 7 and 8; middle cells short of the oracle's most at those cells | 100 |
| Free territory | 5–12 | The side to move has a neutral cell next to its active land | The owner's painted region (pilot), then the deep teacher's 3-turn line | The weighted share of the owner's target cells that the side holds (active) after its 3rd turn, each cell weighted by its distance from the side's active land at the start (a cell 4 steps away counts 4 times one next to it); the plain share is reported beside it | 200 |
| First contact | contact ±2 | The game turns from 2 before to 2 after the first contact (below) | Deep teacher | Regret; cells and units' value lost over the next 3 turns, against the teacher's plan | 150 |
| Cuts we suffer | any | The opponent's next turn in the game removes 8 or more of the side's cells from its active land, and the cut is decisive (below) | Deep teacher, no review | Whether the release's answer leaves a cut of 8 or more open to the opponent where the teacher's closes it; regret | 150 |
| Cuts we miss | any | The teacher's chosen plan removes 6 or more of the opponent's active cells, and the cut is decisive (below) | Deep teacher, no review | Whether the release's plan makes a cut of 6 or more; regret | 150 |
| Mines and income | 5 on | The side's gold pays a mine (15 gold, [RULES.md](../RULES.md)) and a free mine spot lies on its active land | The owner's spots (pilot), then the deep teacher's 3-turn line | Whether the release's 3 turns build a mine on a target spot, unless a hard cut (8 or more cells) falls on the side within them | 150 |
| Spawning units | 5–20 | Level-1 units trained for quiet, long-term economy moves. The side's gold pays a level-1 training; at least 3 quiet frontier cells (neutral, next to its active land, with no enemy cell or enemy unit within Manhattan distance 2); no cut of 8 or more falls on either side in the teacher's 3-turn line | The owner's zone and count of level-1 units (pilot), then the deep teacher's quiet level-1 trainings over its 3-turn line (level 1, on a cell that is not the enemy's and has no enemy cell or unit within distance 2) | Quiet level-1 units trained over 3 turns, and the share of them inside the target zone | 150 |

The selection rules in detail:

- **First contact** is the first game turn at whose start a cell of one side's land is next to (orthogonally) a cell of the other side's land. The positions are that turn's and the two before and after it, both seats.
- **Cuts we suffer**, the large cut of the review of losses of 2026-12-03 ("8 cells or more (Recommended)"): the size is the number of the side's cells that the opponent's next turn takes or makes inactive. The existing cut banks of [2026-12-03](../research/2026-12-03-losses-to-older-releases/) seed this area; they are filtered to the same rule.
- **Cuts we miss** is selected on the teacher alone, whatever the game's player did, so that the area holds no more of a release's own mistakes than of its good answers. It needs a scan by the teacher of candidate positions, those where a cut of 6 or more is open to the side to move (the cut finder of [`tactics/src/cut.rs`](../tactics/src/cut.rs)), before the draw.
- **Mines and income** includes claiming a free mine spot ("Mines and income (Recommended)"). The turn range starts at 5 because the opening builds no mines.
- **Free territory**, the owner's area ("making sure we grab free territory", turns 5–12 by the owner's answer "I would say turn 5-12"): turns 5 and 6 are judged by the oracle only while the two territories do not touch, since the oracle plays one side alone.
- **Opening race** takes turns 1–4 so that it does not overlap free territory (the owner chose turns 5–12 for that area).

### A selection bias to keep in mind

"Cuts we suffer" and "first contact" select positions by what happened next in the game, so they hold the playing release's failures more than its successes. A later release scored on them gains from regression to the mean. The bank is therefore read **between releases scored on the same positions**, never as an absolute rate ("we now avoid 40% of these cuts" is not a finding). The positions where the top player moved, and those where our release moved but did not fail, temper it; each area reports its counts by seat and by the release that played the game. A release is also scored with the positions of its own games left out, since those positions were selected by its own failures, and that figure is the one read when it is compared with another release.

## The judges

- **The deep teacher** is E118's switch in the plan bot (`DEEP`, `DEEP_MS` in [`bots/plan/src/search.rs`](../bots/plan/src/search.rs)): today's search, then its best plans each searched again after the opponent's replies, worst reply kept. It runs on a position through the bot's analysis mode `judge` (built with `--features analysis`), which already searches with fixed tries and no deadline. The deep step's own budget is a time today (`DEEP_MS`); a fixed count of its tries, so that a label repeats on any machine, is part of the `judge` change below. It takes about 2 to 4 seconds a position. A teacher label records the commit and settings that made it; labels from another teacher are not mixed.
- **Regret** of a plan is the teacher's score of its own choice less its score of that plan, both scored by the deep step. The `judge` mode needs two changes for this: the deep step on, with a fixed count of tries, and the plan to judge joining the deep step's candidates, as today's choice always does.
- **The opening oracle** is the exact solver of one side's early game ([`opening/examples/oracle.rs`](../opening/examples/oracle.rs)). It solves from the start of a game; free territory's turns 5 and 6 need it to start from a position (the side's cells, units and gold, the enemy's land blocked). Each start and horizon costs up to about 20 seconds (`--limit 20000`); a result that is not proven is reported as such.

## Scoring a release

A release is scored with its own search: the plan bot built at the release's tag with `--features analysis`, in `judge` mode, with fixed tries (the `judge` mode is in the releases from `ice-and-fire-v020`). Its plan on each position is then judged by the teacher, or, for the opening race, its opening is played alone against the `wait` bot from the game's map and seat and compared with the oracle's. Fixed tries make a run repeat; they are not the release's time-limited play, and the report's header says so with the tries used.

The report has one row per area and seat, with the number of positions, the mean regret and each area's measures, and 95% intervals by a bootstrap over games. Two releases are compared on the same positions, paired. Per area, about 150 positions give a useful comparison of releases; the sizes above are a first choice, revised once the first labels show the spread of regret.

## The owner's review

Before the full draw, a pilot of 10 positions per area (5 per seat) is reviewed by the owner (2026-12-10, "Pilot, 10 per area (Recommended)"), on a private web page: the board, the area, the plan the release's search plays, the move played in the game, and the teacher's **key moves**, the commands of its plan whose removal lowers its deep score the most (there may be several). Each position gets agree, disagree or unsure, and a comment. The labels correct the selection rules and the teacher before the full bank is labelled; positions the owner rejects are left out of the bank. In the pilot, free territory's turns 5 and 6 are judged by the teacher, since the oracle does not yet start from a position. The pilot's positions, the owner's labels and the scripts that drew them are kept in [area-bank-pilot/](area-bank-pilot/README.md).

## After the pilot's first review (2026-12-10)

The owner labelled the opening positions and changed what the labels are, by form and in the conversation:

- **Goals over 3 turns, not moves.** Free territory is judged by the region the side should reach within 3 turns ("Paint the region (Recommended)"): the page shades the cells the teacher's 3-turn line reaches and the owner adds or removes cells. Mines and income becomes a goal: a mine on a spot within 3 turns, unless a hard cut falls first ("3 turns (Recommended)").
- **The cut areas are labelled automatically** ("Decisive teacher swings (Recommended)"): the owner cannot judge them by eye. A position is kept only when the teacher's score depends on the cut by a large margin: for cuts we miss, the teacher's plan against the best candidate plan without a cut of 6 or more; for cuts we suffer, the teacher's answer, which closes the cut, against the plan played. The margin is set on the bank's distribution before any release is scored.
- **A new area, spawning units** ("Where and how many, unless there is a devastating cut for any player"): how many units to train over 3 turns and in which zone, on positions where no cut of 8 or more falls on either side in the teacher's 3-turn line. Turns 5 to 20 are a first choice. The owner then narrowed it (2026-12-10): "Spawning units should be about spawning level 1 unit for quiet long term moves related to our economy". So the area counts only level-1 trainings away from the fight, its positions need room to grow away from the enemy, and the pilot's first 10 spawning positions, which nobody had labelled, were drawn again on that definition.
- **Free territory is measured on the owner's cells** (2026-12-10: "we should measure that we have a large share of the cells I identified after 3 turns. Distant cells may value more"): the release plays the side for 3 turns from the position, the opponent's 2 turns between them played by the deep teacher as in the 3-turn line, and the score is the share of the target cells it holds after its 3rd turn, each cell weighted by its distance (steps through cells that are not void) from the side's active land at the start. The weight is a first choice: the distance itself; the plain, unweighted share is reported beside it, so that the weight can be judged. A "large share" becomes a pass mark once the pilot's labels exist: the share the teacher's own line reaches on them sets it.
- **The 3-turn line:** the deep teacher plays both sides from the position for 3 turns of the side to judge (5 half-turns), a new analysis mode `line` of the plan bot. It gives the region reached, the mines built and the units trained.
- **The opening oracle is not a fit judge as it stands.** Of the 10 opening positions, the owner agreed with 4, disagreed with 4 and was unsure of 2. Each disagreement says the same thing: the race should head for the centre and take the free mines on the way (three comments), and leave no hole that only our own land can reach (one). The oracle models one side with no mines and maximises cells, so it cannot propose that plan. The opening area is left out of release scores until its judge takes mines into account.
- First contact is unchanged until the owner has looked at it.

## The C study's set

Not part of the bank's score ("Small set for C only (Recommended)"): about 100 banking positions for the study of macro decisions, from the `save` and `defend` tests of the [capability suite](README.md) (`suite-v1.tsv`), where the question is whether to keep gold for a strike or a defence or to spend it. The study asks the teacher whether a different macro choice (bank, spend, strike) scores better than the plan the release plays; its gate is in the [plan](../PLAN.md).

## Cost

About 1,000 positions in all. Labels by the teacher at 2 to 4 seconds each are under an hour on 4 cores; the free-territory and first-contact measures play 3 turns (about 10 seconds a position). The scan of "cuts we miss" labels its candidates before the draw, perhaps a few thousand positions, a few hours on 4 cores. Scoring a release is the same order. The oracle's 100 starts at three horizons are about 2 hours on 4 cores.

## To build, in order

1. A sampler in `ice-and-fire-review` that writes the bank in the format of [`review/src/bank.rs`](../review/src/bank.rs), one block a position, with its area, seat, game, release and split in the block's name line.
2. The `judge` change above, and a teacher label per position: the teacher's choice, its regret table for the candidates, and the area's measures.
3. The oracle's start from a position.
4. The report per release, paired between two releases.
5. The draw, frozen in this folder with its seed and the data branch's commit, and the first two reports: the latest release and the one before.

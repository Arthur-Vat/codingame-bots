# The area bank: a specification

The bank of positions by area of play that phase 1 of the [plan](../PLAN.md) builds. The owner chose to build it first (2026-12-10, "Area bank first (Recommended)") and chose its areas, judges and rules in the conversation of that day (forms quoted below). It scores each release area by area, gives bet A its labels and its held-out gate, and gives the C study its banking positions. This is the specification; the tools that sample and label the positions come in later pull requests, and the bank itself is frozen once drawn (a new draw is a new file, as the [capability suite](README.md) is).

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
| Free territory | 5–12 | The side to move has a neutral cell next to its active land | Opening oracle at turns 5–6 while the territories do not touch; the deep teacher otherwise | Neutral cells held after 3 turns, the release's plan against the teacher's; the teacher's regret of the release's plan | 200 |
| First contact | contact ±2 | The game turns from 2 before to 2 after the first contact (below) | Deep teacher | Regret; cells and units' value lost over the next 3 turns, against the teacher's plan | 150 |
| Cuts we suffer | any | The opponent's next turn in the game removes 8 or more of the side's cells from its active land | Deep teacher | Regret; whether a cut of 8 or more is still open to the opponent after the release's answer, where the teacher's answer closes it | 150 |
| Cuts we miss | any | The teacher's chosen plan removes 6 or more of the opponent's active cells | Deep teacher | Regret; whether the release's plan makes a cut of 6 or more | 150 |
| Mines and income | 5 on | The side's gold pays a mine (15 gold, [RULES.md](../RULES.md)) and a free mine spot lies on its active land | Deep teacher | Regret; mines built by the release and by the teacher, in both directions (counts) | 150 |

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

Before the full draw, a pilot of 10 positions per area (5 per seat) is reviewed by the owner (2026-12-10, "Pilot, 10 per area (Recommended)"), on a private web page: the board, the area, the plan the release's search plays, the move played in the game, and the teacher's **key moves**, the commands of its plan whose removal lowers its deep score the most (there may be several). Each position gets agree, disagree or unsure, and a comment. The labels correct the selection rules and the teacher before the full bank is labelled; positions the owner rejects are left out of the bank. In the pilot, free territory's turns 5 and 6 are judged by the teacher, since the oracle does not yet start from a position.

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

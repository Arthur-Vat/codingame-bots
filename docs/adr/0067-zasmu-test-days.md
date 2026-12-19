# 0067. Test days: a candidate and the release against zasmu on the same maps

- Status: accepted (owner, 2026-12-03)
- Date: 2026-12-03
- Completes: [0061](0061-daily-collection-against-zasmu.md), decision 1
- Scope: framework

## Context

A Code of Ice and Fire's candidates are judged by SPRT against the latest release in self-play (ADR 0012, ADR 0066), while the release is ranked on CodinGame by games against other players' bots, zasmu, the first of the leaderboard, among them. The two can disagree. `ice-and-fire-v038` was accepted at +12.9 Elo over v037 in self-play, yet won 15% of its 177 collected games against zasmu, and in the study of its losses (`games/ice-and-fire/research/codingame/2026-12-03-v038-losses.md`) they went with fewer captures and more of our units cut off at game turns 10 to 14, an observation that does not show cause. Changes aimed at that phase (E137 to E139) were level with v038 or below in self-play, where the release does not play as zasmu does, so self-play cannot tell whether they help against zasmu.

The daily collection plays 500 test games a day against zasmu (ADR 0061), on the 50 maps of ADR 0057 first and then fresh maps (ADR 0063). Win rate alone is a weak measure at that volume: with 250 games for each bot, its 95% margin on the difference is about ±6 points, about ±85 Elo at v038's win rate. In a computation over v038's 177 collected test games on 2026-12-03, our active cells minus zasmu's at the start of game turn 14 averaged −10.4 with a standard deviation of 11.0, and the win rate was 7%, 9% and 29% in the lowest, middle and highest third of that difference (about 4, 5 and 17 wins, so the first two are imprecise). With 250 games each, the margin on its difference is about ±1.9 cells before pairing by map. These figures are observational: a candidate that gains land at turn 14 need not win more, which is why the win rate stays beside it.

On 2026-12-03 the owner chose, in a form, half a day's games for a candidate and the land at game turn 14 as its measure, with the win rate reported as a guard and the usual SPRT still needed for acceptance. The rules around it (a test day on the owner's approval of each candidate, the candidate's games stored apart, each map played by both bots in turn, intervals from resampling maps) were proposed with this record and approved with it.

## Decision

1. **On a test day, the collection's games against zasmu are split between a candidate and the release, 250 each, on the same 250 maps.** Each map is played once by each, one after the other, so that a day cut short still compares on the maps both played. The maps follow ADR 0063: the 50 of ADR 0057 first, then fresh ones. The quota floor, the replays and the other rules of ADR 0061 stay.
2. **A test day is held only on the owner's approval of that candidate in the conversation.** The candidate is its experiment's paste-ready bundle, sent unchanged; its games are stored under the experiment's name, apart from the release's, and analyses of a release's games leave them out.
3. **A candidate is judged on the land difference at game turn 14,** our active cells minus zasmu's at the start of that turn, averaged over the maps both played, the candidate's minus the release's, with a 95% interval from resampling maps. The win rate of each, with its interval, is reported beside it as a guard, and the owner decides from both whether the candidate goes on to its SPRT.
4. **A test day never accepts a candidate.** Acceptance still needs the SPRT against the latest release; the test day's result is recorded in the experiment's journal entry, whether the candidate goes on or not.

## Consequences

- Changes aimed at play against zasmu can be measured on the opponent they aim at, in one day, without a submission to CodinGame.
- On a test day, the release's games against zasmu are halved, and the zasmu model and other analyses get fewer of its games.
- Test games always seat us first (ADR 0061), so a test day measures the red seat's play only: a change to the blue seat's play is not measured by it.
- The land at turn 14 is a proxy chosen from observational data: a change can move it without moving the result. The guard and the SPRT keep a candidate from being accepted on it alone, and test days' results, put beside later SPRTs and ranks, show whether it predicts them.
- The collection's script and workflow need a test day's mode (a candidate file, both bots on each map in turn, the games stored apart), and the review tool a comparison of two bots' games on the same maps.

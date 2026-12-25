# 0077. CodinGame games are collected by hand, after each submission

- Status: accepted (owner, 2026-12-25)
- Date: 2026-12-25
- Supersedes: [0058](0058-codingame-collection-on-github-actions.md), decision 1, for the schedule; [0059](0059-collection-follows-the-newest-release.md), decision 2; [0061](0061-daily-collection-against-zasmu.md), decisions 1, 3 and 4, for the daily games
- Scope: framework

## Context

Since [ADR 0061](0061-daily-collection-against-zasmu.md), the collection played up to 500 test games a day, the newest release against zasmu, every 3 hours as the limits allowed. On 2026-12-25 the data branch held 17,201 test games.

They showed what our own matches could not: `ice-and-fire-v036` to `v045`, each better than the last in self-play, all won 15 to 20% of theirs, then `v046` 29% ± 2 and `v047` 32% ± 6. That takes a few hundred games a release: `v041` alone had 2,439.

Their limits, on the same day:

- CodinGame allows 600 test games in 24 hours, 100 of them left to the owner, while a day can see several releases: five submissions were made on 2026-12-24, of `v046` to `v050`.
- A test game always seats our bot first: all 17,201 did. Only the replay of a ranking game where we were second shows the other seat.
- The 40 newest scheduled runs took about 85 hours of machine time.
- The bots' networks are trained on our own matches, not on these games.
- zasmu is no longer the first of the leaderboard.

The ranking games of a submission cost none of that quota and cover both seats (3,034 first, 3,062 second on the data branch), about 160 a submission, some 20 of them against any one of the top players. CodinGame drops the logs of old games ([CODINGAME.md](../CODINGAME.md)), and a fetch lists the current submission's only, so they must be fetched before the next submission.

The owner asked whether the daily collection was still useful, pointed out the limit of 500 games and the seats, and chose to stop it and to rely on each submission's ranking games.

## Decision

1. **The collection has no schedule, and no other workflow starts it.** `codingame-collect.yml` runs by hand only (`workflow_dispatch`); the Release workflow no longer starts it, and loses the permission it had for that. The token and its rules (ADR 0058, decisions 2 and 3) stay.
2. **A run fetches our new ranking games and plays nothing, unless asked.** The session that submits a release starts one once that submission's ranking has ended, and before the next submission.
3. **Test games are played only on the owner's word,** with the run's input `test_games`: the replays and the batch of ADR 0061 against the workflow's `OPPONENT`, on the maps of [ADR 0063](0063-fresh-maps-and-copies-left-out.md), or a test day ([ADR 0067](0067-zasmu-test-days.md)). Their results are read for the seat they were played in.

## Consequences

- The day's 600 test games are free for the owner and for the checks before a submission.
- A release is compared with the top players on about 160 ranking games: enough to see a rank, too few to tell two close releases apart against one player. A finer comparison needs a batch, asked for.
- Forgetting the run hides a submission's games behind the next one's: they must then be asked for by its id (`scripts/codingame.sh fetch --submission`), while CodinGame still has them. The skill `deliver-release` has the step.
- A long batch no longer resumes by itself: another run of the same day continues it.

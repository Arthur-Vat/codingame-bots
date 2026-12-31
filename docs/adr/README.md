# Architecture decision records

Each file records one decision: the context, what was decided and what follows from it. A decision is never edited away: to change it, add a new record that supersedes the old one and set the old one's status to "superseded by NNNN".

Use [template.md](template.md) for new records. Number them in order, in one sequence for the whole repository. Each record names its scope on its `Scope:` line: `framework`, or the game it binds ([ADR 0022](0022-scopes-and-names.md)). The index groups them by scope: framework records under "Framework", a game's records under a heading that ends with the game's identifier in code, such as "Ultimate Tic-Tac-Toe (`uttt`)". `scripts/check-docs.sh` checks both in CI.

## Framework

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-license.md) | License: MIT OR Apache-2.0 | Accepted |
| [0002](0002-public-repo.md) | Public repository on a personal GitHub account | Accepted |
| [0003](0003-rust.md) | Rust for engines, bots and tools | Accepted |
| [0004](0004-monorepo.md) | One repository, one Cargo workspace | Accepted |
| [0005](0005-first-game-uttt.md) | Ultimate Tic-Tac-Toe as the first game | Accepted |
| [0006](0006-human-approves-merges.md) | A human approves every merge | Accepted; completed by 0023 |
| [0007](0007-english.md) | English for all artifacts | Accepted |
| [0008](0008-claude-hub.md) | A Claude conversation is the hub | Accepted |
| [0009](0009-manual-submission.md) | Manual submission to CodinGame | Superseded by 0047; the rank reported after each submission superseded earlier by 0036 |
| [0010](0010-codingame-rust-toolchain.md) | Target CodinGame's Rust: 1.90.0, edition 2021 | Accepted; the decisions on local Rust and on `rust-toolchain.toml` superseded by 0055 |
| [0011](0011-framework-structure.md) | Framework structure: text-protocol referees, reference rules, textual bundler | Accepted; the bundle's comments superseded by 0016 |
| [0012](0012-evaluation.md) | Evaluation: SPRT on game pairs, seeded openings, frozen releases | Accepted; decision 7 superseded by 0013, part of decision 5 by 0015; decisions 10 and 12 completed by 0029; the league of decision 12 superseded by 0038; decision 9 completed by 0045; decision 11 superseded for gains below +15 Elo by 0062 |
| [0013](0013-evaluation-time-limits.md) | Evaluation time limits: 20 ms plus 5 ms of tolerance, full time for strong bots | Accepted; decision 3 put in place by 0014, part of decision 1 superseded by 0015, and for games in Legend by 0020 and 0038; decisions 1 and 3 superseded by 0042 |
| [0014](0014-full-time-confirmation.md) | Confirm accepted candidates at CodinGame's time limits | Accepted; part of decision 3 superseded by 0015; superseded for games in Legend by 0020, and for all games by 0042 |
| [0015](0015-tolerate-rare-timeouts.md) | Tolerate rare timeouts: up to 1% of games, counted as losses | Accepted |
| [0016](0016-self-play-training.md) | Train from self-play on GitHub Actions, with a pure-Rust tool | Accepted; decision 2 completed by 0021, decision 4 by 0045 |
| [0020](0020-full-time-sprt-in-legend.md) | In Legend, the SPRT plays at CodinGame's time limits | Accepted; the league's part of decision 5 superseded by 0038; decisions 2, 3 and 5 by 0042 |
| [0021](0021-prune-finished-branches.md) | Delete finished branches, keeping their content | Accepted; decision 2's weekly schedule and decision 3's rule for `claude/` branches with no pull request superseded by 0065 |
| [0022](0022-scopes-and-names.md) | Scopes for decision records and pull requests | Accepted; decision 2 completed by 0025 |
| [0023](0023-chat-approved-merges.md) | The owner approves merges in the conversation; Claude carries them out | Accepted |
| [0024](0024-handoff-branch.md) | A handoff file on a standing branch carries state between sessions | Accepted; the usage line of decision 3 superseded by 0034, when the file is updated (decision 2) by 0071; decision 3 completed by 0071 |
| [0025](0025-studio.md) | A local studio to play and review games in the browser | Accepted; decision 1 superseded by 0030; decisions 2, 3, 4 and 5 completed by 0030, decision 6 by 0032, decision 4 also by 0040; decision 5's think time superseded by 0081 |
| [0026](0026-node-for-the-studio.md) | Node and npm build the studio's front end | Accepted; decision 3 completed by 0030 |
| [0027](0027-game-records.md) | Game records: one format, a sample of each run, kept on the owner's computer | Accepted; decision 3 completed by 0030, decisions 2 and 3 by 0031 |
| [0028](0028-job-logs-from-sessions.md) | Job logs readable from Claude's sessions | Accepted |
| [0029](0029-ci-scoped-by-area-and-game.md) | CI scoped by area and game | Accepted; the league's part of decision 6 superseded by 0038; decision 3 completed by 0054 |
| [0030](0030-studio-on-github-pages.md) | The studio also runs in the browser, published on GitHub Pages | Accepted; decision 6 completed by 0031, decision 2 by 0032, decision 4 by 0040 |
| [0031](0031-arena-games-archive.md) | Arena games: one archive per game on GitHub, shown read-only in the studio | Accepted; the league sample's source in decision 2 superseded by 0038; decision 2's league sample at publication superseded by 0049 |
| [0032](0032-analysis-engine.md) | Analysis: one program per game, run as WebAssembly in the page or natively by the local server | Accepted; decision 5's chart and decision 6 superseded by 0082 |
| [0033](0033-no-daily-scheduled-session.md) | No daily scheduled session | Accepted; the usage line of decision 3 superseded by 0034; decision 1 superseded for the weekly league results pull request by 0051, and for the daily collection of CodinGame games by 0057 |
| [0034](0034-no-usage-monitoring.md) | No usage monitoring | Accepted; decision 2 completed by 0071 |
| [0035](0035-new-game-lifecycle.md) | A lifecycle for each new game | Accepted |
| [0036](0036-ranks-optional.md) | CodinGame ranks are reported only when the owner wishes | Accepted; decision 1 superseded by 0047; decision 2 completed by 0072 |
| [0037](0037-size-limit-in-characters.md) | Count a bot's size in characters, and pack its data with Rust tools | Accepted |
| [0038](0038-incremental-league.md) | An incremental league at full time, with a leaderboard kept in the repository | Accepted; the 100 pairs of decision 2 and the cost estimate in its consequences superseded by 0042; decision 8 superseded for A Code of Ice and Fire's replay by 0048; decision 1's played-once rule, decision 6's league on the release PR, decision 7 and decision 9's archive source superseded by 0049; decision 4's anchor superseded by 0050 |
| [0040](0040-baseline-bots-in-the-studio.md) | The studio also plays each game's baseline bots | Accepted |
| [0042](0042-official-time-limits-and-800-pairs.md) | Every strength evaluation at CodinGame's time limits, and 800 pairs per league pairing | Accepted; decision 1, and the order of A Code of Ice and Fire's replay in decision 6, superseded for that game by 0048; decision 4, and decision 1 for Ultimate Tic-Tac-Toe once calibrated, superseded by 0049 |
| [0043](0043-game-reviews-by-haiku.md) | Game reviews written by Haiku agents from game files | Accepted; decision 5 completed by 0044 |
| [0044](0044-metrics-reports.md) | Metrics reports: large batches measured by code, interpreted by Haiku | Accepted |
| [0045](0045-minified-releases.md) | Minified releases, each with a readable copy | Accepted; decision 2's three levels and decision 3 superseded by 0046 |
| [0046](0046-one-minifier.md) | One minifier, with names outside ASCII and aliases | Accepted; completed by 0068 |
| [0047](0047-codingame-api.md) | CodinGame's public API for test games, submissions and ranks | Accepted; decision 2 superseded for the token of the daily collection by 0058; decisions 4 and 5 superseded for probes by 0060; decision 5 completed by 0072 |
| [0049](0049-parallel-evaluations-and-nightly-league.md) | Evaluations spread over runners, and a nightly league for every game | Accepted; decision 4's shared budget and decision 4.4's ±15 Elo superseded by 0050; decision 4.2's pairs near the top superseded by 0052; decisions 1 and 2 completed by 0066; decision 2 superseded in part by 0073, decision 1 by 0074 |
| [0050](0050-league-anchor-target-and-budget.md) | Every league rated from the game's first release, a nightly target of ±10 Elo, and a nightly budget per game | Accepted |
| [0051](0051-weekly-league-pull-request.md) | A weekly scheduled task opens the league results pull request | Accepted; decisions 1 and 2 completed by 0053 |
| [0052](0052-league-precision-from-the-whole-matrix.md) | The league's precision share chosen from the whole covariance of the ratings | Accepted |
| [0053](0053-weekly-task-starts-the-branch-workflow.md) | The weekly task starts the League weekly workflow itself | Accepted |
| [0054](0054-local-checks-follow-ci-scopes.md) | Local checks follow CI's scopes | Accepted |
| [0055](0055-pin-rust-in-the-repository.md) | Pin CodinGame's Rust in the repository | Accepted |
| [0056](0056-codingame-game-analysis.md) | Game analysis: CodinGame games recorded, rebuilt and analysed by a generic framework | Accepted; decision 6 completed by 0057 |
| [0057](0057-daily-collection-of-codingame-games.md) | Daily collection of CodinGame games against the top players | Accepted; decisions 1 and 5 superseded by 0058; decision 2 superseded by 0061 |
| [0058](0058-codingame-collection-on-github-actions.md) | The daily collection of CodinGame games runs on GitHub Actions | Accepted; decision 1 completed by 0059, superseded by 0077 for the schedule |
| [0059](0059-collection-follows-the-newest-release.md) | The CodinGame collection follows the newest release | Accepted; decision 2 superseded by 0077 |
| [0060](0060-probe-submissions.md) | Probe submissions: an experiment's bot judged on CodinGame | Accepted |
| [0061](0061-daily-collection-against-zasmu.md) | The daily collection plays zasmu only | Accepted; decision 2 superseded by 0063; decision 1 completed by 0067; decisions 1, 3 and 4 superseded by 0077 for the daily games |
| [0062](0062-small-gains-wait-for-the-next-release.md) | Small gains wait for the next release | Accepted; decision 4 superseded in part by 0072 |
| [0063](0063-fresh-maps-and-copies-left-out.md) | Fresh maps for the daily collection, and copies left out of analyses | Accepted |
| [0065](0065-archive-finished-branches.md) | Finished branches archived into one branch, then deleted, by hand | Accepted |
| [0066](0066-fresh-maps-for-each-sprt.md) | Each SPRT on maps of its own, screenings on others | Accepted |
| [0067](0067-zasmu-test-days.md) | Test days: a candidate and the release against zasmu on the same maps | Accepted |
| [0068](0068-bundler-folds-constant-switches.md) | The bundler folds constant switches | Accepted |
| [0069](0069-ice-and-fire-human-play-free-turns.md) | Human play for A Code of Ice and Fire: free turns with a preview | Accepted; the setup menu's think time superseded by 0081 |
| [0071](0071-one-conversation-per-topic.md) | One conversation per topic, and a one-page handoff | Accepted |
| [0072](0072-results-once-tables-generated.md) | Results are written once, in the journal entry, and the tables are generated | Accepted; decision 2 superseded in part by 0075 |
| [0073](0073-campaigns-judged-by-a-fixed-size-run.md) | A campaign is judged by one fixed-size run, played in shared blocks | Accepted; decision 5 superseded by 0076 |
| [0074](0074-the-sprt-shares-its-pairs-between-runners.md) | The runners of an SPRT share its pairs | Accepted; decision 8 superseded for A Code of Ice and Fire by 0079 |
| [0075](0075-one-page-readmes-details-in-guides.md) | A README is one page for people, and the details are in guides | Accepted |
| [0076](0076-experiments-leave-machines-free.md) | Experiments hold at most 14 machines together, in parts of about 20 minutes | Accepted; decision 1 superseded by 0078, decision 2 by 0080 for fixed-size runs started with `auto` |
| [0077](0077-codingame-games-collected-by-hand.md) | CodinGame games are collected by hand, after each submission | Accepted |
| [0078](0078-experiments-hold-sixteen-machines.md) | Experiments hold sixteen machines together | Accepted |
| [0080](0080-fixed-size-runs-grow-with-the-free-machines.md) | A fixed-size run grows with the free machines | Accepted |
| [0081](0081-one-game-screen-in-the-studio.md) | The studio has one game screen, and nobody chooses how long a bot thinks | Accepted; decision 2's analysis board and decision 3's "without a search" superseded by 0082 |
| [0082](0082-no-analysis-board.md) | No analysis board: the analysis engine fills the evaluation bar | Accepted |

## Ultimate Tic-Tac-Toe (`uttt`)

| # | Decision | Status |
| --- | --- | --- |
| [0017](0017-value-network.md) | Stage 2: a value network instead of playouts | Accepted; decision 5 superseded by 0018 |
| [0018](0018-value-network-gate.md) | Judge the value network by games at equal iterations | Accepted; decision 1 superseded by 0019 |
| [0019](0019-value-network-gate-at-time.md) | Judge the value network at the bot's time budget | Accepted |

## A Code of Ice and Fire (`ice-and-fire`)

| # | Decision | Status |
| --- | --- | --- |
| [0039](0039-ice-and-fire-maps-and-studio.md) | A Code of Ice and Fire: our own map generator, and replay before human play in the studio | Accepted; decisions 1 and 3 superseded by 0041, decision 4 by 0069 |
| [0041](0041-ice-and-fire-source-maps-from-a-spec.md) | A Code of Ice and Fire: the source's maps, rebuilt from a written spec | Accepted |
| [0048](0048-ice-and-fire-codingame-speed.md) | A Code of Ice and Fire: evaluations at CodinGame's speed and real limit, calibrated on each machine | Accepted; the tolerance's formula in decision 1 superseded by 0064; decision 1's workload and speed completed by 0070, then 0083 |
| [0064](0064-ice-and-fire-tolerance-floor.md) | A Code of Ice and Fire: a floor of 6 ms on the calibrated tolerance | Accepted |
| [0070](0070-ice-and-fire-frozen-calibration-workload.md) | A Code of Ice and Fire: a frozen calibration workload, measured on CodinGame | Accepted; the file of decision 1 and the speed of decision 2 replaced by 0083 |
| [0079](0079-ice-and-fire-sprt-on-four-machines.md) | A Code of Ice and Fire's SPRT plays on four machines | Accepted |
| [0083](0083-ice-and-fire-calibrated-on-the-bots-own-search.md) | A Code of Ice and Fire: machines calibrated on the bot's own search | Accepted |

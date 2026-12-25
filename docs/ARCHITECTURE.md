# Architecture

A reusable Rust framework that takes a two-player CodinGame game from rules to a Legend-level bot. Each game plugs into the arena through one `Referee` trait; every bot ships as a single file pasted into CodinGame. Claude writes the code, CI judges the results, and the owner makes the decisions.

This document describes the target design. [ROADMAP.md](ROADMAP.md) says which parts exist today.

## Principles

- **Framework over one-shot.** Every game reuses the same arena, tests, rating and release machinery. A new game adds its rules, an engine and bots.
- **Claude proposes, CI judges.** No bot counts as stronger until a sequential probability ratio test (SPRT) says so.
- **The owner decides.** Claude merges only what the owner approved ([ADR 0006](adr/0006-human-approves-merges.md), [ADR 0023](adr/0023-chat-approved-merges.md)); important choices become ADRs.
- **Free and reproducible.** Public repository, standard GitHub-hosted runners, pinned compiler, seeded games.
- **Paste-ready output.** Every bot version ships as one minified `.rs` file, and a readable copy with comments is kept beside it ([ADR 0045](adr/0045-minified-releases.md)).

## Layout

```text
codingame-bots/
├─ Cargo.toml               workspace: edition 2021, rust-version 1.90
├─ README.md                one page for people: the games, how a bot gets better (ADR 0075)
├─ CLAUDE.md                rules for every Claude session; games/<game>/ and studio/ have their own
├─ .ignore                  what ripgrep skips: frozen bots and bulky data
├─ LICENSE-MIT, LICENSE-APACHE
├─ deny.toml                dependency license and source policy
├─ docs/                    this file, ROADMAP, WORKFLOW, CODINGAME, NEW_GAME, GAME_ANALYSIS, adr/, research/, templates/
├─ scripts/
│  ├─ bundle-bots.sh        every bot -> target/cg/<game>-<bot>.rs
│  ├─ cg-check.sh           size and standalone build of paste-ready files
│  ├─ new-release.sh        a bot -> the next frozen release and its readable copy (ADR 0045)
│  ├─ check-releases.sh     releases and readable copies frozen; true to their sources
│  ├─ check-determinism.sh  releases replay identically with a fixed seed and iterations; iteration rates
│  ├─ check-minified.sh     a minified release sends the same answers as its readable copy (ADR 0045)
│  ├─ build-studio-wasm.sh  the studio's rules, analysis programs and bots -> WebAssembly (ADR 0030, 0032, 0040)
│  ├─ sprt.sh               smoke test and SPRT of a candidate file, on one machine
│  ├─ sprt-blocks.sh        the steps of the SPRT over runners, with sprt-queue.cjs (ADR 0074)
│  ├─ screen.sh             fixed-size runs (`screen.yml`), with screen-queue.cjs (ADR 0073)
│  ├─ study.sh              studies on GitHub (`study.yml`)
│  ├─ machines.sh           how many machines the experiments may hold (ADR 0076, ADR 0078)
│  ├─ league.sh             the league of each new release (ADR 0038)
│  ├─ league-replay.sh      a stored league played again in shards (ADR 0048)
│  ├─ league-night.sh       the steps of a game's nightly league (ADR 0049, 0050)
│  ├─ calibrate.sh          this machine's time scale and tolerance (ADR 0048)
│  ├─ league-check.sh       the merge gate of the league results (ADR 0038)
│  ├─ prune-branches.sh     deletes and archives finished claude/ branches (ADR 0021, 0065)
│  ├─ arena-archive.sh      keeps each game's arena games in one artifact: plan, gather, prune (ADR 0031)
│  ├─ speed-compare.sh      a game's speed at this commit against a base, on one machine: a report of time ratios
│  ├─ check.sh              the local checks CI would run for a branch's changes, chosen by ci-scopes.sh (ADR 0054)
│  ├─ check-docs.sh         indexes, status lines, tables, links, one-page READMEs, agents' headers, paragraphs' length and these lists
│  ├─ results-tables.sh     the journal index and release tables, from the entries' headers (ADR 0072)
│  ├─ codingame.sh          downloads our CodinGame games and plays test-game batches (ADR 0056, 0057)
│  ├─ submit-release.sh     submits a release or probe on the owner's approval (ADR 0047, 0060)
│  ├─ codingame-token.sh    on the owner's computer: makes and stores the collection's token (ADR 0058)
│  ├─ codingame-summary.sh  the job summary of a run of the collection workflow (ADR 0058)
│  ├─ pr-hygiene.sh         pull request titles (ADR 0022) and labels from changed paths
│  ├─ ci-scopes.sh          which CI checks, SPRT games and speed comparisons a change needs, and their verdict (ADR 0029)
│  ├─ annotate.sh           runs a workflow step and reports its failure as an annotation
│  ├─ agent-guard.sh        hook of Claude's sessions: only the project's agents and the read-only built-in ones may start
│  ├─ push-guard.sh         hook of Claude's sessions: no `git push` to a branch whose SPRT is running
│  ├─ release-guard.sh      hook of Claude's sessions: no edit of a released, probe or calibration file that is on origin/main
│  ├─ docs-reminder.sh      hook of Claude's sessions: the docs check on an edited page, and the documents that mention a file just committed
│  ├─ session-setup.sh      hook of Claude's cloud sessions: installs shellcheck, as in CI
│  ├─ tests/                tests of the scripts
│  ├─ lib/evaluation.sh     settings, helpers and calibration of the evaluation scripts
│  ├─ lib/records.sh        the comparison of game records of check-determinism.sh and check-minified.sh
│  └─ lib/rustc-cache.sh    the cache of build-studio-wasm.sh: a file compiled once per source, arguments and rustc version
├─ crates/
│  ├─ cg-core/              bot side: CodinGame input reading, seeded RNG, time scale
│  ├─ cg-arena/             Referee trait, match runner, tournaments, summary, SPRT, ratings, CLI
│  ├─ cg-bundler/           bot + its workspace crates -> one paste-ready .rs file, minified or readable
│  ├─ cg-pack/              bot side: decodes data packed into characters outside ASCII
│  ├─ cg-packer/            tool side: packs data for cg-pack to decode; cg-packer binary writes it as a Rust module
│  ├─ cg-review/            tool side: reviews of games, batch summaries, players' profiles (ADR 0043, 0056)
│  └─ cg-search/            bot side: game trait, MCTS, time budgets
├─ games/
│  ├─ uttt/
│  │  ├─ README.md          one page for people (ADR 0075)
│  │  ├─ guides/            the details, one topic a page
│  │  ├─ RELEASES.md        every release, generated from the journal
│  │  ├─ RULES.md           the rules in our own words, with sources
│  │  ├─ MODEL.md           new games (ADR 0035): the problem modelled, the framework gaps; also ROADMAP.md, research/, RETROSPECTIVE.md
│  │  ├─ evaluation.env     SPRT, league and arena settings
│  │  ├─ ci.sh              the CI steps only this game needs: arena games, evaluation controls, engine speed (ADR 0029)
│  │  ├─ referee/           readable reference rules, implements Referee
│  │  ├─ arena/             uttt-arena binary
│  │  ├─ engine/            fast rules for bots, checked against the referee
│  │  ├─ analysis/          uttt-analysis: the analysis program, native and WebAssembly (ADR 0032)
│  │  ├─ policy/            uttt-policy: class and pattern policies (E011, E015), trainer only
│  │  ├─ value/             uttt-value: the value network (E012), trainer only
│  │  ├─ trainer/           uttt-trainer: self-play data and training
│  │  ├─ bots/              first-valid/, random/, greedy/, wood/, rules-check/, mcts/
│  │  ├─ releases/          frozen paste-ready (minified) file per version
│  │  ├─ readable/          frozen readable copy, with comments, of each release made since ADR 0045
│  │  ├─ journal/           one entry per experiment, with an index
│  │  ├─ training/          reports of the training runs used, E011's class weights
│  │  └─ studio/            the game's adapter for the studio
│  └─ ice-and-fire/        A Code of Ice and Fire, laid out alike
├─ studio/                  local app to play and analyse games (ADR 0025)
│  ├─ core/                 the studio's logic that needs the rules, shared by the server and the browser (ADR 0030)
│  ├─ game/                 the interface a game implements for the studio
│  ├─ rules/                the rules as a WebAssembly program (JSON requests in, JSON out) for the browser
│  ├─ server/               Rust server on 127.0.0.1; `studio-archive` archives arena games (ADR 0031)
│  └─ web/                  front end: TypeScript, React, Vite; a board renderer per game
├─ .claude/                 agents/ and skills/ of Claude's sessions; worktrees/ ignored
└─ .github/
   ├─ workflows/            ci, sprt, sprt-parallel, screen, study, league, league-replay, league-nightly,
   │                        league-night, league-weekly, release, train, codingame-collect, archive, pages,
   │                        prune-branches, pr-hygiene
   ├─ dependabot.yml        monthly updates of actions, crates and npm
   └─ pull_request_template.md
```

## Components

- **`Referee` trait (`cg-arena`):** a game's rules as the arena sees them, in CodinGame's text protocol: which seats act this turn, the input to send each one, the time limits, and whether their answers are valid. Several seats may act in one turn, so simultaneous-move games fit too ([ADR 0011](adr/0011-framework-structure.md)).
- **Referee (per game):** a readable implementation of `RULES.md`, written to be obviously correct rather than fast. It is the reference that faster engines are checked against.
- **Engine (per game):** a fast, std-only implementation of the same rules for search inside bots. Parity tests compare it with the referee on many random games, and a `rules-check` bot compares it with CodinGame's own valid actions during real games.
- **Arena:** each game has a tiny binary (`uttt-arena`) that hands its referee to the shared command line of `cg-arena` (`--help` lists the commands).
  - `match`, `sprt` and `league` compare bots; `sum` adds up match outputs; `leaderboard` writes or checks a game's `LEADERBOARD.md`. `league --results` is incremental ([ADR 0038](adr/0038-incremental-league.md)); `plan`, `play` and `merge` serve the nightly league ([ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md)).
  - Bots run as separate processes and receive their input on stdin, as on CodinGame. A bot that exceeds its time limit, exits, or answers invalidly loses the game. Games run in parallel, in seat-swapped pairs, one JSON line each.
  - `--records` also writes full game records, and `cg_arena::codingame` converts CodinGame's logs into records ([ADR 0027](adr/0027-game-records.md)). `cg_arena::live` drives a game one turn at a time, for the studio.
- **Trainer (per game):** a tool, not part of any bot, that plays self-play games and fits what a bot can learn from them offline ([ADR 0016](adr/0016-self-play-training.md), [ADR 0017](adr/0017-value-network.md)). Its output is Rust source or text; it reaches a bot only through an experiment and its SPRT. Being a tool, it may use the crates.io dependencies `deny.toml` allows.
- **Bot:** an ordinary binary reading stdin and writing stdout. The arena gives each bot a reproducible seed in `CG_SEED`; on CodinGame it is absent and bots seed from the clock. When the arena scales the time limits, it passes the factor in `CG_TIME_SCALE` so that bots scale their budget too; `CG_FIXED_ITERS` replaces the time budget by a fixed iteration count for deterministic tests.
- **`cg-core`:** what every bot needs, std-only: a line-based reader for the referee's input, a seeded xoshiro256++ generator, and the arena's time scale.
- **`cg-search`:** game-independent search, std-only: a `Game` trait for two-player games where players take turns, Monte Carlo tree search (UCT) over it, and time budgets derived from a turn's CodinGame limit. Each game's engine implements the trait.
- **`cg-pack` and `cg-packer`:** data a bot carries (weights, tables) packed into characters outside ASCII, about 2.6 times as much as base64 under CodinGame's limit ([research note](research/utf16-packing.md), [ADR 0037](adr/0037-size-limit-in-characters.md)). They are two crates because the bundler copies a whole crate into a bot, which then carries the decoder only.
- **`cg-review`:** reviews of recorded games, the same for every game. A game's review binary replays a record into a trace, from which `cg-review` writes the reviewer's game file and the metrics, finds moments and summarizes a batch ([ADR 0043](adr/0043-game-reviews-by-haiku.md)).
- **Bundler:** flattens a bot and the workspace crates it uses into one file and, by default, minifies it ([ADR 0045](adr/0045-minified-releases.md), [ADR 0046](adr/0046-one-minifier.md), [ADR 0068](adr/0068-bundler-folds-constant-switches.md)). `--keep-comments` gives the readable bundle instead. The stages and the source conventions they rely on are in the doc comments of [cg-bundler](../crates/cg-bundler/src/lib.rs) and its modules. The minifier needs rustc 1.90.0.
- **Game analysis (built):** games played on CodinGame are fetched, converted into records, rebuilt and checked by the game's engine, then profiled and compared with our bot's moves by `cg-review` with parts each game provides ([GAME_ANALYSIS.md](GAME_ANALYSIS.md), [ADR 0056](adr/0056-codingame-game-analysis.md)).
- **Studio:** an app in the browser to play and analyse games ([ADR 0025](adr/0025-studio.md), [studio/README.md](../studio/README.md)). It runs from a local server, whose game referee is the only judge of the rules, or as static files on GitHub Pages with the rules and bots as WebAssembly ([ADR 0030](adr/0030-studio-on-github-pages.md)). Each game adds an adapter crate and a board renderer.
- **Versions:** `releases/` keeps the exact file pasted for each version, and `readable/` the same bot with its comments and names for each version made since [ADR 0045](adr/0045-minified-releases.md); CI checks that the two play the same games. The arena compiles old versions from the files of `releases/` with `rustc` alone, so history never rebuilds differently.

Because the referee and the engine are written by the same hands, they could agree on a misread rule. Two checks guard against that: `RULES.md` cites the game's official source for every rule, and the `rules-check` bot compares the engine's valid actions with those of real CodinGame games (done for Ultimate Tic-Tac-Toe in Phase 2).

## Evaluation pipeline

Seven tiers protect every change; only the SPRT decides whether a bot is stronger. The settings are in [ADR 0012](adr/0012-evaluation.md) and in each game's `evaluation.env`.

| Tier | Checks | Runs on | Passes when |
| --- | --- | --- | --- |
| 1. Static | Format, lints, unit tests, property tests of engine invariants | Pushes to `main` and pull requests that change their area ([ADR 0029](adr/0029-ci-scoped-by-area-and-game.md)) | All green |
| 2. Parity | The fast engine against the reference referee on 10,000 random games | Pushes to `main` and pull requests that change their area ([ADR 0029](adr/0029-ci-scoped-by-area-and-game.md)) (part of the tests) | Identical valid actions and results |
| 3. CodinGame compatibility | Bundle, size, standalone compile with Rust 1.90.0, 1,000 games between bundled bots, every bundled bot against random | Pushes to `main` and pull requests that change their area ([ADR 0029](adr/0029-ci-scoped-by-area-and-game.md)) | Compiles, stays within 100,000 characters ([ADR 0037](adr/0037-size-limit-in-characters.md)), no faults except timeouts in up to 1% of games for bots that search ([ADR 0015](adr/0015-tolerate-rare-timeouts.md)) |
| 4. Smoke | Candidate release against the random bot, 100 pairs with openings, at the SPRT's time limits | Pull requests adding a release, before the SPRT | No crash or invalid answer, timeouts in at most 1% of games, at least 99% of the points |
| 5. Speed | Time of the search and the engine against `main`, on one machine (`speed.yml`) | Pull requests changing what the timing programs are built from | A report, not a gate: a warning when slower by more than 3% across the whole interval |
| 6. SPRT | Candidate release against the previous release, at CodinGame's speed and real limit, calibrated on each runner ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md) decision 8) | Pull requests adding a release | The test accepts the candidate as stronger, with no crash or invalid answer and timeouts in at most 1% of games |
| 6b. Full-time confirmation | Not played since [ADR 0042](adr/0042-official-time-limits-and-800-pairs.md), as the SPRT plays at full time (`CONFIRM_PAIRS=0`): the accepted candidate against the previous release at CodinGame's exact limits ([ADR 0014](adr/0014-full-time-confirmation.md)) | After the SPRT accepts | Not clearly weaker, no crash or invalid answer, timeouts in at most 1% of games; the Elo measured is recorded |
| 7. League | Each new release against its previous release, the fixed opponents and the bots nearest in rating, at the SPRT's time limits ([ADR 0038](adr/0038-incremental-league.md)). A game with a nightly league (`LEAGUE_NIGHTLY=true`) plays it every night instead, on the planner's pairings, and its release's pull request plays none ([ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md), [ADR 0050](adr/0050-league-anchor-target-and-budget.md)) | On the release's pull request, after its SPRT accepts, for a game without a nightly league; nightly for the others; the bootstrap and replays on demand | New result lines in a comment, copied into `games/<game>/league.jsonl`; or the night's lines on the branch `league-results`, reaching `main` in the weekly pull request. `LEADERBOARD.md` generated from the file; the release's faults and the results' presence are checked (the presence, not for a nightly game) |

- **Openings and pairs:** a pair plays the same start twice with seats swapped. Ultimate Tic-Tac-Toe has no random map, so the referee imposes a few random moves at the start of each pair, drawn from the pair's seed.
- **SPRT:** scored on game pairs, which handles draws; bounds of 0 and 10 Elo; 5% error rates; no verdict before 30 pairs; capped at 8,000 pairs. Bounds tighten as the bot matures.
- **Sanity checks of the pipeline itself:** on every pull request and push to `main`, CI runs an SPRT of a bot against a copy of itself (A/A test, must not be accepted), of a weaker bot against a stronger one (must be rejected) and the reverse (must be accepted), with fixed seeds.
- **Ratings:** Bradley-Terry maximum likelihood with 95% intervals, the game's first release `v001` at 0 ([ADR 0050](adr/0050-league-anchor-target-and-budget.md)). A league pairing plays 800 pairs.
- **Timing noise:** matches run one game per CPU (GitHub's runners have 4 CPUs on 2 physical cores).
- **Time limits:** every strength evaluation (smoke test, SPRT, league, local screening) plays at CodinGame's speed and real limit, calibrated on each machine and recorded with each result ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md) decision 8, [ADR 0064](adr/0064-ice-and-fire-tolerance-floor.md)). `TIME_SCALE=auto` in `evaluation.env` turns this on.

## Journal and versioning

Every experiment gets a journal entry, including failures; only experiments that pass the SPRT become versions.

- **Candidate:** a pull request that adds `games/<game>/releases/<game>-vNNN.rs` and its readable copy `games/<game>/readable/<game>-vNNN.rs`, made by `scripts/new-release.sh`. CI checks that they are the minified bundle and the bundle with comments of its bot, numbered right after the last release, that they play the same games, and that released files never change.
- **Entry:** one file per experiment in `games/<game>/journal/`, written in the experiment's pull request: the hypothesis and the change before the test, the SPRT result (posted as a comment on the pull request) after it.
- **Accepted:** the pull request is merged; a workflow tags the version (`uttt-v001`, `uttt-v002`, ...) and publishes a GitHub release with the paste-ready file and the readable copy.
- **Rejected or inconclusive:** the bot change and the release file are removed from the pull request and the entry is merged alone, so failed ideas stay on record.
- **CodinGame rank:** a version Claude submits through CodinGame's API on the owner's approval has its rank read and recorded in its entry when the ranking games end ([ADR 0047](adr/0047-codingame-api.md)); a rank the owner reports after pasting a version himself is recorded the same way ([ADR 0036](adr/0036-ranks-optional.md)).

The entry format is in each game's `journal/template.md`.

## CI/CD

GitHub Actions on free standard runners. `main` only accepts changes whose checks are green.

| Workflow | Trigger | Does |
| --- | --- | --- |
| `ci.yml` | Pushes to `main`, every pull request, by hand | The checks, per area and per game: `scripts/ci-scopes.sh` maps the changed paths to jobs; pushes to `main` and runs by hand run everything ([ADR 0029](adr/0029-ci-scoped-by-area-and-game.md)). Workspace lint and tests, each game's tests and bots (`games/<game>/ci.sh`, release checks), dependency policy, the studio (server, front end, Windows), docs and scripts; `CI passed` gathers them |
| `sprt.yml` | Every pull request | Tiers 4 and 6 for each release file added, per game. Then the league of the new release (games without a nightly league), the check `League results`, and the aggregate `SPRT passed`, which passes at once when there is no new release and no league file changed. A result is kept for the framework's code and that game's code (Markdown and `league.jsonl` left out) |
| `sprt-parallel.yml` | Called by `sprt.yml`; by hand | The SPRT of one release over `SPRT_RUNNERS` runners, for a game with more than 1 (4 for A Code of Ice and Fire, 8 for Ultimate Tic-Tac-Toe) ([ADR 0074](adr/0074-the-sprt-shares-its-pairs-between-runners.md)). By hand it tests any two releases and posts nothing |
| `speed.yml` | Pull requests to `main`, by hand | Tier 5: times the bots a pull request changes against `main` on one runner, with `scripts/speed-compare.sh`. It only reports: nothing requires it, and only a failed build or run fails it ([ADR 0029](adr/0029-ci-scoped-by-area-and-game.md), decision 7) |
| `screen.yml` | By hand (dispatched by a session) | Fixed-size runs: screenings of variants and a campaign's result ([ADR 0073](adr/0073-campaigns-judged-by-a-fixed-size-run.md)), on a number of runners or on the machines that are free and become so ([ADR 0080](adr/0080-fixed-size-runs-grow-with-the-free-machines.md); inputs in `scripts/screen.sh`) |
| `study.yml` | By hand (dispatched by a session) | A research computation too long for a session, in parts of about 20 minutes ([ADR 0076](adr/0076-experiments-leave-machines-free.md)); results go to a branch `claude/study/<run id>` (inputs in `scripts/study.sh`). Those branches have no pull request, so `prune-branches.yml` keeps them: delete them by hand once their results are in a pull request, or archive them with that workflow |
| `league.yml` | By hand only | The bootstrap and replays of the league; read-only ([ADR 0038](adr/0038-incremental-league.md)) |
| `league-replay.yml` | By hand only | A game's stored pairings played again at its current settings, in parallel; read-only ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md)) |
| `league-nightly.yml` | Every night (19:17 UTC, started hours late), and by hand | Calls `league-night.yml` for each game with `LEAGUE_NIGHTLY=true` |
| `league-night.yml` | Called by `league-nightly.yml` | One game's night, pushed to the branch `league-results`; starts `archive.yml` after new releases' games ([ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md)) |
| `league-weekly.yml` | By hand: the weekly Claude task, Thursdays 06:00 UTC ([ADR 0053](adr/0053-weekly-task-starts-the-branch-workflow.md)) | Prepares the branch `claude/league-results-<date>` from `main` with the nightly results. It opens no pull request |
| `release.yml` | Push to `main` adding a release | Tag and GitHub release with the paste-ready file and the readable copy |
| `train.yml` | By hand | Self-play in up to 20 parallel jobs, then the fit; results go to a branch `claude/train/<run id>` ([ADR 0016](adr/0016-self-play-training.md)) |
| `codingame-collect.yml` | By hand, after a submission ([ADR 0077](adr/0077-codingame-games-collected-by-hand.md)) | Our CodinGame ranking games, and test games when asked for, pushed to `claude/codingame-games` ([ADR 0058](adr/0058-codingame-collection-on-github-actions.md), skill `collect-games`). Its environment `codingame` holds the token and admits `main` only |
| `prune-branches.yml` | By hand only | Deletes finished `claude/` branches, archiving some into `claude/archive` first; lists only, unless asked to delete ([ADR 0021](adr/0021-prune-finished-branches.md), [ADR 0065](adr/0065-archive-finished-branches.md)) |
| `archive.yml` | Push to `main` adding a release, weekly (Wednesday), by hand, from `league-night.yml` | Keeps one artifact `arena-games-<game>` of arena games per game, then asks `pages.yml` to rebuild ([ADR 0031](adr/0031-arena-games-archive.md)). By hand it is a dry run unless asked otherwise |
| `pages.yml` | Push to `main` changing what the site is built from; by hand | Builds the studio and deploys it to GitHub Pages ([ADR 0030](adr/0030-studio-on-github-pages.md)); the repository's Pages source must be GitHub Actions. Pull requests never deploy |
| `pr-hygiene.yml` | Every pull request: opened, edited, new commits | Labels it by the paths it changes and checks its title ([ADR 0022](adr/0022-scopes-and-names.md)); Dependabot's are skipped, forks get the title check only |

- **Node:** the `Studio: front end` job uses the Node line written in `studio/web/package.json` (`engines`), and installs with `npm ci` ([ADR 0026](adr/0026-node-for-the-studio.md)).
- **Compiler:** every job that builds Rust uses 1.90.0, CodinGame's version ([ADR 0010](adr/0010-codingame-rust-toolchain.md)), and so does every local command, through `rust-toolchain.toml` ([ADR 0055](adr/0055-pin-rust-in-the-repository.md)).
- **Branch protection:** a ruleset on `main` requires `CI passed` (the aggregate of `ci.yml`, [ADR 0029](adr/0029-ci-scoped-by-area-and-game.md)), `SPRT passed` (the aggregate of `sprt.yml`) and `Pull request title and labels`, so a rejected release cannot be merged.
  - Each aggregate always runs and fails when a job it gathers failed, was cancelled, or was skipped although its area changed, so every job of `ci.yml`, the studio's included, and every game's SPRT is blocking through them; jobs can change without touching the ruleset.
  - It blocks direct pushes, without requiring a GitHub review: the owner approves merges in the conversation ([ADR 0006](adr/0006-human-approves-merges.md), [ADR 0023](adr/0023-chat-approved-merges.md)).
- **Compute:** standard runners only, which are free on public repositories. A game's SPRT shares its pairs between calibrated runners (`sprt-parallel.yml`); training spreads self-play over up to 20 jobs.

# Roadmap

Phases 0 to 3 built the framework and phase 4 the first real bot; phase 5 makes Claude's work more autonomous, phase 6 builds a studio to play and review games in the browser, and phase 7 adds a second game. Reaching Legend is the ongoing result of the experiment loop, not a phase. Each phase ends at a gate that CI, CodinGame or the owner can check. Game counts in the gates are proposed values.

| Phase | Scope | Gate | Status |
| --- | --- | --- | --- |
| 0. Foundations | Repository, licenses, ADRs, `CLAUDE.md`, CI skeleton, compiler target | CI green; a hello-world bot runs on CodinGame | Done (2026-10-07) |
| 1. Framework core | `Referee` trait, arena, bundler, `cg-core`; UTTT `RULES.md`, reference referee, random bot | 1,000 random-vs-random games in CI; a bundled bot plays on CodinGame | Done (2026-10-07) |
| 2. UTTT engine | Fast engine for bots, property tests, parity with the referee, rules checked against real CodinGame games | Parity on 10,000 random games; speed baseline recorded | Done (2026-10-07) |
| 3. Evaluation | Openings, smoke tests, SPRT, ratings, league, journal, releases | A/A test passes; a weakened bot is rejected by the SPRT | Done (2026-10-07) |
| 4. First real bot | MCTS `uttt-v001`, then the weekly experiment loop | v001 pasted and ranked; 3 experiments run end to end | Done (2026-10-07) |
| 5. Autonomy and workflow | Conventions, CI checks, project agents and skills, merge policy, arena and ratings | Every item below done (the owner dropped the one-week trial on 2026-10-09) | In progress (2026-10-09) |
| 6. Studio | A Lichess-style app, local and on GitHub Pages: play a friend or any release, bot against bot, review with analysis, game history | The first version works on the owner's Windows computer; every item below done | Done (2026-10-13) |
| 7. Second game | The new-game lifecycle ([ADR 0035](adr/0035-new-game-lifecycle.md)): playbook, stage skills, Ultimate Tic-Tac-Toe as the worked example; then a game the owner names, stage by stage | The owner passes each stage of that game; changes mostly inside the game folder | In progress (2026-10-13) |
| Ongoing | Iterate every game toward Legend, then up the Legend ranking | | Ultimate Tic-Tac-Toe: Legend since 2026-10-07 (`uttt-v001`, 182 of 443); 59th with `uttt-v008` (2026-10-08); current release `uttt-v018` (2026-10-16), from the NNUE plan of [games/uttt/ROADMAP.md](../games/uttt/ROADMAP.md). A Code of Ice and Fire: Legend since 2026-10-31 (`ice-and-fire-v014`, 19th of 83); 2nd of 92 with `ice-and-fire-v033` (2026-11-27) and `ice-and-fire-v034` (score 32.55, 2026-11-28); 2nd of 93 with `ice-and-fire-v035` (score 32.11, 2026-11-29), `ice-and-fire-v036` (score 32.66, 2026-11-29) and `ice-and-fire-v037` (score 33.21, 2026-11-30); 2nd of 105 with `ice-and-fire-v049` (score 36.67, the leader 37.04, 2026-12-24); 1st of 106 with `ice-and-fire-v051` (score 38.01, 2026-12-25); 1st of 114 with `ice-and-fire-v058` (score 41.89, 2027-01-02), where the owner stopped the work on this bot |

## Phase 0: foundations

- [x] Public repository `Arthur-Vat/codingame-bots` ([ADR 0002](adr/0002-public-repo.md))
- [x] Licenses `LICENSE-MIT` and `LICENSE-APACHE` ([ADR 0001](adr/0001-license.md))
- [x] Decisions recorded as ADRs 0001 to 0010
- [x] Plan moved into `docs/` (this file, [ARCHITECTURE.md](ARCHITECTURE.md), [WORKFLOW.md](WORKFLOW.md), [CODINGAME.md](CODINGAME.md))
- [x] `CLAUDE.md` with commands and guardrails
- [x] Cargo workspace targeting Rust 1.90.0 and the 2021 edition ([ADR 0010](adr/0010-codingame-rust-toolchain.md))
- [x] Hello-world bot `games/uttt/bots/first-valid` with tests
- [x] CI: format, lint, test, CodinGame compatibility, dependency policy
- [x] CI green on the Phase 0 pull request
- [x] Ruleset on `main`: require the CI checks, block direct pushes (owner, 2026-10-07)
- [x] `first-valid` pasted into CodinGame and plays a full game (owner, 2026-10-07)

## Phase 1: framework core

- [x] `games/uttt/RULES.md` from the game's statement and official source ([ADR 0005](adr/0005-first-game-uttt.md))
- [x] `cg-core`: input reader and seeded random generator for bots
- [x] `cg-arena`: `Referee` trait, match runner (timeouts, crashes, invalid answers), seat-swapped tournaments, JSON lines, summary with an Elo estimate ([ADR 0011](adr/0011-framework-structure.md))
- [x] `uttt-referee` (reference rules) and `uttt-arena`
- [x] `random` bot built on `cg-core`
- [x] `cg-bundler` and `scripts/bundle-bots.sh`; CI bundles every bot, compiles the bundles on their own and plays 1,000 games between them
- [x] CI green on the Phase 1 pull request
- [x] The bundled `random` bot pasted into CodinGame and plays a full game (owner, 2026-10-07)

## Phase 2: UTTT engine

- [x] `uttt-engine`: bitboard position, move generation without allocation, random playouts; std only, bundled into bots
- [x] Property tests on 2,000 random games and scenario tests for every rule
- [x] Parity with the reference referee on 10,000 random games (valid actions, small-board winners, points, results)
- [x] Speed baseline: about 440,000 random playouts per second on one thread ([games/uttt/guides/speed.md](../games/uttt/guides/speed.md)); CI reports it on every push
- [x] `wood` bot: perfect 3×3 tic-tac-toe, to leave Wood league, where Ultimate is not played yet
- [x] `rules-check` bot: compares CodinGame's valid actions with the engine's every turn
- [x] CI green on the Phase 2 pull request
- [x] Promoted out of Wood league with the `wood` bot (owner, 2026-10-07)
- [x] `rules-check` in Bronze: CodinGame's valid actions matched the engine's on every turn checked (owner, 2026-10-07)

## Phase 3: evaluation

- [x] Arena commands `match`, `sprt` and `league`; bots receive `CG_TIME_SCALE` when time limits are scaled
- [x] Seeded random openings imposed by the UTTT referee, the same for both games of a pair
- [x] Pentanomial SPRT with no verdict before 30 pairs; a simulation test keeps both error rates near 5%
- [x] League ratings: Bradley-Terry maximum likelihood with 95% intervals
- [x] `greedy` bot: one-move lookahead, a fixed baseline about 500 Elo above random
- [x] Releases: `scripts/new-release.sh`; CI keeps them frozen and true to their sources (`scripts/check-releases.sh`)
- [x] Workflows: SPRT of pull requests that add a release (smoke test, comment, result kept across Markdown-only pushes), GitHub release on merge, league after each release
- [x] Evaluation settings in `games/uttt/evaluation.env`; journal README and entry template
- [x] Gate, A/A test: 40 SPRTs of `greedy` against itself, 39 rejected, 1 inconclusive, none accepted; CI repeats one with a fixed seed on every push
- [x] Gate, weaker bot rejected: `random` against `greedy`, in CI on every push
- [x] CI green on the Phase 3 pull request
- [x] [ADR 0012](adr/0012-evaluation.md) accepted by the owner (2026-10-07); time scale and opening length to be revisited with the MCTS bot

## Phase 4: first real bot

- [x] `cg-search`: `Game` trait, UCT Monte Carlo tree search, time budgets from the scaled CodinGame limit or `CG_FIXED_ITERS`
- [x] `uttt-engine` implements the trait; the speed example also measures MCTS iterations
- [x] `mcts` bot: searches each turn from scratch with random playouts; exploration constant 0.5, measured about 160 Elo above 1.0
- [x] Time limits revisited with MCTS: 20 ms plus 5 ms of tolerance in evaluations, full-time calibration once the bot is strong ([ADR 0013](adr/0013-evaluation-time-limits.md))
- [x] Release `uttt-v001` through the SPRT (first experiment, E001): accepted against `greedy`, 60 wins in 60 games
- [x] v001 pasted into CodinGame and ranked (owner, 2026-10-07): promoted from Bronze to Legend on its own, 182 of 443 in Legend
- [x] Full-time confirmation of accepted candidates, set off by reaching Gold ([ADR 0014](adr/0014-full-time-confirmation.md))
- [x] E002, keeping the search tree between turns: accepted, +49.6 Elo at 20 ms and +73.3 at full time (`uttt-v002`)
- [x] Safer time budget, 82 ms of 100, after a timeout at full time on CI; only the candidate's faults fail an evaluation
- [x] E003, proving wins and losses in the tree: accepted, +31.6 Elo at 20 ms and +13.6 at full time (`uttt-v003`)
- [x] SPRT at CodinGame's exact limits for games in Legend, replacing the full-time confirmation ([ADR 0020](adr/0020-full-time-sprt-in-legend.md))
- [ ] Opening length checked with MCTS (ADR 0012), carried into the experiment loop

## Phase 5: autonomy and workflow

Planned with the owner on 2026-10-09. Goal: the owner only arbitrates. Claude plans and reviews with a strong model, implements with cheaper ones, stays within the owner's usage limits, and merges what the owner has delegated. Ultimate Tic-Tac-Toe strength work is paused meanwhile, and no training or league run is started by hand, at the owner's request; the League workflow's automatic triggers stay.

Gate: every item below done. The one-week trial of daily scheduled sessions that was the gate is dropped (owner, 2026-10-09), and so is the daily scheduled session itself (owner, 2026-10-13, [ADR 0033](adr/0033-no-daily-scheduled-session.md)).

### A. Repository refresh and conventions

- [x] Docs refreshed: READMEs, architecture, workflow and this roadmap describe the repository as it is
- [x] Leftover class-policy weights moved out of the bot's sources
- [x] Decision records carry a scope (`framework` or a game), and the index groups them by scope ([ADR 0022](adr/0022-scopes-and-names.md))
- [x] Pull request titles name their scope (a game, or a framework area); a workflow labels pull requests by the paths they change and checks titles
- [x] CI checks that indexes and status lines match the repository (releases, decision records, journal, training runs) and that relative links resolve; shellcheck and actionlint run in CI
- [x] Results written once, in the journal entry, with the journal's index and each game's table of releases generated from it (owner, 2026-12-23, [ADR 0072](adr/0072-results-once-tables-generated.md))
- [x] READMEs of one page for people, their details in guides (owner, 2026-12-24, [ADR 0075](adr/0075-one-page-readmes-details-in-guides.md)): the root README, both games and the studio, the rules in the docs check, and a hook that reminds of documents (`scripts/docs-reminder.sh`)

### B. Agents, skills and the review loop

- [x] Project agents in `.claude/agents/`: `implementer` (Sonnet 5.5) codes to a precise spec; `pr-reviewer` (Opus 5.5, Sonnet 5.5 for light reviews) reviews every pull request but small bookkeeping against the hard rules, decision records, tests, docs and privacy; `rules-reviewer` checks engine changes against the game's `RULES.md`. Claude's main session plans, splits the work and checks the results
- [x] Review depth matched to risk (after step A, 2026-10-09): documentation gets a quick check, or one light review per batch; workflows, permissions and scripts get a deep `pr-reviewer` review; bot changes get the SPRT and `rules-reviewer`. Reviewers get the diff and a checklist rather than exploring, and agents' reports stay under about 200 words. After step C (owner, 2026-10-09): agents get only the tools they need (their unused tools' descriptions cost about 40,000 tokens of context on every step), light reviews run on Sonnet, and small bookkeeping (at most about 20 lines recording decisions) gets no separate review and rides with the next pull request
- [x] Planning before dispatch: decision records and names are settled before implementers start; each spec gives examples of inputs and expected outputs; the merge order of related pull requests (stacks, shared roadmap lines) is planned up front (`land-work`)
- [x] Usage made visible (owner, 2026-10-09): CI checks that every agent declares its model and tools (`scripts/check-docs.sh`); each piece of work ended with its token use until the owner stopped usage monitoring on 2026-10-13 ([ADR 0034](adr/0034-no-usage-monitoring.md))
- [x] Agents limited by a hook (owner, 2026-10-09): `.claude/settings.json` runs `scripts/agent-guard.sh` before every agent start and refuses all but `implementer`, `pr-reviewer`, `rules-reviewer`, `game-reviewer`, `review-summarizer` (since [ADR 0043](adr/0043-game-reviews-by-haiku.md)) and the read-only built-in agents (`Explore`, `Plan`, `claude-code-guide`); CI tests the script
- [x] Running SPRTs and released files guarded by hooks (2026-12-23, owner's workflow plan): `.claude/settings.json` runs `scripts/push-guard.sh` before Bash commands, refusing a push that would cancel a running SPRT, and `scripts/release-guard.sh` before edits, refusing released, probe and calibration files on `origin/main`; CI tests both
- [x] Game reviews by Haiku agents (owner, 2026-10-23, [ADR 0043](adr/0043-game-reviews-by-haiku.md)): the tool `cg-review` with each game's review binary turns records into game files, metrics and a batch's statistics; the agents `game-reviewer` and `review-summarizer` (Haiku), allowed by the agent guard, review each game and summarize the batch; the skill `review-games` runs a batch on demand
- [x] Metrics reports (owner, 2026-10-23, [ADR 0044](adr/0044-metrics-reports.md)): about 50 metrics a side measured by `ice-and-fire-review` at every ply, a report of a large batch by code (`report`: when each metric tells the winner, the two bots compared, curves for charts), interpreted by `review-summarizer` (Haiku)
- [x] Cloud sessions install what CI uses and their image lacks (owner, 2026-10-09): `scripts/session-setup.sh`, a `SessionStart` hook, installs shellcheck at CI's version, so sessions lint scripts before they push
- [x] Skills carry the recipes that work in Claude's sessions: pull requests through GitHub's REST API, fetches with explicit refspecs (`github-api`)
- [x] Project skills in `.claude/skills/`: `land-work` (plan, dispatch, stack and merge), `review-pr`, `github-api`, `ask-decision`, `write-adr`, `run-experiment`, `deliver-release`, `training-run`, `docs-refresh` (`daily-report` removed with the daily session, [ADR 0033](adr/0033-no-daily-scheduled-session.md), and `session-usage` with usage monitoring, [ADR 0034](adr/0034-no-usage-monitoring.md)); the new-game skills in phase 7; `review-games` ([ADR 0043](adr/0043-game-reviews-by-haiku.md))
- [x] The owner approves merges in the conversation and Claude carries them out ([ADR 0023](adr/0023-chat-approved-merges.md))
- [x] No new merge policy (owner, 2026-10-09): the current one stands, with the owner approving merges in the conversation ([ADR 0006](adr/0006-human-approves-merges.md), [ADR 0023](adr/0023-chat-approved-merges.md))
- [x] `Docs and scripts` and the SPRT are required checks, so that broken docs or a rejected release cannot be merged (set by the owner, 2026-10-09; Claude's sessions cannot edit rulesets)
- [x] Decisions reach the owner in the conversation, each with options and a recommendation (`ask-decision`); when he is away, one push notification and `HANDOFF.md` say one is waiting. Answers count only in the conversation: GitHub issues were dropped after review, since Claude's sessions post under the owner's account

### C. Autonomous operation

- [x] Usage guard: the 7-day usage of the owner's plan is not readable from cloud sessions. The status line carries it (`rate_limits.seven_day.used_percentage`), but it does not run in them (tested 2026-10-09). The owner's pause switch replaces the guard: he paused the scheduled task in the Claude app when his usage ran high, and the run was kept quick and read-only; no scheduled task since 2026-10-13 ([ADR 0033](adr/0033-no-daily-scheduled-session.md))
- [x] One quick scheduled session a day, reduced from four on 2026-10-09 to spare the owner's usage: every day at 06:45, Paris time, the daily report (`daily-report`) of the day's work, areas of improvement, and hot fixes and evolutions to propose (the owner's brief, 2026-10-09). Its final message reached the owner's phone as a push notification. It changed nothing and never merged ([ADR 0023](adr/0023-chat-approved-merges.md)). Set up 2026-10-09 as the scheduled task "CodinGame bots: daily report", on Sonnet 5.5 at the owner's request. Stopped on 2026-10-13 at the owner's request: no scheduled session runs ([ADR 0033](adr/0033-no-daily-scheduled-session.md))
- [x] Sessions hand work over through `HANDOFF.md` on the standing branch `claude/handoff` (owner, 2026-10-09, [ADR 0024](adr/0024-handoff-branch.md)): read at the start of every session and updated by the sessions (its usage lines dropped on 2026-10-13, [ADR 0034](adr/0034-no-usage-monitoring.md); one page since 2026-12-23, [ADR 0071](adr/0071-one-conversation-per-topic.md))
- [x] No trial period (owner, 2026-10-09); the daily report itself was stopped on 2026-10-13

### D. Arena and ratings

Background runs stay off until the owner turns them on.

- [x] Decision record on the league and the rating model (owner, 2026-10-16, [ADR 0038](adr/0038-incremental-league.md)): Bradley-Terry over all stored pairings; each new release plays 8 opponents once (the previous release, the 5 nearest in rating, greedy and the first release), at full time, on its pull request
- [x] Results kept across runs in a file per game, never replayed, with `games/<game>/LEADERBOARD.md` generated from them (ADR 0038)
- [x] Arena: opponent choice and results file; League workflow on release pull requests with its comment and canary; the archive's new source; then the bootstrap, replaying history, on the owner's go-ahead (ADR 0038): Ultimate Tic-Tac-Toe's bootstrap replayed `greedy` and `uttt-v001` to `uttt-v018` on 2026-10-17 (League runs 39009461382 and 39029150086); canary `v009,v008`
- [x] Decision record (owner, 2026-10-21, [ADR 0042](adr/0042-official-time-limits-and-800-pairs.md)): every strength evaluation at CodinGame's exact limits in every game, no confirmation at full time, 800 pairs per league pairing, league job limit 300 minutes
- [x] Replay the leagues at full time and 800 pairs (ADR 0042): Ultimate Tic-Tac-Toe's history (124 pairings over many League runs at `stop_after_minutes` 140, #212) and A Code of Ice and Fire's league, whose 63 pairings all play at full time and 800 pairs

### E. CI, fixed checks

- [x] Speed regression check (tier 5 of the evaluation pipeline): the pull request against `main` in the same job, to cancel the runner's noise (2026-12-24, `speed.yml`: a report, not a gate)
- [x] CI scoped by area and game (owner, 2026-10-11, [ADR 0029](adr/0029-ci-scoped-by-area-and-game.md)): a pull request runs only the checks of what it changes, documentation-only ones included, behind aggregate required checks; the SPRT and the league run per game
- [x] Agentic checks stay in Claude's sessions (owner's choice, 2026-10-09): no Claude job in GitHub Actions; none runs there (checked 2026-10-13)
- [x] The docs check also verifies that the architecture lists every workflow and script (and, until ADR 0075, the README every workflow)
- [x] Shellcheck also lints the scripts' tests, `scripts/tests/*.sh` (owner, 2026-10-09)
- [x] Every workflow's failures are reported as annotations with an excerpt of the output, readable without the job's log (owner, 2026-10-11)
- [ ] Optional: commit subjects checked like pull request titles

Order: A, then B, then C and E side by side, then D.

## Phase 6: studio

Planned with the owner on 2026-10-10 ([ADR 0025](adr/0025-studio.md), [ADR 0026](adr/0026-node-for-the-studio.md), [ADR 0027](adr/0027-game-records.md)). Goal: an app in the browser, in the style of Lichess, served locally and on GitHub Pages ([ADR 0030](adr/0030-studio-on-github-pages.md)), to choose a game, play it against a friend on the same screen or against any release, watch two releases play each other, and review games with a bot's evaluation and best moves. Phase 5's step D comes after this phase, as in the plan the owner approved on 2026-10-10; the owner will decide later about leagues.

Gate: the first version (steps A to C) works on the owner's Windows computer, then every item below is done. Met (owner, 2026-10-13): the owner tried an earlier version on Windows, which worked as expected, and needs no new trial.

### A. Foundations

- [x] Decision records on the studio, Node and game records, and the commit scope `studio` (owner, 2026-10-10)
- [x] Every release replays identically with a fixed seed and iterations (tested), and each release's iteration rate can be measured

### B. Server

- [x] The arena can write game records with every turn's answers
- [x] The arena's bot processes can be driven one turn at a time, with a human in the other seat
- [x] The studio's game interface, and Ultimate Tic-Tac-Toe's adapter
- [x] The server: games and releases, play, takebacks by replay, bot against bot, the speed measurement
- [x] The history: save, list and filter, import and export files

### C. Front end, first version

- [x] Scaffold: TypeScript, React and Vite, lint, unit and browser tests, license check, CI job
- [x] Home screen of games, game and history pages, setup dialogs with an advanced mode
- [x] Ultimate Tic-Tac-Toe's board: fixed in place, playable cells slightly brighter, quiet marks on won boards, optional coordinates
- [x] Play modes: a friend with clocks, a release with think time and takebacks, bot against bot, the end-of-game block
- [x] Review: move list, playback (the whole game in 120 s at 1×), keyboard shortcuts, save and export
- [x] History page with filters and file import

### D. Analysis

- [x] The search reports moves, win, draw and loss chances and lines, with bots' moves and speed unchanged
- [x] An analysis engine built from the current code, streaming as it thinks
- [x] Analysis panel: win, draw and loss bar, top moves with lines, heatmap on legal cells, keep thinking, evaluation chart filled in the background
- [x] Side lines on the analysis board: one at a time, from an engine line or a move on the board (owner, 2026-10-13)

### E. Windows and runs from GitHub

- [x] A Windows CI job and the setup guide for Windows
- [x] Workflows that play games upload a sample of game records; the studio imports it

### F. In the browser, on GitHub Pages

Decided with the owner on 2026-10-11 ([ADR 0030](adr/0030-studio-on-github-pages.md)): the same front end also runs as a static site, with the rules and the releases compiled to WebAssembly; the local server stays.

- [x] Feasibility test: releases, referee and adapter in WebAssembly in Chromium, identical moves to native (2026-10-11)
- [x] The rules as a WebAssembly program, sharing the server's Rust code, and every release built to WebAssembly
- [x] The browser engine: bots in Web Workers, saved games in the browser, chosen when the site is served as static files
- [x] Published on GitHub Pages from `main`, with the license notices of what it bundles and the guide
- [x] Arena games: one archive per game kept as a workflow artifact, added to when a release is published and re-uploaded before it expires, shown read-only in the history ([ADR 0031](adr/0031-arena-games-archive.md), owner, 2026-10-12)

### G. Interface rework

Planned with the owner on 2026-10-12, from his trial on Windows: the game page fits the window, a finished game becomes its review on the same page, the history is a tab of each game, and a game between two bots is shown once it is played. Reworked the same day, after the first version (owner, 2026-10-12): after a game the player is offered Rematch, New game and the analysis board, the tabs are Play and History, and the review screen became the analysis board, with the engine to come in step D; and one setup menu, opened by Play, replaced the three setup dialogs.

- [x] The board fits the window, the panels match it, the new logo, an empty board before a game, the winning line, and confirmations before resigning or leaving a running game
- [x] One page per game: play, review and history in tabs; a finished game becomes its review in place
- [x] Bot against bot shown once it is played: a spinner on the board while the bots play, then the review from the first move (owner, 2026-10-12)
- [x] After a game: Rematch, New game and Analysis board; tabs Play and History; a game from the history opens on the analysis board, without engine until step D (owner, 2026-10-12)
- [x] One setup menu, opened by Play when no game is shown: the mode first (three buttons), then the opponents and the time, then an optional advanced mode (owner, 2026-10-12)

Order: A, B, C, E, then F, then the interface rework (G), then D. Later: each bot's own evaluation from future releases, more games.

## Phase 7: second game

Planned with the owner on 2026-10-13 ([ADR 0035](adr/0035-new-game-lifecycle.md)). Goal: a lifecycle every new game follows, from its statement to Legend, written once and carried by skills; then a second game, named by the owner, through its stages. Each game's progress is in its own roadmap, `games/<game>/ROADMAP.md`, with one line here.

Gate: the owner passes each stage of the second game.

- [x] Decision record on the lifecycle ([ADR 0035](adr/0035-new-game-lifecycle.md))
- [x] The [playbook](NEW_GAME.md), the templates of a game's roadmap, model and research, the shared [research notes](research/README.md), and the skills `new-game`, `game-intake`, `game-model`, `rules-check`, `game-research` and `game-retrospective`
- [x] Ultimate Tic-Tac-Toe as the worked example: its [model](../games/uttt/MODEL.md), [research note](../games/uttt/research/README.md), [roadmap](../games/uttt/ROADMAP.md) and [retrospective](../games/uttt/RETROSPECTIVE.md)
- [ ] A second game, named by the owner: [A Code of Ice and Fire](../games/ice-and-fire/ROADMAP.md) (2026-10-17), stages 5 to 9 done (referee and engine checked on CodinGame, arena and baseline bots, studio, [research](../games/ice-and-fire/research/README.md), and the `plan` bot as the approach, `ice-and-fire-v002`), stage 10 (iteration) in progress

## Outside the phases

Framework work that a game's plan needs but every game can use.

- [x] Packing data into characters: the decoder `cg-pack` for bots and the encoder `cg-packer` for tools, with round-trip tests (owner, 2026-10-14; [research note](research/utf16-packing.md)); first needed by Ultimate Tic-Tac-Toe's plan, step A
- [x] Packing data into characters: a command-line tool that writes packed data as a Rust module, and a bundled bot over 100,000 bytes and under 100,000 characters tested in CI
- [x] Decision record on minified releases (owner, 2026-10-29, [ADR 0045](adr/0045-minified-releases.md)): each new release is a minified paste-ready file and a readable copy with comments, both frozen; three levels of minification, each in its own pull request; a minified release must play exactly like its readable copy
- [x] Minifier level 1: only the whitespace Rust needs between tokens; the answers check of the two copies; the new release flow (`new-release.sh`, `check-releases.sh`, workflows, docs)
- [x] Minifier level 2: items rustc reports as never used removed, until none is left
- [x] Minifier level 3: names the bundle defines renamed to the shortest names not otherwise used
- [x] One minifier with no levels ([ADR 0046](adr/0046-one-minifier.md)): CJK names after the single letters, a short name for `self`, per-module type aliases, std paths' middle segments kept only there, no digit separators, no `allow` in the minified output; the studio uses the readable bundle; `cg-tokens` removed
- [x] Decision record on faster evaluations (owner, 2026-10-31, [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md)): the SPRT in blocks over 8 runners, screening on GitHub with one runner per variant, release pull requests without the league, a nightly league for every game with its results on the `league-results` branch, Ultimate Tic-Tac-Toe calibrated first
- [x] Arena: repeated pairings in the results file and the leaderboard, drift reported against a stored pairing; the night's planner (new bots, a precision share for the top, 20% for the others, the stop rule); its precision share chosen from the whole covariance of the ratings ([ADR 0052](adr/0052-league-precision-from-the-whole-matrix.md))
- [x] Decision record on the league's anchor and the nightly budget (owner, 2026-10-31, [ADR 0050](adr/0050-league-anchor-target-and-budget.md)): every league rated from its `v001`, a nightly target of ±10 Elo, 6 runners for 3 hours per game
- [x] Nightly League workflow on the `league-results` branch (6 runners for 3 hours per game, target ±10 Elo, the planner's default target set to 10), its weekly pull request and the archive's league sample; release pull requests without the league
- [x] Arena: per-shard seeds and a command that adds up shards and checks the SPRT's bounds; the SPRT in blocks over 8 runners in `sprt.yml`, with a simulation of its error rates and pairs played
- [x] Screening workflow, one runner per variant, dispatched by the session; skill `run-experiment` updated
- [x] Ultimate Tic-Tac-Toe calibrated: its timing bot, the probe on CodinGame through the API (12 games: a cut at 112 ms by the bot's clock, 296 of the workload's iterations a millisecond), its `evaluation.env`, the SPRT over 8 runners
- [x] Ultimate Tic-Tac-Toe's league history replayed at the calibrated settings on the owner's go-ahead (#258; ratings within about 16 Elo of scale 1's, the order unchanged), then its nightly league

## Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| CodinGame changes its Rust version | Code that builds locally fails on CodinGame | `rust-version` plus CI on 1.90.0 and the standalone compile; re-run the probe in [CODINGAME.md](CODINGAME.md) after language updates |
| Our engine differs from CodinGame's | The bot wins locally and loses on CodinGame | Parity tests, checks against real CodinGame games, dedicated tiebreak tests |
| Timing noise on shared runners | Timeouts and wrong SPRT verdicts | One game per core, A/A test in CI, time limits revisited with the first real bot ([ADR 0013](adr/0013-evaluation-time-limits.md)), CodinGame's exact limits in every evaluation ([ADR 0042](adr/0042-official-time-limits-and-800-pairs.md)) |
| Claude plan usage limits | Slower iteration | Actions does the compute; no scheduled session ([ADR 0033](adr/0033-no-daily-scheduled-session.md)); cheaper models implement |
| CodinGame rules on outside help | Problems in prize contests | Multiplayer leaderboards only, no contests ([ADR 0035](adr/0035-new-game-lifecycle.md)) |
| A release does not replay identically | A wrong takeback against that release | Each release is tested; one that fails offers no takeback ([ADR 0025](adr/0025-studio.md)) |
| npm supply chain | A harmful package in the studio's front end | Few dependencies, lockfile, `npm ci`, license check ([ADR 0026](adr/0026-node-for-the-studio.md)) |
| Projects beta not available | No single hub with an Overview | One long claude.ai conversation meanwhile ([ADR 0008](adr/0008-claude-hub.md)) |
| Claude sessions default to a newer Rust | Local checks and speed measurements differ from CodinGame's compiler | `rust-toolchain.toml` pins 1.90.0 for every local command ([ADR 0055](adr/0055-pin-rust-in-the-repository.md)); CI on exactly 1.90.0 is the judge ([ADR 0010](adr/0010-codingame-rust-toolchain.md)) |
| Public code gets copied | Others use these bots | Accepted ([ADR 0002](adr/0002-public-repo.md)) |

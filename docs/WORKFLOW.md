# Workflow

How the owner and Claude work together. The owner spends a few hours a week deciding; Claude writes all the code; CI judges every result.

## Where things happen

- **Conversation:** the owner and Claude work in a claude.ai conversation, the hub, until Claude Code Projects is available on the owner's account, then in a project named "CodinGame Bot Lab" ([ADR 0008](adr/0008-claude-hub.md)). The owner asks for work, reads results and decides there.
- **Repository:** the durable record. Decisions go into ADRs, plans into `docs/`, experiment results into the journal, reports of training runs into `games/<game>/training/`. Nothing important lives only in a conversation.
- **GitHub:** Claude opens a pull request from a `claude/` branch for every change. CI and the SPRT workflow judge it; the owner approves the merge in the conversation and Claude carries it out ([ADR 0023](adr/0023-chat-approved-merges.md)). The owner rarely needs to open GitHub for anything else; notifications for this repository are set to "Participating" to avoid duplicates.
- **CodinGame:** Claude submits a release through CodinGame's API only on the owner's approval of that release in the conversation, and records its rank in the release's journal entry when the ranking games end ([ADR 0047](adr/0047-codingame-api.md)).
  - The journal's index and a game's table of releases are generated from the entries' headers by `scripts/results-tables.sh --write` ([ADR 0072](adr/0072-results-once-tables-generated.md)). The table is in the game's `RELEASES.md` ([ADR 0075](adr/0075-one-page-readmes-details-in-guides.md)). A change of records only (a rank, a promotion) gets no pull request of its own: the next experiment's pull request carries it (the owner, 2026-12-23).
  - The owner may still paste a release himself; a rank he reports is recorded the same way, and Claude never asks him for one ([ADR 0036](adr/0036-ranks-optional.md)).
  - An experiment's bot that self-play cannot judge may be submitted as a probe, frozen in `games/<game>/probes/`, on the owner's approval of that probe; the better ranked of the probe and the release stays submitted ([ADR 0060](adr/0060-probe-submissions.md)).

## A round of work

The owner starts each round in the conversation. No scheduled session runs ([ADR 0033](adr/0033-no-daily-scheduled-session.md)), except the weekly league pull request ([ADR 0051](adr/0051-weekly-league-pull-request.md)). Our CodinGame games are fetched after each submission ([ADR 0077](adr/0077-codingame-games-collected-by-hand.md)) by a GitHub workflow with a token the owner stored ([ADR 0058](adr/0058-codingame-collection-on-github-actions.md)).

For bot strength, a round looks like this (about one to two hours of the owner's time):

1. Claude reports the results since the last round and proposes two or three experiments, or the owner describes an idea.
2. Claude implements each experiment in its own pull request; CI runs the tests and the SPRT workflow runs the smoke test and the SPRT.
3. The owner approves merging accepted candidates. A rejected one comes back reduced to its journal entry, which is merged too, so the failure stays on record.
4. When a release is published, Claude submits it and records its rank as under "CodinGame" above. The file the owner may paste is attached to its GitHub release.

Other work, such as tooling, documentation or training runs, takes the same path: a pull request from a `claude/` branch, CI as judge, the owner approving the merge. A game's roadmap says when its strength work is paused.

## A new game

The owner names each new game; it then goes through eleven stages, from intake to retrospective, and the owner decides at the end of every stage ([ADR 0035](adr/0035-new-game-lifecycle.md)). The [new game playbook](NEW_GAME.md) gives each stage's outputs, checklist and gate; the game's state is in `games/<game>/ROADMAP.md`, and skill `new-game` names the next stage. Claude does not open codingame.com: the owner pastes the statement and the other pages each stage needs.

## An experiment, step by step

The rules are in [ADR 0012](adr/0012-evaluation.md).

1. On a branch `claude/<game>-eNNN-<short-name>`, start the journal entry with the hypothesis and the change (step 2 completes it), change the bot and screen it against the current release.

   **Screening on GitHub** is the way for variants worth comparing ([ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md), decision 2). Push each variant as a commit (or a branch), then dispatch `screen.yml` (the command is in the skill `run-experiment`) with:
   - the game and the bot;
   - the variants as `NAME=REF` (names are letters, digits, `_` and `-`) and the baseline release;
   - the pairs of each variant (400 by default, at most 8,000);
   - the runners for all of them: `auto`, as for a judgement, takes the free machines and counts them again every 5 minutes, five times ([ADR 0080](adr/0080-fixed-size-runs-grow-with-the-free-machines.md); other runs count it as 14 machines for the few minutes it builds its bots, and for some seconds as 0 between a lone scout's end and the next wave, so one machine too many can be held); a number, one per 250 pairs up to 14, is refused when they do not all fit beside the other experiments (left empty, the run counts as 14 until its games start: [ADR 0076](adr/0076-experiments-leave-machines-free.md));
   - a seed (empty: the workflow run's id, so that a screening plays maps of its own, [ADR 0066](adr/0066-fresh-maps-for-each-sprt.md));
   - `arena` (empty for whole games; `early` for games cut by the game's early arena, such as Ice and Fire's duels judged at turn 12);
   - `experiment`, its name for the report, such as E131.

   The runners, calibrated as the SPRT's are, share the pairs, and the same seed gives the same games whatever their number ([ADR 0073](adr/0073-campaigns-judged-by-a-fixed-size-run.md)). A variant's ref may be older than the current tree: it is bundled with the bundler of its own tree.

   The run's step summary, its summary job's log and its annotations give each variant's Elo with its 95% interval, score, faults and answer times. A session reads them with `gh api repos/<owner>/<repo>/check-runs/<job id>/annotations`.

   **For a quick look, screen locally** instead: `scripts/screen.sh local`, or the game's arena directly. Play at CodinGame's speed and real limit, like every evaluation, with the scale and tolerance that `scripts/calibrate.sh <game>` prints for this machine ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), applied to Ultimate Tic-Tac-Toe by [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md), decision 8).

   **Then freeze it as the candidate:** `scripts/new-release.sh <game> <bot>` writes two files ([ADR 0045](adr/0045-minified-releases.md)):
   - `games/<game>/releases/<game>-vNNN.rs`, the minified bundle that is pasted into CodinGame (rustc 1.90.0 must be installed: `rustup toolchain install 1.90.0`);
   - `games/<game>/readable/<game>-vNNN.rs`, the same bundle with its comments (it may be over the size limit).

   It plays them against each other with a fixed seed and iterations (`scripts/check-minified.sh`: the same answers every turn). Point the root README's games table to the release; `scripts/results-tables.sh --write` writes the game README's current release (`scripts/check-docs.sh` checks both).

   To see what the code costs before the bundle nears the limit, `cg-bundler <package> --size-report FILE` reports where the minified bundle's characters go (the bundle is the same with or without it). `CG_SIZE_REPORT=DIR scripts/bundle-bots.sh` writes `DIR/<game>-<bot>.md` for every bot (a relative `DIR` from the repository's root).

   *Optional, for a candidate aimed at zasmu (A Code of Ice and Fire):* a test day ([ADR 0067](adr/0067-zasmu-test-days.md)), on the owner's approval of that candidate in the conversation.
   - Push the candidate's bundle in a commit. Then, early in the UTC day, dispatch `codingame-collect.yml` with `candidate_commit` (the full SHA), `candidate_path` (the bundle's path in it) and `candidate_name` (the experiment's name) (skill `collect-games`).
   - The day's 500 games against zasmu are 250 maps played by the candidate and the release in turn, stored under the candidate's name.
   - When the batch is done, `ice-and-fire-review codingame-test-day --data DIR --batch NAME` prints the land at game turn 14 and the win rate of each, and their difference over the maps both played, with 95% intervals.
   - Record the result in the journal entry, whether the candidate goes on or not: a test day never accepts a candidate, the SPRT does.

   *Optional, for a complex change: a position check before screening.* It shouldn't be systematic (the owner, 2026-12-05). Example positions are chosen carefully, then variants are tested locally. It shows that each variant plays as intended on chosen positions, not that it is stronger. To keep it free of bias:
   - Start the journal entry (step 2) now and write the check in it before running it: what each variant should do, where it should not act, how the positions are chosen, and what is measured.
   - Choose the positions by a rule written in advance. For A Code of Ice and Fire, take plies of our own CodinGame games, preferably the current release's, written as a bank by `ice-and-fire-review codingame-judge --bank FILE --players <our nickname> --release <the release>`.
   - When there are too many positions, take a sample by a rule fixed in advance (`--limit` takes an even sample; a random draw needs its seed written down). Hand-picked positions illustrate; they are not counted.
   - Keep a held-out part when the check is used to tune the variant, and report on it.
   - Add counter-examples: positions that meet every condition but one, where the variant should not act, to catch false positives.
   - Run the control (the release, or the change with its switches off) on the same positions and compare each variant with it, position by position (for A Code of Ice and Fire, the plan bot's `judge` mode at a fixed number of tries, each bot built with `--features analysis`).
   - Give every rate with its count and its denominator, and run again with fewer tries or on another sample of positions to see whether it holds.

   The screening and the SPRT still judge strength: a check never replaces or vetoes them.
2. Complete the journal entry `games/<game>/journal/ENNN-<short-name>.md` from the template: hypothesis, `short`, `screening`, change, and the line `release: <game>-vNNN`. Run `scripts/results-tables.sh --write` for the index, the game's README and its `RELEASES.md`, and open the pull request.
3. CI checks the release and its readable copy (both frozen once merged, true to the sources, playing the same games). The SPRT workflow runs the smoke test and the SPRT against the previous release, then posts the result on the pull request.

   - **Time limits:** both play at CodinGame's speed and real limit, calibrated on the runner at the start of the job ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md), decision 8), so an accepted candidate needs no confirmation at full time.
   - **Runners:** a game with `SPRT_RUNNERS` above 1 in its `evaluation.env` (4 for A Code of Ice and Fire, [ADR 0079](adr/0079-ice-and-fire-sprt-on-four-machines.md); 8 for Ultimate Tic-Tac-Toe) plays the SPRT over that many calibrated runners, in `sprt-parallel.yml` ([ADR 0074](adr/0074-the-sprt-shares-its-pairs-between-runners.md)). They claim blocks of `SPRT_BLOCK_PAIRS` (20) pairs, and the SPRT's bounds are checked after every `SPRT_CHECK_PAIRS` pairs (80). The number of runners changes how long the test takes, not the pairs it counts.
   - **A runner that fails** makes the run fail, whatever the verdict: look at why, then re-run all jobs (or start a new run, if the error says that the run has too many artifacts).
   - **One release:** such a pull request adds one release (one experiment per pull request).
   - **By hand:** the same workflow can be started between two releases to try it (`gh workflow run sprt-parallel.yml -f game=... -f candidate=... -f baseline=...`). Locally, `scripts/sprt.sh <game> <candidate.rs>` runs the same test on one machine.
   - **Seed:** every SPRT and its smoke test play maps of the candidate's own: the seed comes from a hash of the candidate's name, and the report states it. `SPRT_SEED` in the environment replaces it to play a test again on chosen maps ([ADR 0066](adr/0066-fresh-maps-for-each-sprt.md)).
   - **Game records:** with `RECORDS_DIR` set to a new or empty folder (relative to the repository root), the script keeps `RECORDS_SAMPLE` games per step (10 by default) plus every game that ended in a fault; `scripts/league.sh` does the same per pair of bots. The workflows upload them as artifacts kept 30 days ([ADR 0027](adr/0027-game-records.md)), and `archive.yml` keeps the samples of releases for the studio ([ADR 0031](adr/0031-arena-games-archive.md)).
4. **The league, once the SPRT accepts** ([ADR 0038](adr/0038-incremental-league.md)). A game with a nightly league, `LEAGUE_NIGHTLY=true` in its `evaluation.env`, skips this step, and of step 5 it keeps only the SPRT result: see "The nightly league" below.

   A second job of the SPRT workflow, `League (<game>)`, plays the new release against its previous release, the game's fixed opponents (`LEAGUE_FIXED`) and the `LEAGUE_NEAREST` bots nearest to it in rating, `LEAGUE_PAIRS` pairs each (800, [ADR 0042](adr/0042-official-time-limits-and-800-pairs.md)), at the SPRT's time limits. It takes about 3 to 3.5 hours for Ultimate Tic-Tac-Toe. A Code of Ice and Fire's depends on its bot's game length and fits the job's limit of 300 minutes only if a game averages 5.6 s or less, to be measured with the first search bot.

   It then replays the canary pairing, if the game has chosen one (`LEAGUE_CANARY`), and posts a comment with the report and the new result lines. The release's faults fail the check `SPRT passed`, with the SPRT's rule; a canary result outside its stored interval is a warning annotation and a line of the comment, never a failure. Locally, `scripts/league.sh <game> vNNN` plays the same league.
5. Claude copies the results into the pull request:
   - the comment's lines, verbatim and in order, at the end of `games/<game>/league.jsonl` (never through `jq` or anything that rewrites JSON: the seeds are 64-bit numbers);
   - the leaderboard regenerated with the command in the comment (`games/<game>/LEADERBOARD.md`), on Linux: the gate runs on `ubuntu-latest`, and the last digit of a rating could differ with another platform's math library;
   - the SPRT result into the journal entry's header, then `scripts/results-tables.sh --write`.

   Only Markdown and the results file change, so the SPRT workflow reuses its results instead of running again. Re-running a job on GitHub does test again, for a failure caused by the machine, and every run posts its result on the pull request.

   The check `League results` (`scripts/league-check.sh`, part of `SPRT passed`) fails until the results file holds a pairing of the new release and `LEADERBOARD.md` is the one generated from the file. It also runs when a pull request changes the results, the leaderboard, the journal index, the settings or the arena; a game without `league.jsonl` passes with a notice. For a game with a nightly league the check no longer asks for the release's pairings, only for a leaderboard that matches the results file.
6. **Accepted:** merged on the owner's approval; the release workflow publishes the version.

   **A gain below +15 Elo** (the SPRT's estimate) is not released alone ([ADR 0062](adr/0062-small-gains-wait-for-the-next-release.md)): its pull request stays open with `decision: waiting`, and the next experiment starts from its branch and is screened against its release file.
   - If that experiment gains, its pull request removes the waiting release and its readable copy and adds one release under the same number with both entries (the waiting one's takes `shipped_with: ENNN` in place of `release` and `decision`). Its SPRT tests the sum against the current release.
   - A failed next experiment merges its dropped entry from a branch of `main`.

   **Rejected or inconclusive:** Claude removes the release file, its readable copy and the bot change (a probe file of [ADR 0060](adr/0060-probe-submissions.md) stays), and sets `release: none` and `decision: dropped` (each entry that pointed to the release gets these again, except a waiting gain's on its own pull request). The entry is merged on the owner's approval.

For a change meant to speed a bot or an engine up, or that might slow it, `scripts/speed-compare.sh <game> [base]` times this commit against a base (by default the merge base with `origin/main`) on the same machine, and gives each figure's time ratio with its interval. It is a report, not a check ([ADR 0029](adr/0029-ci-scoped-by-area-and-game.md), decision 7): the Speed workflow (`speed.yml`) runs it on a pull request that changes what a game's timing programs are built from, and by hand (`gh workflow run speed.yml -f game=<game> [-f base=<commit>]`); nothing requires it, and a slower figure is only a warning.

### A campaign's result

A campaign stacks experiments toward one goal set at its start. When it ends, `screen.yml` judges it, once, on the owner's go-ahead ([ADR 0073](adr/0073-campaigns-judged-by-a-fixed-size-run.md)):

1. **The verdict:** 8,000 pairs of the final bot against the release the campaign started from (`variants` `final=<ref>`, `baseline` that release, no seed). Its Elo and interval are compared with the goal.
2. **Older releases, reported only:** two runs of 4,000 pairs, each against one of the two releases before the starting one, with the final bot and the starting release as variants (`final=<ref> start=<its tag>`), so that both play the same maps. The gain there is the difference between the two.

Report the three runs together, and record them in the entry of the campaign's last release. The SPRT stays the gate for merging each release.

### The league's bootstrap and replays

**Bootstrap.** The league of a game starts from a replay of its history ([ADR 0038](adr/0038-incremental-league.md), decision 8): the baseline bots and then the releases join one at a time, in order, each playing as a new release would, at the league's time limits. The canary is chosen when the bootstrap is done.

- Start the League workflow (`league.yml`) by hand with `game`, `bots` (space-separated names in order, for example `greedy v001 v002`) and `stop_after_minutes` (default 140). No bot starts after it, since a job lasts 6 hours at most: set it to 360 minus the build minus the longest bot's time. That is about 140 for Ultimate Tic-Tac-Toe at 800 pairs; for A Code of Ice and Fire, set it after measuring its first search bot's league ([ADR 0042](adr/0042-official-time-limits-and-800-pairs.md)).
- Each bot sees the lines of the bots before it, and never a release after it.
- The job writes nothing to the repository. It prints each bot's new lines between `---- new results of <bot> ----` and `---- end ----` in its log and job summary, and says which bots remain (`Stopped before <bot>: ... Next: ...`).
- Claude reads the lines from the log (skill `github-api`), copies them into `games/<game>/league.jsonl`, regenerates `LEADERBOARD.md` and opens a pull request. Then it starts the next run with the bots that remain; that run sees the committed lines only once the pull request is merged.

The same workflow replays a release after a change of the league's settings.

**Replay with the stored pairings.** A replay of the whole history at new settings may instead keep the stored pairings, so that it runs in parallel ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), decision 5, for A Code of Ice and Fire).

- Start the League replay workflow (`league-replay.yml`) by hand with `game`, `shards` (15 by default, at most 20), `pairs` (empty: `LEAGUE_PAIRS`) and `fresh`.
- It splits the pairings of `games/<game>/league.jsonl` over that many jobs (`scripts/league-replay.sh GAME SHARD SHARDS`). Each job calibrates its runner when the game's settings say so and plays its pairings again: the same two bots, the stored seed, `pairs` pairs.
- A league whose nights stored several lines for a pair of bots is replayed as a fresh league (`fresh`): only the first stored line of each pair, in either order, is played and merged, so every pair is played alike (`scripts/league-replay.sh --list` prints the lines replayed).
- A last job merges the shards in the stored order (`scripts/league-replay.sh --merge`) and prints the new file between `---- replayed league.jsonl ----` and `---- end ----` in its log, with the leaderboard in the job summary. A shard that failed leaves the merge failing: re-run the failed jobs.
- Claude replaces `games/<game>/league.jsonl` with the merged lines, regenerates `LEADERBOARD.md` and opens a pull request.

### The nightly league and the weekly branch

A game with `LEAGUE_NIGHTLY=true` (both games, [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md), decision 8) plays no league on a release's pull request. Its release merges on the SPRT, the required checks and the owner's approval. Its rating arrives overnight, on the branch `league-results`, and reaches `main` in the weekly pull request.

**The night.** `league-nightly.yml` is scheduled at 19:17 UTC, because GitHub starts this repository's scheduled runs 5 to 8 hours late, so the night lands around 00:30 to 03:30 UTC. A scheduled run skips a game whose night of the same UTC date is already on `league-results`. It calls `league-night.yml` for each such game, with `LEAGUE_NIGHTLY_RUNNERS` (6) runners for `LEAGUE_NIGHTLY_MINUTES` (180) minutes each ([ADR 0050](adr/0050-league-anchor-target-and-budget.md)). The header of `league-night.yml` and `scripts/league-night.sh` give the steps and time limits:

1. **Plan**, from `league.jsonl` on `league-results`, else on `main`: bots without games first; then 80% of the remaining budget to the pairs that shrink the top bots' intervals most ([ADR 0052](adr/0052-league-precision-from-the-whole-matrix.md)) and 20% to the other bots.
2. **Wave 1** plays the lines on calibrated runners. No line starts so late that the merge, wave 2 and the publication would not fit, and a stopped job keeps what it played.
3. **Merge and wave 2** (the nearest opponents of the releases that had their first games). A result outside a stored interval is a `League drift` warning; both lines stay. When no time remains, wave 2 waits for the next night.
4. **Publication:** commits `league.jsonl` and `LEADERBOARD.md` to `league-results` (nothing is forced) and, after a release's first games, starts `archive.yml`.

**By hand:** `gh workflow run league-nightly.yml -f game=ice-and-fire` plays one game's night and publishes it. `-f publish=false` is a dry run: it plays, merges and writes the summary, and pushes and starts nothing. A run by hand of a game that has no nightly league works only as a dry run.

The branch `league-results` holds only each game's `league.jsonl` and `LEADERBOARD.md` and is never merged; a game with no `league.jsonl` on `main` or on the branch has no night. **Trap:** after a replay of a game's history ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), decision 5) merged into `main`, delete or reset `league-results` for that game first, or the next night would take the old results.

**The weekly branch.** `league-weekly.yml` has no schedule: the weekly Claude task starts it on Thursdays at 06:00 UTC and waits for it ([ADR 0053](adr/0053-weekly-task-starts-the-branch-workflow.md)). By hand: `gh workflow run league-weekly.yml`.

- For each game whose `league.jsonl` on `league-results` is ahead of `main`'s, it pushes the branch `claude/league-results-<date>`, made from `main`, with that file and a `LEADERBOARD.md` generated from it with `main`'s journal, so that the `League results` check passes. Nothing ahead, nothing pushed. A game whose `main` results are not the beginning of the branch's is left out with a warning.
- It opens no pull request, since GitHub runs no CI on a pull request that a workflow opens with its token. The weekly Claude task opens it once the run ends and does nothing else ([ADR 0051](adr/0051-weekly-league-pull-request.md)), and the owner approves it like any other.

## Rules for every change

The hard rules and conventions of `CLAUDE.md` bind every change: branches and pull requests, approval of merges ([ADR 0006](adr/0006-human-approves-merges.md), [ADR 0023](adr/0023-chat-approved-merges.md)), one topic and one experiment per pull request ([ADR 0062](adr/0062-small-gains-wait-for-the-next-release.md) for the combined release), decisions, checks never weakened, and scopes ([ADR 0022](adr/0022-scopes-and-names.md)). Besides:

- A workflow labels pull requests by the paths they change and checks their titles.
- Finished branches are deleted ([ADR 0021](adr/0021-prune-finished-branches.md)): merged ones by GitHub on merge, the others once their content is safe by the Prune branches workflow, run by hand. Closed pull requests keep their commits, and finished branches with no pull request are archived into `claude/archive` first ([ADR 0065](adr/0065-archive-finished-branches.md)).
- When Claude reads a training run, it copies the run's `report.md` to `games/<game>/training/runs/<run>/` in the next pull request, so that the run's branch can go.

## Claude Code setup (Phase 5)

Phase 5 has been in progress since 2026-10-09. Its goal is that the owner only arbitrates and Claude moves work forward between the owner's visits. The plan, with its checklist and gate, is in the [roadmap](ROADMAP.md#phase-5-autonomy-and-workflow). In short:

- **Instructions:** `CLAUDE.md` holds the rules for every conversation. One conversation per topic, with `/clear` between topics ([ADR 0071](adr/0071-one-conversation-per-topic.md)).
- **Agents and skills:** Claude's main session plans, splits the work, checks the results and merges what the owner approved. The agents in `.claude/agents/` code, review and summarize games; the skills in `.claude/skills/` hold the steps that repeat. `handoff` keeps `HANDOFF.md` on the branch `claude/handoff` ([ADR 0024](adr/0024-handoff-branch.md)). Token use is not measured or reported ([ADR 0034](adr/0034-no-usage-monitoring.md)).
- **Merge policy:** the owner approves every merge in the conversation and Claude carries it out ([ADR 0023](adr/0023-chat-approved-merges.md)).
- **Decisions:** asked in the conversation, each with options and a recommendation; when the owner is away, one push notification and `HANDOFF.md` say one is waiting. Only answers in the conversation count. The owner learns what waits for him there and from `HANDOFF.md`.

# CodinGame platform facts

Facts the code depends on, and where each one comes from. Re-check them when CodinGame announces a language update. Game-specific facts live in each game's `RULES.md` (rules, protocol and time limits) and guides (for example [facts.md](../games/ice-and-fire/guides/facts.md) of A Code of Ice and Fire).

## Compilers

| Language | Version | Source |
| --- | --- | --- |
| Rust | rustc 1.90.0. The 2021 edition compiles; the 2024 edition was not tested. | Probe in the CodinGame IDE, 2026-10-06 |
| C++ (reference only) | GCC 11.2.0 | Same probe |

No crates are available: a bot is one file using the standard library only.

### Re-running the probe

1. Open any bot programming game on CodinGame and enter the IDE.
2. Select **Bash**, paste the script below, click **Play my code**, and read the error console:

   ```bash
   rustc --version >&2 || /usr/local/bin/rustc --version >&2
   g++ --version | head -1 >&2
   ```

3. Select **Rust**, paste the program below and play again. It prints `edition 2021 OK: 7` only if the 2021 edition is used (`try_into` is not in the 2018 prelude):

   ```rust
   fn main() {
       let x: u8 = 300u16.try_into().unwrap_or(7);
       eprintln!("edition 2021 OK: {}", x);
   }
   ```

If the Rust version changes, update together `CG_RUST` in every workflow of `.github/workflows/` that sets it (`grep -rn CG_RUST .github`), `rust-version` in `Cargo.toml`, the channel in `rust-toolchain.toml`, the bundler's `VERSION` (`crates/cg-bundler/src/prune/rustc.rs`), its std names list (`cargo run -p cg-bundler --example std-names`) and the table above; `scripts/tests/rust-version-test.sh` checks that they agree ([ADR 0055](adr/0055-pin-rust-in-the-repository.md), decision 3). Record it in a new ADR that supersedes [ADR 0010](adr/0010-codingame-rust-toolchain.md).

## API

CodinGame has a public REST API for coding agents at `https://www.codingame.com/api/v1/` ([llms.txt](https://www.codingame.com/api/v1/docs/llms.txt), read 2026-10-31). How sessions use it is [ADR 0047](adr/0047-codingame-api.md): test games freely within the limits, submissions of a release only on the owner's approval in the conversation.

- **Agent Skill:** install it in each session as llms.txt says (into `~/.claude/skills/codingame/`, outside the repository), then use skill `codingame`. It holds the endpoints, the game loop and the limits.
- **Token:** OAuth device flow; the owner opens the link the session gives him, checks the code and accepts. The session writes the link and the code in its chat message itself, never only in a tool's output, which the owner does not see (the owner, 2026-11-20). The token lives in `~/.config/codingame/token`, dies with the sandbox, and is never printed or committed. The owner lists and revokes tokens at <https://www.codingame.com/settings/tokens>. The collection workflow has a token of its own, the owner's, kept as a GitHub secret (below).
- **Bot programming puzzles** are under `/puzzles/<pretty_id>` (A Code of Ice and Fire: `a-code-of-ice-and-fire`): rules (`statement`, the owner's `league`), `stub-generator`, `test-games`, `submissions`, `progress`, `battles`, `leaderboard`, `opponents`. Rust's language id is `Rust`.
- **Test games** return a text log with every frame, our bot's stderr, each agent's stdout and the scores. Opponents: `boss`, `default`, `me`, or an `agent_id` from `opponents` (the owner's league and the lower ones). With `"opponents": ["boss"]`, our bot was agent 0 in all 7 games of 2026-10-31. Battle (ranking game) logs have no stderr.
- **Limits** for A Code of Ice and Fire on 2026-10-31 (`GET /limits?puzzle=<pretty_id>`): 120 requests a minute; test games 10 a minute, 20 per 5 minutes, 30 per 15 minutes, 80 an hour, 150 per 3 hours, 200 per 6 hours, 600 a day; submits 5 per 5 minutes, 20 per 30 minutes, 40 an hour, 100 per 5 hours. Every response carries the tightest window of each in `limits`.
- **Ranking games:** `scripts/codingame.sh fetch <game>` downloads our battles' logs and a snapshot of the top 100 of the leaderboard into a data directory (the branch `claude/codingame-games`, published only with `--push`); a rerun fetches the new games only. `batch` (a frozen release plays test games against the leaderboard's top players on fixed maps), `replay` (our ranking games replayed with a release, by opponent, seat and date) and `fetch-ids` (logs of given game ids) work the same way; the two that play do so only with `--play`, never touch the IDE and never submit ([GAME_ANALYSIS.md](GAME_ANALYSIS.md)).
  - CodinGame drops our old ranking games after a while: asked to replay one, the API answers 422, code `ERROR_548`, "Game not found". Seen in December 2026 for games that had ended 11 days earlier, while the oldest game ever replayed was 8.6 days old; its rule is not documented.
- **Submitting:** `scripts/submit-release.sh` submits a frozen release or probe (`submit`, a dry run without `--submit`, and only on the owner's approval), follows its ranking (`follow`) and records its rank in the journal (`record`).
- **Names outside ASCII compile:** `ice-and-fire-v014`, minified with CJK names and carrying rustc's dead-code warnings ([ADR 0046](adr/0046-one-minifier.md), decisions 3 and 6), compiled and played 7 test games without a timeout and was accepted at submission on 2026-10-31.

## The collection's token

The workflow `codingame-collect.yml` ([ADR 0058](adr/0058-codingame-collection-on-github-actions.md)) uses a token that is the owner's, with the scopes `challenge:read challenge:play` (it cannot submit), lasting one year, stored as the secret `CODINGAME_TOKEN` of the GitHub environment `codingame`. Sessions never hold it. Setup, once:

1. In GitHub: Settings, Environments, New environment, name `codingame`; under Deployment branches choose Selected branches, and add `main`. This keeps the secret from any run on another branch.
2. On your own computer, in a clone: `scripts/codingame-token.sh` (needs bash, curl and jq; `gh` is optional). Open the link it prints, check the code, choose a lifetime of **one year** on the page and approve. With `gh` installed and logged in, it offers (y/N) to set the secret itself; without, it writes `codingame-token.txt` (mode 600): paste its content as a new secret named `CODINGAME_TOKEN` in the environment `codingame`, then delete the file.
3. Dispatch a trial run: `gh workflow run codingame-collect.yml -f test_games=true -f max_games=2` (Actions, CodinGame collection, Run workflow, `test_games` checked, `max_games` 2). Check its job summary and the data branch `claude/codingame-games`.

Renewal: a month before the token ends (the date is in `HANDOFF.md`), or when a run fails with "CodinGame refused the token", run the helper again; the new secret replaces the old one. It runs only when started; to prevent that too, disable the workflow in the Actions page. A change to the workflow, to any workflow that names the environment `codingame`, or to `scripts/codingame.sh` gets the deep review tier.

## Compilation mode

In the past, CodinGame compiled Rust in debug mode in the IDE and in release mode only for arena submissions ([forum](https://forum.codingame.com/t/rust-release-mode-compilation/33552?page=2)). A later announcement planned release mode everywhere ([forum](https://forum.codingame.com/t/languages-update/1574/223)). On 2026-10-14 the owner's probe built under **Play my code** had `debug_assertions` off, so the IDE no longer compiles a debug build. Do not tune time management from IDE runs.

It compiles at optimization level 3: on 2026-12-31 a test game's bot read its own program there (game 957572047), whose machine code takes 689,912 bytes, as at level 3 here (690,120) and not as at level 2 (675,336).

## Submission limits

- **Code size:** 100,000 characters, not bytes. A top Ultimate Tic-Tac-Toe player's [write-up of 2026-09-20](https://tomalard.github.io/posts/fighting-for-1-in-the-ultimate-tic-tac-toe-arena/) says so, and a character outside ASCII counts as one. The owner's probe confirmed it for Rust on 2026-10-14: a bot of 95,713 characters and 125,475 bytes compiled, played in the IDE and was accepted at submission ([research/utf16-packing.md](research/utf16-packing.md#checked-on-codingame)).
  - Earlier, players reported a strict 100 kB limit ([forum](https://forum.codingame.com/t/ultimate-tic-tac-toe-puzzle-discussion/22616?page=2)).
  - `scripts/cg-check.sh` enforces 100,000 UTF-16 units, so a character above U+FFFF counts as two ([ADR 0037](adr/0037-size-limit-in-characters.md)); how CodinGame counts those is not checked.
- **One file:** the bundler (Phase 1) merges a bot and its workspace crates into one file.
- **Files:** the same write-up reports that a bot may write a file and run it. It also says that sending a compiled program this way is banned in active contests. Our bots are Rust source that CodinGame compiles.

## Processor

The owner's probe of 2026-10-14 in the Ultimate Tic-Tac-Toe IDE ([research/utf16-packing.md](research/utf16-packing.md#checked-on-codingame)) found:

- **Compiled for basic x86-64:** `cfg!(target_feature = ...)` was false for `avx2`, `fma`, `bmi2`, `popcnt` and `sse4.2`, so rustc uses only the instructions every x86-64 processor has.
- **The processor has more:** `is_x86_feature_detected!` was true for `avx2`, `fma`, `bmi2` and `popcnt`, and false for `avx512f`.

Five test games of A Code of Ice and Fire on 2026-12-31 all ran on a virtual Intel Haswell with 8 processors: 32 KB of code and 32 KB of data next to each core, 256 KB behind them, 16 MB shared. A bot whose busy code is larger than 32 KB waits for it.

A bot can therefore use AVX2 only through a function compiled for it (`#[target_feature(enable = "avx2")]`) and called after a check at run time. That call needs `unsafe`, which takes an ADR. Arena games may run on other machines than the IDE's.

## Timing

CodinGame measures a turn from when it starts sending the turn's input until it reads the bot's output. Extra time before the first input exists in practice but is not guaranteed ([CodinGame staff on the forum](https://forum.codingame.com/t/timeouts-how-do-they-work/24504/4)). Most multiplayer games give 1 s on the first turn and 50 ms afterwards, but older games differ, so each game's `RULES.md` records its own limits.

A bot must not think during the opponent's turn ("pondering"): it is strictly forbidden (the owner, 2026-10-15, in the conversation). A bot searches only between reading its turn's input and printing its answer.

### Measured in A Code of Ice and Fire

The timing bot (`games/ice-and-fire/bots/timing`, [its guide](../games/ice-and-fire/guides/codingame.md#measuring-the-time-on-codingame)) played three self-play games in the IDE on 2026-10-31, run by the owner:

- **The limit by a bot's clock is about 63 ms, not 50.** Answers held to 62, 64 and 64 ms after the turn's first line were accepted, and the games were cut at 63, 65 and 64 ms. The lowest cut, 63 ms, is what the evaluations allow for ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md)).
- **The machine is slower than ours.** Its workload ran 10.6 to 11.6 units a millisecond, with dips to 5.0 and 8.2. The same file runs at 18.9 to 22 on a session's machine and, on GitHub's runners with four games at a time, at 13.4 (AMD EPYC 7763, Intel Xeon Platinum 8573C) or 24.2 (AMD EPYC 9V45).
- **CodinGame's overhead between turns** was 15 to 30 ms late in a game and up to 370 ms early, beyond the opponent's own time.

Probe games through the API and the clocks of our past games, on 2026-12-31 ([E227](../games/ice-and-fire/journal/E227-faster-and-its-own-games.md#when-codingame-cuts-an-answer)), say more:

- **The cut comes at 62 to 66 ms by a bot's clock** when the machine does not freeze. Of 1,288 answers held to 58 to 60 ms, 5 were cut, all after a freeze.
- **Freezes are what costs games.** The machine stops a bot for more than 6 ms about once every two seconds of thinking, often for 10 to 30 ms. They come together: some games and some hours have many, most have none. An hour that begins with freezes tends to go on so.
- **Before a submission, 20 test games tell the hour.** With two freezes or more of over 8 ms among them, wait (the owner, 2026-12-31).
- **The machine's speed changes from game to game:** its clock ran at 2.6 to 3.6 GHz in 15 games, so compare the speed of two bots over many games, or with a fixed loop timed in each. Reading the clock takes some 36 ns.

These figures are this game's; another game's limit and speed are measured with a probe of its own.

### Measured in Ultimate Tic-Tac-Toe

The timing bot (`games/uttt/bots/timing`, [its guide](../games/uttt/guides/codingame.md#measuring-the-time-on-codingame)) played 12 test games against itself through the API on 2026-11-05 (game ids in `games/uttt/evaluation.env`):

- **The limit by a bot's clock is about 112 ms, not 100.** Answers held to 111 ms after the turn's first line were accepted in every game, and the games were cut at 112 to 116 ms (112 in three of them). The lowest cut, 112 ms, is what the evaluations allow for ([ADR 0048](adr/0048-ice-and-fire-codingame-speed.md), applied to this game by [ADR 0049](adr/0049-parallel-evaluations-and-nightly-league.md) decision 8).
- **The machine runs this game's workload about as fast as ours.** The workload (new searches of `uttt-v018`'s) ran a median of 296 search iterations a millisecond over 461 timed stretches, but the games' medians ranged from 256 to 377: CodinGame's machines differ between games more than in A Code of Ice and Fire's probe. The same file runs at about 290 to 300 on a session's machine with four copies at once (Intel Xeon at 2.8 GHz, 4 CPUs) and about 360 with one. Measured against A Code of Ice and Fire's workload, CodinGame is 1.6 to 1.8 times slower than a session's machine; against this one, it is not: how much slower CodinGame is depends on the work.
- **CodinGame's overhead between turns** was a median of about 20 ms (12 to 58 ms), beyond the opponent's own time.

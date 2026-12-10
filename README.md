# codingame-bots

A Rust framework to build, test, rate and improve bots for two-player [CodinGame](https://www.codingame.com) bot programming games, aiming for Legend league in each game over time. The first game is [Ultimate Tic-Tac-Toe](games/uttt/).

Every bot change is judged by CI: unit tests, a check that the bot compiles on CodinGame, and, for a new release, a statistical match (a sequential probability ratio test, SPRT) against the previous release. Every released bot is a single file you paste into the CodinGame editor (minified, with a readable copy beside it).

**Status:** phases 0 to 4 and phase 6, the studio, are done; phase 5, autonomy and workflow, is in progress. See the [roadmap](docs/ROADMAP.md).

## Games

| Game | CodinGame league | Current release | Journal |
| --- | --- | --- | --- |
| [Ultimate Tic-Tac-Toe](games/uttt/) | Legend since 2026-10-07; 59th with `uttt-v008` (2026-10-08) | [`uttt-v018`](games/uttt/releases/uttt-v018.rs) | [journal](games/uttt/journal/) |
| [A Code of Ice and Fire](games/ice-and-fire/) | Legend since 2026-10-31; 2nd with `ice-and-fire-v035` (2026-11-29) | [`ice-and-fire-v041`](games/ice-and-fire/releases/ice-and-fire-v041.rs) | [journal](games/ice-and-fire/journal/) |

## Where things are

- [`crates/`](crates/): code shared by every game. `cg-core` reads CodinGame's input and gives bots a seeded random generator and the time scale. `cg-search` is a game trait with Monte Carlo tree search. `cg-arena` is the referee trait, the match runner, the SPRT, the ratings and the command line. `cg-bundler` turns a bot and the crates it uses into one paste-ready file. `cg-pack` decodes data packed into characters, which `cg-packer` encodes. `cg-review` turns recorded games into files a reviewer reads and summarizes a reviewed batch. [`cg-bank`](crates/cg-bank/README.md) is the game-agnostic core of position banks by theme: stage files, held-out split, seeded draws, append-only labels, statistics and calibration rules.
- [`games/<game>/`](games/): everything for one game. Its rules (`RULES.md`), a readable referee, a fast engine, an arena binary, a trainer, the bots, the frozen releases, the journal of experiments, the reports of training runs, and the settings of its evaluations.
- [`studio/`](studio/): the studio, an app to play and review games in the browser (phase 6), run locally or published on GitHub Pages at <https://arthur-vat.github.io/codingame-bots/> (rules and bots in the browser as WebAssembly). Its front end is in TypeScript, React and Vite, in `studio/web/`.
- [`docs/`](docs/): architecture, roadmap, workflow, CodinGame facts, and the decision records in `docs/adr/`.
- [`scripts/`](scripts/): bundling and checking bots, making and checking releases, the SPRT, the league, pruning finished branches, studies on GitHub, checking the docs, reporting CI failures as annotations, labelling pull requests, deciding which CI checks run, and the hooks of Claude's sessions (which agents may start, the tools a cloud session installs).
- [`.claude/`](.claude/): Claude's project agents (implementer, reviewers) and skills (the procedures that repeat).
- [`.github/workflows/`](.github/workflows/):
  - `ci.yml`: format, lint, tests, bot checks, dependency licenses, docs and scripts, the studio; each runs only for the areas and games a pull request changes ([ADR 0029](docs/adr/0029-ci-scoped-by-area-and-game.md)).
  - `screen.yml`: screening of variants of one bot (given as refs) against a release, one calibrated runner per variant and shard, dispatched by a session; the results are in the run's summary and annotations ([ADR 0049](docs/adr/0049-parallel-evaluations-and-nightly-league.md), decision 2).
  - `sprt-parallel.yml`: the SPRT of one release played in blocks over the game's calibrated runners (8 for A Code of Ice and Fire), called by `sprt.yml` ([ADR 0049](docs/adr/0049-parallel-evaluations-and-nightly-league.md), decision 1); it can also be started by hand between two releases.
  - `sprt.yml`: smoke test and SPRT of each new release, then, for a game without a nightly league, its league, with a check that the results and the leaderboard are in the pull request ([ADR 0038](docs/adr/0038-incremental-league.md), [ADR 0049](docs/adr/0049-parallel-evaluations-and-nightly-league.md)).
  - `league.yml`: the league's bootstrap and replays, started by hand.
  - `league-replay.yml`: the whole league played again at new settings, in parallel jobs, started by hand ([ADR 0048](docs/adr/0048-ice-and-fire-codingame-speed.md)).
  - `league-nightly.yml`: every night, each game with a nightly league plays its night through `league-night.yml` (one call per game, its own runners); the results go to the branch `league-results` ([ADR 0049](docs/adr/0049-parallel-evaluations-and-nightly-league.md), [ADR 0050](docs/adr/0050-league-anchor-target-and-budget.md)).
  - `league-weekly.yml`: started every Thursday by the weekly Claude task, a branch `claude/league-results-<date>` made from `main` with the results of `league-results`, for the weekly pull request.
  - `release.yml`: a GitHub release for each new release file.
  - `train.yml`: self-play and training, started by hand.
  - `study.yml`: a research computation too long for a session (one of `scripts/study.sh`'s studies), split over runners and dispatched by a session; the results go to a branch `claude/study/<run id>`.
  - `prune-branches.yml`: by hand, archives and deletes finished `claude/` branches (ADR 0065).
  - `codingame-collect.yml`: every 3 hours, fetches our CodinGame ranking games and plays the day's test games, with the owner's token kept as a secret (ADR 0058).
  - `archive.yml`: keeps each game's arena games in one artifact, and rebuilds the site ([ADR 0031](docs/adr/0031-arena-games-archive.md)).
  - `pr-hygiene.yml`: labels each pull request and checks its title.
  - `pages.yml`: publishes the studio as a static site on GitHub Pages from `main`.

## Documentation

- [Architecture](docs/ARCHITECTURE.md): components, evaluation pipeline, journal, CI
- [Roadmap](docs/ROADMAP.md): phases, gates, risks
- [Workflow](docs/WORKFLOW.md): how work is proposed, judged and approved
- [New game playbook](docs/NEW_GAME.md): the stages a new game goes through
- [CodinGame platform facts](docs/CODINGAME.md): compiler version, limits, how to re-check them
- [Game analysis](docs/GAME_ANALYSIS.md): CodinGame games recorded, rebuilt and analysed (designed, not built)
- [Decision records](docs/adr/)

## Development

The workspace targets Rust 1.90.0 with the 2021 edition, the compiler CodinGame uses. `rust-toolchain.toml` pins it for local work as CI does ([ADR 0055](docs/adr/0055-pin-rust-in-the-repository.md)): rustup installs it on the first `cargo` command.

```sh
scripts/check.sh                       # the checks CI runs for this branch's changes (--all: every check)
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/bundle-bots.sh                 # every bot -> target/cg/<game>-<bot>.rs
scripts/cg-check.sh target/cg/*.rs     # size and standalone compile of each bundle
scripts/check-determinism.sh uttt      # every release replays identically; iteration rates
scripts/check-docs.sh                  # indexes, status lines, links, and lists of workflows and scripts
```

To play bots against each other locally, see [games/uttt/README.md](games/uttt/README.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

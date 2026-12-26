# codingame-bots

Bots that play two-player [CodinGame](https://www.codingame.com) games, and the tools that make them stronger, in Rust. The goal is CodinGame's highest league, Legend, in each game.

A bot is one file that you paste into CodinGame's editor. Everything around it is here: the rules of each game, an arena where bots play each other, a studio to watch them, and a journal of every idea tried.

## Games

| Game | On CodinGame | Current release |
| --- | --- | --- |
| [Ultimate Tic-Tac-Toe](games/uttt/README.md) | Legend since 2026-10-07; 59th with `uttt-v008` (2026-10-08) | [`uttt-v018`](games/uttt/releases/uttt-v018.rs) |
| [A Code of Ice and Fire](games/ice-and-fire/README.md) | Legend since 2026-10-31; 1st with `ice-and-fire-v052` (2026-12-25) | [`ice-and-fire-v053`](games/ice-and-fire/releases/ice-and-fire-v053.rs) |

Each game's page says how its bot plays.

## How a bot gets better

1. An idea becomes an experiment, with a page in the game's journal.
2. The new bot plays the current one, at CodinGame's speed, until the difference is clear or shown to be too small.
3. If it is stronger, it becomes the next release. If not, the journal keeps what was learned.

GitHub's machines play the games and judge every change. Claude writes the code; the owner decides ([how](docs/WORKFLOW.md)).

## Try it

**In the browser:** play against the bots, or watch them, in the [studio](https://arthur-vat.github.io/codingame-bots/).

**On your machine,** with [Rust](https://rustup.rs): each game's page has the commands of a first match. To check a change, as GitHub would:

```sh
scripts/check.sh
```

## Where things are

| Folder | What it holds |
| --- | --- |
| [`games/`](games/) | One folder a game: rules, bots, releases, journal |
| [`crates/`](crates/) | The code that every game shares: arena, search, bundler |
| [`studio/`](studio/README.md) | The app to play and watch games |
| [`docs/`](docs/) | How the project works |
| [`scripts/`](scripts/) | Checks, tests of strength, releases |

## Read more

| About | Page |
| --- | --- |
| Every part, script and automatic workflow | [Architecture](docs/ARCHITECTURE.md) |
| What is done and what comes next | [Roadmap](docs/ROADMAP.md) |
| How work is proposed, judged and approved | [Workflow](docs/WORKFLOW.md) |
| What a new game goes through | [New game](docs/NEW_GAME.md) |
| CodinGame's compiler, limits and speed | [CodinGame facts](docs/CODINGAME.md) |
| How recorded games are analysed | [Game analysis](docs/GAME_ANALYSIS.md) |
| Why things are as they are | [Decision records](docs/adr/README.md) |

## License

[Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option. Any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

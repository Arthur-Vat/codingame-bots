# The studio

An app in the browser to play against the bots, watch two of them, and review games, in the style of Lichess. It knows [Ultimate Tic-Tac-Toe](../games/uttt/README.md) and [A Code of Ice and Fire](../games/ice-and-fire/README.md).

It exists in two forms that behave the same:

- **A public site**, where the rules and the bots run in the visitor's browser. It has no accounts and sends nothing anywhere.
- **A local app**, with a small server that compiles the bots and plays them at full speed.

## What you can do

- **Play:** a friend on the same screen, or any released bot, with clocks.
- **Watch:** two bots of your choice, played back at the speed you want.
- **Review:** go back through any game with a slider. In A Code of Ice and Fire, action by action, beside a bar that says who is ahead. In Ultimate Tic-Tac-Toe, also try other moves, and see the best ones and the chances to win.
- **Keep:** save, export and import games, and open those of the arena.

## Try it

**In the browser:** <https://arthur-vat.github.io/codingame-bots/>.

**On your machine,** with Rust and Node 22, from the repository's root ([on Windows](guides/server.md#running-the-studio-on-windows)):

```sh
(cd studio/web && npm ci && npm run build)
cargo run --release -p studio
```

Then open <http://127.0.0.1:8411/>.

## How it is built

A front end in TypeScript and React shows the games and knows no rule. It asks an engine: the local server, or the same Rust code compiled to WebAssembly in the browser. The game's own referee judges every move, so the app and the arena play by the same rules. A new game adds an adapter and a board.

## Read more

| About | Page |
| --- | --- |
| Every screen and button | [guides/app.md](guides/app.md) |
| Running the local server, on Windows too, and its API | [guides/server.md](guides/server.md) |
| The front end: commands, checks, dependencies | [guides/frontend.md](guides/frontend.md) |
| The two engines, and the rules in WebAssembly | [guides/engines.md](guides/engines.md) |
| The published site, its licenses and its isolation | [guides/pages.md](guides/pages.md) |
| The analysis program's protocol | [guides/analysis.md](guides/analysis.md) |
| Adding a game | [guides/games.md](guides/games.md) |
| Saved games, and games from the arena and GitHub | [guides/records.md](guides/records.md) |
| Why it is so | records [0025](../docs/adr/0025-studio.md) (the studio), [0026](../docs/adr/0026-node-for-the-studio.md) (Node), [0027](../docs/adr/0027-game-records.md) (game files), [0030](../docs/adr/0030-studio-on-github-pages.md) (the site) |

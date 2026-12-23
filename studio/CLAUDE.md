# studio

A local app to play and watch games, also published on GitHub Pages. Start with [README.md](README.md). The root `CLAUDE.md` still applies.

## Where things are

- `web/`: the front end (TypeScript, React, Vite). `web/src/engine/` is the browser engine; `web/src/games/` the board renderers; `web/e2e/` the browser tests.
- `server/`: the local server (crate `studio`).
- `core/`: request checks, sessions, history (crate `studio-core`).
- `rules/`: the rules program, built to WebAssembly (crate `studio-rules`).
- `game/`: the trait each game's adapter implements (crate `studio-game`).
- The adapters are in `games/<game>/studio/`.
- WebAssembly build: `scripts/build-studio-wasm.sh` (`npm run wasm` in `web/`).

The studio reads releases from `games/<game>/releases/`, which `.ignore` hides from searches: name the folder or a file as the path to search them.

## Where to look

| Question | Document |
| --- | --- |
| Front end, two engines, API, how a game plugs in | [README.md](README.md) |
| Decisions | ADRs [0025](../docs/adr/0025-studio.md), [0030](../docs/adr/0030-studio-on-github-pages.md), [0032](../docs/adr/0032-analysis-engine.md) |

## Commands and tests

```sh
cargo run --release -p studio
cargo test -p studio -p studio-core -p studio-game -p studio-rules
# in studio/web
npm ci
npm run format:check && npm run lint && npm run typecheck
npm test
npm run e2e
```

`npm test` and `npm run e2e` need the WebAssembly files (Rust with the `wasm32-wasip1` target); `npm run e2e` builds them first. `scripts/check.sh` runs the Rust side; CI runs the front end.

## Traps

- The server's engine and the browser's engine behave the same: change both in one pull request ([README.md](README.md), "Two engines").
- Make the lockfile with npm 11, not npm 10 ([README.md](README.md), "Dependencies").
- A baseline bot's code change is played only after the server restarts (same, "Running the server").

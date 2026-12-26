# 0032. Analysis: one program per game, run as WebAssembly in the page or natively by the local server

- Status: accepted (owner, 2026-10-13); decision 5 completed and decision 6 superseded by [0082](0082-no-analysis-board.md)
- Date: 2026-10-13
- Completes: [0025](0025-studio.md), decision 6; [0030](0030-studio-on-github-pages.md), decision 2
- Scope: framework

## Context

[ADR 0025](0025-studio.md), decision 6, says that analysis comes from an engine built from the current code with the latest release's settings, which reports the best moves, the win, draw and loss chances and the expected lines as it thinks. It lets code that ends up in bots gain read-only reporting only if bots play identical moves for a fixed seed and iterations and keep their speed. [ADR 0030](0030-studio-on-github-pages.md) added a second engine, in the browser, for the site on GitHub Pages, and asks each feature, analysis included, to work with both engines.

The bundler copies a bot's crates into one file, which CodinGame limits to 100 kB ([CODINGAME.md](../CODINGAME.md)); code that a bot carries without running takes room from future bots. The local server answers each request in one buffered response, and the front end polls the server for the state of a game. The browser engine runs each release in a Web Worker as a WASI program, and the rules as a WASI program.

On 2026-10-13 the owner approved the plan of phase 6's step D: the analysis engine is built as WebAssembly and runs in the page, the local server's route comes second, the engine uses the current code with the latest release's settings rather than the bot that played the game, and an evaluation chart is filled in the background. The same day the owner chose 50,000 iterations per position for the chart, asked that the decision name no game, and that bots carry none of the analysis code ("Will my submitted bot grow? I don't want it").

## Decision

1. **Each game that offers analysis has one analysis program, `games/<game>/analysis`.** It is built from the game's current code with the settings of its latest release, and it is a library with a small command around it. All games speak one protocol, written in `studio/README.md`: one JSON request (the moves played from the start, a number of iterations, how often to report) gives JSON lines, one report per step, each with the moves the search tried, their visits, win, draw and loss chances for each seat and their lines, until it has run the iterations, proved the position or filled its tree; a finished game gets one report, its result.
2. **Bots carry none of the analysis code.** A search that bots share may gain what analysis needs (reports, thinking on, counting draws) only behind a Cargo feature that the analysis programs enable. The bundler drops what that feature marks, so a bot bundled from the current code is the same file as without it, and plays the same moves at the same speed (ADR 0025, decision 6).
3. **In the browser engine, the program runs as WebAssembly in a Web Worker.** It is compiled for `wasm32-wasip1`, like the rules and the releases, and each request runs in a fresh instance in its own worker; stopping, or moving to another position, ends the worker.
4. **The local server runs the same library natively.** It links each game's analysis library and runs one request per thread, so that the local server needs no WebAssembly. Both engines answer the same routes (`POST /api/analysis` starts a request, `GET /api/analysis/<id>` gives its latest report, `DELETE /api/analysis/<id>` stops it), and a request nobody reads for a while stops by itself.
5. **The evaluation chart searches each position for a fixed number of iterations, with a fixed seed.** It searches 50,000 iterations per position with a fixed seed, in the background while the analysis board is shown; the same game gives the same chart every time on one engine.
6. **Analysis runs on the analysis board only.** It never runs while a game is being played, so that it cannot help a human against a bot or slow the bots down.

## Consequences

- A new game gets analysis by adding its analysis crate and registering it with the studio; the front end does not change.
- The analysis follows the code, not a release: when a new release changes the settings, the analysis program must change with it. Each program has a test that fails when its settings differ from its game's latest release.
- Shared search code gains lines that only the analysis compiles; the bundler's convention for them must be written in `CLAUDE.md` and `crates/cg-bundler`.
- Analysis in the browser is slower than natively; the reports say how many iterations they come from.
- The native and WebAssembly builds may round some arithmetic differently, so the server and the browser can give slightly different numbers for the same position.

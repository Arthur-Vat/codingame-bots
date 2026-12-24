# studio

A local app in the owner's browser, in the style of Lichess: choose a game, play a friend or a bot (any release or baseline bot), watch two bots, and analyse games with a bot's evaluation and best moves. It runs from its own server, or as a public static site on GitHub Pages with the rules and bots in the browser. Decisions: [ADR 0025](../docs/adr/0025-studio.md) (the studio), [0026](../docs/adr/0026-node-for-the-studio.md) (Node and npm), [0027](../docs/adr/0027-game-records.md) (game records), [0030](../docs/adr/0030-studio-on-github-pages.md) (GitHub Pages). Plan: phase 6 of the [roadmap](../docs/ROADMAP.md).

**Contents**

- [On GitHub Pages](#on-github-pages) · [What the app does](#what-the-app-does) · [The analysis board](#the-analysis-board)
- [Front end](#front-end) (commands, checks) · [Two engines](#two-engines) · [Isolation](#isolation)
- [The analysis program](#the-analysis-program) (protocol)
- [Dependencies](#dependencies) · [How a game plugs in](#how-a-game-plugs-in)
- [Running the server](#running-the-server) · [API](#api) · [Analyses](#analyses)
- [Saved games](#saved-games) · [Arena games](#arena-games) · [Games from GitHub runs](#games-from-github-runs)
- [The rules in WebAssembly](#the-rules-in-webassembly) · [Running the studio on Windows](#running-the-studio-on-windows)

## On GitHub Pages

Published at <https://arthur-vat.github.io/codingame-bots/>. Anyone with the link can use it. It has no accounts, sends nothing anywhere (it only downloads the site's own public files), stores nothing outside the visitor's browser, draws its own boards and copies nothing from CodinGame.

- **First visit.** The page reloads once by itself (see [Isolation](#isolation)).
- **Browsers.** Tested in Chromium (Chrome, Edge). Others should work with cross-origin isolation and module Web Workers; Firefox and Safari have not been tested.
- **Saved games** stay in that browser (see [Two engines](#two-engines)). To keep one, press Export file; "Load game files" in the History tab imports it again, here or with the local server.
- **Deployment.** The [Pages workflow](../.github/workflows/pages.yml) redeploys from `main` when something the site contains changes, and by hand from the Actions tab. Pull requests never deploy: CI builds the same site and runs `npm run notices`.
- **The owner's one-time setting** (Claude's sessions cannot make it): **Settings → Pages → Build and deployment → Source: GitHub Actions**. Until then the deployment fails.

### Licenses

The "Licenses" link at the foot of the home page opens `THIRD-PARTY-NOTICES.txt`: the licenses of the bundled npm packages (Vite included, since it adds module preload helpers), Rust crates, Rust standard library and wasi-libc ([ADR 0030](../docs/adr/0030-studio-on-github-pages.md), decision 7). Beside it, `rust-library-copyright.html` is Rust's own notice, copied unchanged from the toolchain.

- wasi-libc's license files are not in the toolchain: they are kept in `web/scripts/licenses/wasi-libc/`, from a named commit.
- `npm run notices` (in `web/`, after `npm run build`, with Rust installed) writes both into `dist/`. It fails on a package or crate without a license file, or a missing toolchain notice or license text.
- `npm run build` alone needs no Rust, so with the local server the link is a 404 unless `npm run notices` was run too.

## What the app does

Ultimate Tic-Tac-Toe and A Code of Ice and Fire are playable, in three modes: **Human vs human** (same screen), **Human vs bot** and **Bot vs bot**.

- **Setup menu** (**Game setup**). Clocks, the bot (the latest release by default, else the first baseline bot), your side, the think time. Two bots: X defaults to the latest release, O to the second latest (else the second baseline bot). **Advanced mode** adds the seed and a think time per bot. It warns that Start ends a game in progress.
- **Clocks** of human seats (minutes plus increment) run in the front end, which ends the game on a timeout. Resign asks for a second click.
- **Looking back.** The move list and ← → Home End show earlier positions; input is accepted on the latest one only.
- **Bot vs bot** is not shown while it is played: the board stays empty, with "Playing…", and no move, result or time appears. It is seen once over, opening paused on its first move.
- **After a game**, it stays in the Play tab with a playback bar (speeds 0.25× to 4×; the whole game lasts 120 s at 1×), Save, Export file, and **Rematch** (same settings, new seed), **New game** and **Analysis board**.
- **Tabs.** Each game has one page: **Play** (`#/game/<game>[/<session>]`) and **History** (`#/game/<game>/history[/arena]`). The Play tab stays alive while hidden, so the game goes on (bots, clocks, timeouts).
- **Phones** (800 px wide or less): the Play tab is one screen that never scrolls. The page installs on the home screen as a full-screen app.

### History tab

"My games" lists the game's saved games with filters (release, result, source, dates) and, per game, Analysis board, Export and Delete. Arena games are a second set ([Arena games](#arena-games)). "Load game files" adds several `.json` files and reports how many were imported, already there, or refused, with the reasons (unzip a workflow artifact first). "Open a file" shows one file on the analysis board without saving it.

**Trap: seeds.** A record's seed is an unsigned 64-bit number, and JavaScript rounds past 2^53. So the front end never parses a record to write it again:

- Export saves the record's text byte for byte.
- "Load game files" checks the file is JSON and sends its text unchanged, so the engine judges the file as written (a seed written `7.0`, or a key given twice, is refused).
- The seed shown in the info card is read from the source text (an older browser without that shows the rounded number).

### A Code of Ice and Fire

Its adapter is `games/ice-and-fire/studio` ([ADR 0039](../docs/adr/0039-ice-and-fire-maps-and-studio.md), decision 4; [ADR 0069](../docs/adr/0069-ice-and-fire-human-play-free-turns.md)). A turn is any combination of commands, which cannot be listed, so a human's turn is a free answer line checked by a preview (see [How a game plugs in](#how-a-game-plugs-in)). Its sides are named Red and Blue. It has no analysis program. Releases and the plan bot honour the think time; baseline bots play at their own speed.

The **turn editor** (code in `web/src/games/ice-and-fire/`):

- Click a unit that can move, then a cell, to add `MOVE id x y`. Click elsewhere for training or building; a button is disabled when the previewed gold is short.
- After every change the whole list goes to `POST /api/sessions/{id}/preview` (one request at a time, older answers dropped). The board shows the previewed position, and each row shows ✓ or ✗ with the referee's reason.
- A refused action stays until deleted. End turn (or Enter) sends only the accepted commands; an empty list sends the wait after a confirmation.
- Keys: arrows move a cell cursor, Enter clicks, 1 2 3 pick the training level, Escape unselects, Ctrl+Z or Backspace undoes.
- The costs shown before a click come from `games/ice-and-fire/RULES.md`; everything else comes from the preview.

## The analysis board

A separate view of a game, `#/game/<game>/analysis/<kind>/<id>`, where `<kind>` is `session` (a game played in this page, only once over: a hand-typed address of a running game shows no move), `saved`, `file` (loaded in the browser) or `arena`. Any other address under `analysis` is the home page. It is read-only except for side lines. **Rematch** and **New game** appear only for a game just played that the Play tab still holds.

### Side lines

- The board shows one side line at a time, for a game with a renderer and `actionTexts` / `moveCells` in the registry and one acting seat per turn. The engine is not needed.
- A move other than the game's next one, or a clicked engine line, starts or extends a side line. Playing inside it drops the moves after the cursor.
- Frames come from the rules (`POST /api/view` with a record of the game up to the frame plus the side line's moves), one request at a time.
- A side line stops at 200 moves in all, the game's turns included. It is not saved, exported or put in the address.

### The engine

Both engines behave the same, through the routes in [API](#api). The engine works only on the analysis board, never on the Play tab or during a game ([ADR 0032](../docs/adr/0032-analysis-engine.md), decision 6), and only for a game whose `analysis` flag in `GET /api/games` is true. It is on by default.

- It thinks about 2 seconds per position (counted from when the request was accepted), then stops. **Keep thinking** removes the limit until pressed again (**Stop**), the node limit or a proven position; it is forgotten when the position changes.
- The panel shows the best line (or 3), each with the side ahead and its win chance; clicking a line explores it as a side line. A win, draw and loss bar, a **Heatmap of best moves** (off by default) and an **evaluation chart** go with it.
- The chart is X's win chance after each frame: one analysis at a time, 50,000 iterations each with seed "1" ([ADR 0032](../docs/adr/0032-analysis-engine.md), decision 5), cached per game. A failed position is retried once, then the chart stops and the panel says why.
- At most 2 analyses run at once (the live one and the chart's), under the routes' limit of 4.

Settings are kept in `localStorage`: `studio.analysis.on`, `studio.analysis.heat`, `studio.analysis.lines` (`1` or `3`), and board themes under `studio.theme.<game>.pieces` and `.board`.

The page knows no game: `web/src/games/registry.ts` turns a move's answer text into the renderer's cell (`moveCells`; `uttt`: "r c"). A request for the position on frame `i` holds the turns up to `opening_turns + i`, each as its answer's lines joined by a newline.

## Front end

TypeScript, React and Vite, in `studio/web/`. It needs npm and Node 22 (the `engines` field of `web/package.json`, which CI follows). Run everything from `studio/web/`:

```sh
npm ci                  # install the locked dependencies
npm run dev             # the app, with reload, at http://localhost:5173 (/api goes to the server on port 8411)
npm run build           # type check, then the production build in dist/
npm run preview         # serve the production build as static files: the browser engine
npm run wasm            # build the rules, releases and baseline bots to WebAssembly
```

The checks, all run by the `Studio: front end` job of CI:

```sh
npm run licenses        # every package of the lockfile has an allowed license (licenses.json)
npm run format:check    # Prettier (npm run format fixes)
npm run lint            # ESLint
npm run typecheck       # TypeScript
npm test                # unit tests (Vitest)
npm run e2e             # browser tests (Playwright, Chromium); builds the WebAssembly files and the app, and serves it
```

To work against the real server, run `cargo run --release -p studio` in one terminal and `npm run dev` in another.

- The browser tests need no server. Most mock the API (their pages are told to use the server's engine, see [Two engines](#two-engines)). `e2e/browser-engine.spec.ts` runs the browser engine with real bots on the production build.
- `npm test` and `npm run e2e` need the WebAssembly files, so Rust with `rustup target add wasm32-wasip1`. `npm run e2e` builds them first (CI sets `E2E_PREBUILT=1` to use what it built earlier, `playwright.config.ts`); `npm test` fails and says to run `npm run wasm`. `npm run build` needs no Rust.
- `npm run wasm` is a bash script (`scripts/build-studio-wasm.sh`): on Windows use Git Bash or WSL. The local server needs none of this.
- The first `npm run e2e` on a computer needs `npx playwright install chromium`.

## Two engines

The front end calls one API (the routes below) with two engines behind it ([ADR 0030](../docs/adr/0030-studio-on-github-pages.md)). **They keep the same behaviour: a change to one is made to the other in the same pull request.**

- **The server's engine**: `fetch` to the local server: native bots, saved games on disk.
- **The browser engine** (`web/src/engine/`): the same routes, JSON shapes, status codes and error bodies, answered in the page:

| File | Role |
| --- | --- |
| `routes.ts` | the router |
| `rules.ts` | calls `wasm/rules.wasm`, a fresh instance for each request |
| `sessions.ts` | mirrors the server's sessions (takebacks restart and replay each bot; a generation counter cancels a stale bot turn) |
| `bot.ts`, `botWorker.ts` | run a release in a Web Worker, its stdin blocking on a `SharedArrayBuffer` |
| `analyses.ts`, `analysisWorker.ts` | the analyses; each runs `wasm/<game>/analysis.wasm` as a WASI command in a Web Worker (no shared memory); stopping one terminates its worker |
| `speed.ts` | measures a release's speed for "fixed" mode (the release against itself, 3000 iterations, seed 1) |
| `storage.ts`, `wasi.ts` | saved games; our own small WASI layer |

**How the engine is chosen.** At start-up the page asks `GET /api/games`: a 200 answer that is a JSON array means the server is there; anything else means the browser engine. The top bar shows which. For diagnosis, `localStorage['studio.engine'] = 'server'` or `'browser'` forces one. With `npm run dev` and no server, the page uses the browser engine (which needs `npm run wasm`), and a development build warns in the console and in a notice on every page.

**Where the browser engine keeps data**, for that browser, computer and site only:

- saved games in IndexedDB (database `studio`, store `games`; the record text exactly as saved);
- measured speeds in `localStorage` (`studio.speed.v1`, by release name and SHA-256 of its `.wasm`).

Clearing the site's data deletes the saved games, so export what matters. They are separate from the local server's until exported and loaded. Without IndexedDB, saving and the history answer 409 and playing still works.

**What differs from the server.**

- Bots run about 1.3 to 1.45 times slower in WebAssembly, so they play a little weaker at real time limits; fixed-iteration play is unaffected.
- A release or baseline bot that does not compile to WebAssembly is not offered.
- Speeds are measured in the browser, not read from the server's `speed.json`.

## Isolation

A bot reads its input with a blocking read on a `SharedArrayBuffer`, which browsers allow only on a cross-origin isolated page (`Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`).

- The dev server sets those headers.
- A static host that cannot (GitHub Pages, `npm run preview`) is helped by `public/coi-sw.js`, our service worker that adds them to same-origin responses: the first visit registers it and reloads once (a `sessionStorage` key stops a second reload). Nothing is loaded from another origin.
- Where the page cannot be isolated (no service worker, such as some private windows), games between people, the history and the analysis board work; a game with a bot is refused: "This browser does not let bots run on this page (cross-origin isolation is unavailable)".

## The analysis program

Each game has at most one, `games/<game>/analysis` ([ADR 0032](../docs/adr/0032-analysis-engine.md)): a library with a small command, built from the current code with the settings of the latest release (a test fails when they differ). Ultimate Tic-Tac-Toe's is `uttt-analysis` ([README](../games/uttt/README.md)).

- The command reads all of stdin, writes the answer on stdout (flushed line by line), and exits 0 after a report or an error line.
- The library is `analyse(request, emit)`: `emit` gets each line without its newline, and nothing follows a line for which it returns false. `analyse_with_stop(request, emit, stop)` also asks `stop` before each step of at most 1000 iterations and ends with no further line when it says true.
- The browser runs it as WebAssembly; the local server links it and runs it natively on a thread (see [Analyses](#analyses)).

A request is one JSON object:

```json
{
  "moves": ["4 4", "4 3"],
  "iterations": 1000000,
  "report_every": 20000,
  "depth": 10,
  "seed": "1"
}
```

| Field | Default | Range | Meaning |
| --- | --- | --- | --- |
| `moves` | required | at most 200 entries | the turns from the start, openings included, each the player's answer (lines joined by "\n"; "row col" for Ultimate Tic-Tac-Toe) |
| `iterations` | 1000000 | 1 to 100000000 | the search stops after this many |
| `report_every` | 20000 | 1000 to 10000000 | a report after every this many |
| `depth` | 10 | 1 to 40 | the longest line reported |
| `seed` | "1" | unsigned 64-bit, as a decimal string | the search's seed |

Any other field, a missing `moves`, a wrong type or a value out of range is an error.

The answer is JSON lines, one object a line. A report:

```json
{
  "report": {
    "iterations": 20000,
    "nodes": 35210,
    "to_move": 0,
    "proven": null,
    "wdl": [0.4512, 0.1003, 0.4485],
    "moves": [
      {
        "move": "4 4",
        "visits": 5012,
        "wdl": [0.4512, 0.1003, 0.4485],
        "proven": null,
        "line": ["4 4", "4 3", "3 1"]
      }
    ],
    "done": false,
    "stop": null
  }
}
```

- `iterations`: run so far for this request. `nodes`: the tree's nodes.
- `to_move`: 0 (X, who moves first) or 1 (O); `null` when the game is over.
- `proven`: the seat proven to win, or `null`.
- `wdl`: `[seat 0 wins, draw, seat 1 wins]`, from 0 to 1, rounded to 4 decimals, adding up to 1 in ten-thousandths (as floats the sum may differ, so a UI must not test equality). The position's are those of the first move.
- `moves`: every legal move, the one the search would play first, then by visits. Each has `move` (the answer text), `visits`, `proven`, `line` (the move, then the most visited answer at each ply, at most `depth` moves) and `wdl`, which is `null` for an untried move (`visits` 0, when `iterations` is below the number of moves; its `line` is just the move).
- `done` is true on the last report only, where `stop` says why: `"iterations"`, `"proven"`, `"nodes"` (the node limit) or `"over"` (the game is over: the only report, with `iterations` 0, `nodes` 0, no moves, and `wdl` the result, such as `[1,0,0]`). `stop` is `null` before.
- An error is one line `{"error": "message"}` and nothing else, such as `move 3 ("9 9") is not legal`.

The same request gives the same lines (the search is seeded and counts iterations, not time).

Implementation notes, not promised by the protocol:

- Error messages number moves from 1. A move after the game is over is an error.
- Ultimate Tic-Tac-Toe's node limit is 8,000,000 (320 MB of nodes; stays under the 2^23 nodes at which the tree's vector would double to 671 MB). The tree's size is checked every 1000 iterations at most, so a large `report_every` cannot fill the memory.
- A move's `wdl` comes from its average score and share of draws (`cg-search`'s `analysis` feature, which bots never enable). Since `uttt-v011` only finished games give a draw of exactly ½, so the draw share is 0 until the search reaches the end of the game. A proven move is exactly `[1,0,0]` or `[0,0,1]`. In a finished game's report `proven` is `null`.

## Dependencies

Few, each one a choice ([ADR 0026](../docs/adr/0026-node-for-the-studio.md)). Versions are exact, and each was published at least two weeks before it was added. Only permissive licenses, listed in `web/licenses.json`; `web/scripts/check-licenses.mjs` refuses a package without a license or with another one.

The lockfile is made with npm 11: npm 10 (shipped with Node 22) fails on Vitest's peer dependencies and rewrites the lockfile on `npm install` (`npm ci` works with either). To change a dependency, from `studio/web/`:

```sh
npx npm@11 install --save-exact <package>@<exact version> --before=<date two weeks ago, as YYYY-MM-DD>
```

Then commit `package.json` and `package-lock.json`, and run the checks above.

Dependabot proposes minor and patch updates monthly, in one pull request. Each major version is a hand-made pull request that checks the toolchain still works (typescript-eslint's supported TypeScript, `@types/node` matching Node 22) and the licenses of new packages. A security fix that exists only in a new major is also done by hand, when GitHub reports it.

## How a game plugs in

A game adds an adapter crate, `games/<game>/studio`, implementing `studio_game::StudioGame` ([game/](game/)). It holds no rules of its own: positions come from replaying the game's referee, and a human's legal moves from the referee's turn input. Register it in `studio_core::games::registered`.

| Method | What it gives (default) |
| --- | --- |
| `info` | the id (the folder name) and display name |
| `new_referee` | a fresh referee for a setup (seed, opening plies), the arena's |
| `opening_turns` | the turns the referee imposes; the server plays them |
| `frames` | the JSON the renderer draws: frame 0 after the opening, then one per step; frame `i` of a turn-based game shows turns up to `opening_turns + i` |
| `human_moves` | the moves a human seat may play, each with its answer lines |
| `baseline_bots` (none) | folders of `games/<game>/bots/` offered as computer seats ([ADR 0040](../docs/adr/0040-baseline-bots-in-the-studio.md)) |
| `human_play` (true) | whether a human can take a seat |
| `free_turns` (false) | whether a human types a free answer line |
| `preview(setup, turns, seat, answer)` (refuses) | the position after the commands, before the turn ends |
| `has_analysis`, `analyse` | the analysis program, if any (see [Analyses](#analyses)) |

- **Baseline bots** are listed strongest first: `uttt` has `greedy` and `random`; `ice-and-fire` has `bronze`, `wood1`, `wood2`, `wood3` and `random`. A bot that only checks something (`rules-check`) is not one. The name is `<game>-<folder>`, as `scripts/bundle-bots.sh` names it (`studio_game::baseline_names`). A seat's `release` takes a release or a baseline name; `studio_core::request::validate` answers `unknown release "<name>"` for any other.
- **No human play**: a human seat is refused (`this game has no human play: both seats must be bots`), the front end shows only Bot vs bot, and `human_moves` is empty.
- **Free turns**: `POST /api/sessions/{id}/move` takes `{"seat", "answer"}` and refuses an `index` (a game without free turns refuses an `answer`); `human_moves` may be empty.
- **Preview**: fails with a `PreviewError`: `Broken` (the turns break the rules) and `NotAllowed` (not that seat's turn, or the game is over) are 409, `BadAnswer` (unreadable, so it would lose the game) is 400. It changes nothing. Ice and Fire answers `{"frame", "commands": [{"text", "ok", "reason"}]}`, with `to_move` still the seat and the referee's reason for each ignored command.

`studio_game::live_game` replays turns into a `cg_arena::live::LiveGame`. The frame format is documented in the adapter's crate; `games/uttt/studio` is the first example, `games/ice-and-fire/studio` the first with free turns.

**The renderer** lives in `web/src/games/<game>/` and is registered in `web/src/games/registry.ts`:

- a React component that draws one frame and reports a chosen `onAction` (the `action` of a `human_moves` entry);
- optional: `resultDetails` (how a finished game ended), `emptyFrames` (the board before a game), `thumbs` (the home card's picture, else Ultimate Tic-Tac-Toe's), `seatNames` (else X and O), `themes` (board and piece choices, read with `themesFor`).

## Running the server

```sh
cargo run --release -p studio
```

Then open the URL it prints, `http://127.0.0.1:8411/`. It listens on 127.0.0.1 only and refuses a foreign `Host` or `Origin`. Without a built front end (`npm run build` in `studio/web`) it still serves the API, and `/` says how to build it.

| Flag | Default | Meaning |
| --- | --- | --- |
| `--port` | `8411` | the port |
| `--repo DIR` | nearest folder above holding `games/` and `Cargo.toml` | releases are read from `games/<game>/releases/`, baseline bots from `games/<game>/bots/` |
| `--web DIR` | `<repo>/studio/web/dist` | the built front end; any other path gives its `index.html` |
| `--data DIR` | `<repo>/studio/data` (never committed) | compiled bots (`bin/`), `speed.json`, saved games (`history/`) |

- A release is compiled with `rustc` (from `PATH`) on first use, then reused. Release files are never modified.
- A baseline bot is bundled from its current code with the `cg-bundler` library (needs `cargo`, from `CARGO` or `PATH`), once per server run: **a change to a bot's code is played only after the server restarts.** A bot that does not bundle or compile fails the game at its start with the message.
- A "fixed" computer seat needs the release's speed: the first game against it plays it against itself (3000 iterations per answer, seed 1) and keeps the result in `speed.json`; the session's status is `measuring` meanwhile.

The two modes of a computer seat:

- `fixed`: `think_ms` times the measured speed iterations, with the bot seed `cg_arena::runner::bot_seed`; takebacks replay this. A bot that does not search ignores the iterations.
- `realtime`: the release's own time budget scaled by `think_ms / 100` (`CG_TIME_SCALE`), the game's limits scaled likewise plus 50 ms; for bots playing each other. A bot that times out, crashes or answers invalidly loses.

### API

JSON in and out; errors are `{"error": "..."}`. Ids are short random hex strings.

#### Games and sessions

- `GET /api/games`: the games, each with its releases (newest first), `"baselines"` (in the adapter's order) and the flags `"analysis"`, `"human_play"`, `"free_turns"`.
- `POST /api/sessions`: starts a game, `{"game", "seed", "opening_plies": 0, "seats": [S0, S1]}`; returns `{"id"}`. A seat is `{"kind": "human", "name"}` or `{"kind": "bot", "release", "think_ms": 10..=10000, "mode": "fixed" | "realtime"}`. `opening_plies` must be 0 (openings are not supported in live games yet). A human seat in a game without human play is a 400.
- `GET /api/sessions/{id}`: the session to poll: `status` (`waiting_human`, `bot_thinking`, `measuring`, `compiling`, `rewinding`, `over`, `failed`), `error`, `to_act`, `opening_turns`, `turns`, `frames`, `human_moves`, `result`, `progress` (`{done, total}` while rewinding; `total` is null while measuring).
- `POST /api/sessions/{id}/move`: `{"seat", "index"}` plays `human_moves[index]`; with `free_turns`, `{"seat", "answer"}` plays the line as typed (empty is `WAIT`; one line only). 409 if not that human's turn or a wrong index; 400 for an unreadable answer (not played), the wrong field for the game, or neither.
- `POST /api/sessions/{id}/preview`: `{"seat", "answer"}`, free turns only: the preview, nothing recorded. 409 if the game has none, or it is not that human's turn; 400 for an unreadable answer.
- `POST /api/sessions/{id}/takeback`: `{"turns": k}` keeps the first `k` turns by replaying the game and each bot's answers. 409 against a "realtime" bot, for `k` out of range, or while busy. A release that does not replay identically fails the session.
- `POST /api/sessions/{id}/end`: `{"seat", "reason": "resign" | "timeout"}`: the other seat wins (`Resigned {seat}`, or `Timeout {seat, limit_ms: 0}`, since the front end runs human clocks). Human seats only (409 for a bot).
- `GET /api/sessions/{id}/record`: the game so far as a record, format 2 (1 and 2 are accepted), source `studio` ([ADR 0027](../docs/adr/0027-game-records.md)). A bot's `command` is its release or baseline name. A game not over ends with `Aborted {reason: "unfinished"}`.
- `POST /api/sessions/{id}/save`: saves that record in the history; returns `{"id", "duplicate"}`.
- `DELETE /api/sessions/{id}`: stops the bots and forgets the session. Sessions untouched for two hours are dropped.

#### History

- `POST /api/history`: saves one record (format 1 or 2) atomically; a same-named file that is not a record is replaced. Returns `{"id", "duplicate"}` (the same record is kept once). A 400 names the reason:
  - the record must be of a known game and replay with its referee (the turn that breaks the rules is named), except the last turn of a game ended by an invalid answer;
  - end and winner must agree with the replay: `finished` is the referee's result; `resigned`, `timeout`, `crash` and `invalid` are won by the other seat; `aborted` has no winner.
- `GET /api/history`: saved games, newest first, as `{id, game, unix_time, players: [name, name], winner: 0 | 1 | null, end, turns, source}`; `end` is `finished`, `timeout`, `crash`, `invalid`, `aborted` or `resigned`. Unreadable files are skipped and named on stderr. Optional filters (percent-decoded):
  - `game`, `source` (`studio` or `arena`), `from` and `to` (`YYYY-MM-DD`, UTC, inclusive);
  - `release`: either player's name; a league record names bots without the game, so `uttt-v009` also matches `v009` in a `uttt` game;
  - `result`: `x` (seat 0 won), `o`, `draw` (finished, no winner), `fault` (timeout, crash, invalid), `unfinished` (aborted).
- `GET /api/history/{id}`: the saved record, as exported. Ids are file names without `.json`, of `a-z`, `0-9` and `-`.
- `GET /api/history/{id}/view`: `{"record", "frames", "opening_turns", "shown_turns"}`; `shown_turns` is all turns, or all but a final invalid one.
- `POST /api/view`: the same view for an unsaved record in the body.
- `POST /api/filter?...`: the rows in the body (a JSON array as `GET /api/history` lists them) that pass the same filters, newest first; reads no saved game (used for arena games). 400 for a bad query (read first) or a body that is not an array of rows (`invalid request body: ...`, the same in both engines). The local server accepts 64 MiB here (the archive has no size limit), 1 MiB on every other route (413 above).
- `DELETE /api/history/{id}`: 204, or 404.

#### Analysis routes

- `POST /api/analysis` ([ADR 0032](../docs/adr/0032-analysis-engine.md)): the program's request plus `"game"`, such as `{"game":"uttt","moves":["4 4"],"iterations":1000000}`; returns `{"id"}`. 400 for a body that is not an object, a missing or unknown `game`, or a game without analysis. Other fields go to the program unchanged: its errors come back through `GET` as status `"error"`. Browser engine only: 500 `cannot load the analysis program: ...`.
- `GET /api/analysis/{id}`: `{"status": "running" | "done" | "error", "report": <latest "report" object, or null>, "error": <message or null>}`; 404 `unknown analysis`. Reading keeps it alive.
- `DELETE /api/analysis/{id}`: stops it, `{"deleted": true}`; 404 `unknown analysis` (also the second time).

### Analyses

Limits, the same in both engines ([ADR 0032](../docs/adr/0032-analysis-engine.md)):

- At most 4 exist at once; a `POST` beyond that stops and removes the oldest.
- One not read (`GET`) for 10 seconds is stopped and removed, so an abandoned page frees the processor. A done one stays while read at least that often.
- A crash (panic, trap) or an end without a final report is status `"error"`.

A stop ends the search at once in the browser (the worker is terminated) and within 1000 iterations on the server, where it runs on its own thread (`studio/server/src/analysis.rs`, through the adapter's `has_analysis` and `analyse(request, emit, stop)`). Idle ones are looked for at each analysis request and each step of a running one, with no timer thread (`web/src/engine/analyses.ts` likewise).

The adapter links the analysis library only with the cargo feature `analysis` of `uttt-studio`, which the server turns on, so `studio-rules` (the browser's rules program) does not take it in.

## Saved games

One JSON file per game in `<data>/history/` (default `studio/data/history/`), named `<game>-<unix time>-<12 hex digits of a hash of the record>.json`. The folder is never committed ([ADR 0027](../docs/adr/0027-game-records.md)) and nothing backs it up: export what matters (`GET /api/history/{id}`). The listing reads every file each time, fine for a few thousand games.

## Arena games

The second set of the History tab (`#/game/<game>/history/arena`): bot games played on GitHub, read-only ([ADR 0031](../docs/adr/0031-arena-games-archive.md)). They are the SPRT and league samples that the [archive workflow](../.github/workflows/archive.yml) keeps, one archive per game, each record checked with the referee. The Pages workflow publishes them in `arena-games/` (`scripts/arena-archive.sh site`, merging with `studio-archive`): `index.json` (`{"format":1,"rows":[...]}`, rows as `GET /api/history`) and `records/<id>.json`. The site is rebuilt when an archive changes; without one the build only warns.

- **Where they are read** (`web/src/arena.ts`): the browser engine from its own site; the local server's front end from <https://arthur-vat.github.io/codingame-bots/arena-games/>, so it needs a network connection.
- `index.json` is fetched once per page and checked (bad rows are left out and counted), and rows are filtered with `POST /api/filter`. A record is fetched only when opened, saved or exported; the analysis board checks it with `POST /api/view`. **Save to history** makes it one of your games (source "Arena samples").
- No import and no delete in this set.
- A missing `index.json` (404, or a fallback page) means none published yet; an unreachable site or damaged index is an error naming the URL.
- With `npm run dev` or `preview` the list is empty; to try it, put an archive built by `studio-archive` in `web/public/arena-games/` (not committed).

## Games from GitHub runs

SPRT and league runs keep a sample of their games (about 10 per step or pair of bots, [ADR 0027](../docs/adr/0027-game-records.md)). From the run's page, download the artifact `game-records-<game>` (`league-game-records-<game>` for the league), unzip it, and use History, then Load game files. Artifacts expire after 30 days; releases' games are also kept as arena games.

### Building an archive of arena games

```sh
cargo run --release -p studio --bin studio-archive -- --out DIR [--game GAME] INPUT...
```

It builds the arena archive ([ADR 0031](../docs/adr/0031-arena-games-archive.md)) from folders of records (unzipped artifacts, an earlier archive): every `.json` in the `INPUT`s and subfolders (not `index.json`, dot names or symbolic links), replayed with the referee as `POST /api/history` does, each game kept once by id (the first input wins). Any failure writes nothing, exits 1 and names every failing file. `DIR` must not exist or be empty; `--game` accepts that game only. See `--help`.

## The rules in WebAssembly

The browser engine holds no rules: it calls a WebAssembly program built from the same Rust code as the server ([ADR 0030](../docs/adr/0030-studio-on-github-pages.md)).

- [`core/`](core/) (`studio-core`): the server's logic that needs the rules and no process, file or clock (sessions, time limits, records, request and record checks, history rows and filters, think time to iterations). The server calls it too, so the two cannot disagree. Time is passed in, not read.
- [`rules/`](rules/) (`studio-rules`): `studio_rules::handle(request) -> response`, and a WASI command (`wasm32-wasip1`) reading one request on stdin and printing one response. It keeps nothing between requests: a game in progress travels as a `State`.

A request is a JSON object with a string `op`; the response is `{"ok": value}` or `{"error": "message"}` (never a crash). Shapes:

- `Seat`: `{"kind": "human", "name"}` or `{"kind": "bot", "release", "think_ms", "mode", "fixed_iters"}` (in outputs a bot seat also has `name`);
- `Answer`: `{"seat", "lines", "ms"}`; `Result`: `{"winner", "end"}` (the end as in a record);
- `State`: `{"game", "seed", "opening_plies", "seats", "turns", "result"}`; `Row`: a line of `GET /api/history`.

**Trap: 64-bit numbers.** A record travels as text (`record_text`) and a bot seed as a decimal string. A `State`'s `seed` must be a safe integer (at most 2^53 − 1). The numbers in `view`'s `record` are exact in the program's text, so the browser engine passes that answer on as text, never parsed and rewritten.

| `op` | Request fields | `ok` |
| --- | --- | --- |
| `games` | none | `[{"id", "name", "human_play", "free_turns", "baselines"}]` |
| `new` | `request` (body of `POST /api/sessions`), `releases` | a `State` with no turns; errors as that route |
| `settle` | `state` | see below |
| `play` | `state`, `answer` | `{"turns", "result"}`; a rejected answer is kept and loses the game |
| `preview` | `state`, `seat`, `answer` | `{"line", "preview"}` (the recorded line, empty is `WAIT`), or `{"refused": {"status", "message"}}` (400 or 409). The caller checks first that the session waits for that seat |
| `replay` | `state`, `seat` | `[{"input", "answer_lines", "lines"}]`: what a restarted bot is asked and must answer |
| `record` | `state`, `unix_time` | `{"record_text"}` |
| `check` | `record_text` | `{"id", "row"}`: the checks of `POST /api/history` |
| `view` | `record_text` | `{"record", "frames", "opening_turns", "shown_turns"}` |
| `filter` | `query`, `rows` | the rows `GET /api/history?query` would list |
| `filter_body` | `query`, `body` (text of a JSON array of rows) | the answer and refusals of `POST /api/filter` |

`settle` gives `{"opening_turns", "valid_turns", "to_act", "frames", "human_moves", "result", "next", "bot_seeds"}`: `bot_seeds` is one decimal string per seat (`null` for a human; a restarted bot needs it first), and `next` is `{"kind": "over"}`, `{"kind": "human", "seat"}`, `{"kind": "bot", "seat", "input", "answer_lines", "limit_ms", "bot_seed"}` or `{"kind": "unsupported", "error"}`.

### Building the WebAssembly files

`scripts/build-studio-wasm.sh [OUT] [--strict] [--cache DIR]` (`OUT` defaults to `studio/web/public/wasm`, not committed; needs `rustup target add wasm32-wasip1`) builds:

- `rules.wasm`;
- `<game>/<release>.wasm` for every release, compiled unchanged;
- `<game>/analysis.wasm` where the game has one (a failure fails the script);
- `<game>/<game>-<folder>.wasm` for each baseline bot (bundled with `cg-bundler`, named by the adapters through the rules program run natively, read with Node);
- `manifest.json`: per game, the releases (newest first) and baselines that compiled, and `"analysis"`.

A release or baseline bot that does not compile is skipped with a warning; `--strict` (CI) fails instead. `--cache DIR` (CI) reuses compiled releases and baseline bots whose source, `rustc` arguments and version are unchanged, and keeps only what the run used (`scripts/lib/rustc-cache.sh`). To try the program: `echo '{"op":"games"}' | cargo run -q -p studio-rules`.

## Running the studio on Windows

The studio is meant for a Windows computer ([ADR 0025](../docs/adr/0025-studio.md)); CI's `Studio: Windows` job builds, tests and plays a game there. The commands are for PowerShell.

1. Install Rust with rustup from <https://rustup.rs>, default (MSVC) toolchain, accepting Microsoft's C++ build tools (or install Visual Studio Build Tools, "Desktop development with C++"). Open a new terminal.
2. Install Node 22 LTS from <https://nodejs.org> (pick version 22 on the downloads page; the front page may offer a newer line).
3. `git clone https://github.com/Arthur-Vat/codingame-bots.git`, or `git pull`.
4. Build the front end:

   ```powershell
   cd studio\web
   npm ci
   npm run build
   ```

5. Start from the repository root, then open <http://127.0.0.1:8411/>:

   ```powershell
   cd ..\..
   cargo run --release -p studio
   ```

The data is in `studio\data` (`history\`, `bin\`, `speed.json`), never committed and not backed up: export the games that matter. To update, `git pull`, then steps 4 and 5.

Troubleshooting:

- `rustc` or `cargo` not found (the server needs `cargo` for baseline bots and `rustc` for every bot): open a new terminal, which reads the `PATH` rustup changed.
- Port in use: `cargo run --release -p studio -- --port 8412`.
- The first game against a bot takes a few seconds: it is compiled (and bundled) and its speed measured once.

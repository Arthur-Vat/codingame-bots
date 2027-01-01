# Two engines, one behaviour

The local server and the browser play by the same rules.

## Two engines

The front end calls one API (the routes in [server.md](server.md#api)) with two engines behind it ([ADR 0030](../../docs/adr/0030-studio-on-github-pages.md)). **They keep the same behaviour: a change to one is made to the other in the same pull request.**

- **The server's engine**: `fetch` to the local server: native bots, saved games on disk.
- **The browser engine** (`web/src/engine/`): the same routes, JSON shapes, status codes and error bodies, answered in the page:

| File | Role |
| --- | --- |
| `routes.ts` | the router |
| `rules.ts` | calls `wasm/rules.wasm`, a fresh instance for each request |
| `sessions.ts` | mirrors the server's sessions (takebacks restart and replay each bot; a generation counter cancels a stale bot turn) |
| `kept.ts` | the sessions kept in `localStorage` (`studio.session.<id>`), restored after a reload; the rules must accept what is read back |
| `bot.ts`, `botWorker.ts` | run a release in a Web Worker, its stdin blocking on a `SharedArrayBuffer` |
| `analyses.ts`, `analysisWorker.ts` | the analyses; each runs `wasm/<game>/analysis.wasm` as a WASI command in a Web Worker (no shared memory); stopping one terminates its worker |
| `speed.ts` | measures a release's speed for "fixed" mode (the release against itself, 3000 iterations, seed 1) |
| `storage.ts`, `wasi.ts` | saved games; our own small WASI layer |

**How the engine is chosen.** At start-up the page asks `GET /api/games`: a 200 answer that is a JSON array means the server is there; anything else means the browser engine. The top bar shows which. For diagnosis, `localStorage['studio.engine'] = 'server'` or `'browser'` forces one. With `npm run dev` and no server, the page uses the browser engine (which needs `npm run wasm`), and a development build warns in the console and in a notice on every page.

**Where the browser engine keeps data**, for that browser, computer and site only:

- saved games in IndexedDB (database `studio`, store `games`; the record text exactly as saved);
- measured speeds in `localStorage` (`studio.speed.v1`, by release name and SHA-256 of its `.wasm`);
- the site itself, for offline play, in the cache `studio-offline` ([Offline play](pages.md#offline-play));
- games in progress, their clocks and unfinished turns, and the setup menu's choices, in `localStorage` ([Reloading and leaving](app.md#reloading-and-leaving)).

Clearing the site's data deletes the saved games, so export what matters. They are separate from the local server's until exported and loaded. Without IndexedDB, saving and the history answer 409 and playing still works.

**What differs from the server.**

- Bots run slower in WebAssembly, so they play weaker at real time limits; fixed-iteration play is unaffected. The same work in Node took 1.45 times as long as natively for `uttt-v018`, 1.6 for `ice-and-fire-v054` and 2.3 for `ice-and-fire-v057` (2027-01-01), with the vector instructions of WebAssembly that the build script asks for; without them, 3.6, 2.8 and 4.1 times.
- A release or baseline bot that does not compile to WebAssembly is not offered.
- Speeds are measured in the browser, not read from the server's `speed.json`.

## The rules in WebAssembly

The browser engine holds no rules: it calls a WebAssembly program built from the same Rust code as the server ([ADR 0030](../../docs/adr/0030-studio-on-github-pages.md)).

- [`core/`](../core/) (`studio-core`): the server's logic that needs the rules and no process, file or clock (sessions, time limits, records, request and record checks, history rows and filters, the time a bot thinks in iterations). The server calls it too, so the two cannot disagree. Time is passed in, not read.
- [`rules/`](../rules/) (`studio-rules`): `studio_rules::handle(request) -> response`, and a WASI command (`wasm32-wasip1`) reading one request on stdin and printing one response. It keeps nothing between requests: a game in progress travels as a `State`.

A request is a JSON object with a string `op`; the response is `{"ok": value}` or `{"error": "message"}` (never a crash). Shapes:

- `Seat`: `{"kind": "human", "name"}` or `{"kind": "bot", "release", "mode", "fixed_iters"}` (in outputs a bot seat also has `name`);
- `Answer`: `{"seat", "lines", "ms"}`; `Result`: `{"winner", "end"}` (the end as in a record);
- `State`: `{"game", "seed", "opening_plies", "seats", "turns", "result"}`; `Row`: a line of `GET /api/history`.

**Trap: 64-bit numbers.** A record travels as text (`record_text`) and a bot seed as a decimal string. A `State`'s `seed` must be a safe integer (at most 2^53 − 1). The numbers in `view`'s `record` are exact in the program's text, so the browser engine passes that answer on as text, never parsed and rewritten.

| `op` | Request fields | `ok` |
| --- | --- | --- |
| `games` | none | `[{"id", "name", "human_play", "free_turns", "baselines"}]` |
| `new` | `request` (body of `POST /api/sessions`), `releases` | a `State` with no turns; errors as that route |
| `settle` | `state`, `frames_from` (0 by default) | see below; `frames` starts at that one, for a caller that holds those before it (they do not change as turns are added), or at 0 once the game is over (they may then tell more) |
| `play` | `state`, `answer` | `{"turns", "result"}`; a rejected answer is kept and loses the game |
| `preview` | `state`, `seat`, `answer` | `{"line", "preview"}` (the recorded line, empty is `WAIT`), or `{"refused": {"status", "message"}}` (400 or 409). The caller checks first that the session waits for that seat |
| `replay` | `state`, `seat` | `[{"input", "answer_lines", "lines"}]`: what a restarted bot is asked and must answer |
| `record` | `state`, `unix_time` | `{"record_text"}` |
| `check` | `record_text` | `{"id", "row"}`: the checks of `POST /api/history` |
| `view` | `record_text` | `{"record", "frames", "opening_turns", "shown_turns"}` |
| `filter` | `query`, `rows` | the rows `GET /api/history?query` would list |
| `filter_body` | `query`, `body` (text of a JSON array of rows) | the answer and refusals of `POST /api/filter` |

`settle` gives `{"opening_turns", "valid_turns", "to_act", "frames_from", "frames", "human_moves", "result", "next", "bot_seeds"}`: `bot_seeds` is one decimal string per seat (`null` for a human; a restarted bot needs it first), and `next` is `{"kind": "over"}`, `{"kind": "human", "seat"}`, `{"kind": "bot", "seat", "input", "answer_lines", "limit_ms", "bot_seed"}` or `{"kind": "unsupported", "error"}`.

### Building the WebAssembly files

`scripts/build-studio-wasm.sh [OUT] [--strict] [--cache DIR]` (`OUT` defaults to `studio/web/public/wasm`, not committed; needs `rustup target add wasm32-wasip1`) builds:

- `rules.wasm`;
- `<game>/<release>.wasm` for every release, compiled unchanged;
- `<game>/analysis.wasm` where the game has one (a failure fails the script);
- `<game>/<game>-<folder>.wasm` for each baseline bot (bundled with `cg-bundler`, named by the adapters through the rules program run natively, read with Node);
- `manifest.json`: per game, the releases (newest first) and baselines that compiled, and `"analysis"`.

A release or baseline bot that does not compile is skipped with a warning; `--strict` (CI) fails instead. `--cache DIR` (CI) reuses compiled releases and baseline bots whose source, `rustc` arguments and version are unchanged, and keeps only what the run used (`scripts/lib/rustc-cache.sh`). To try the program: `echo '{"op":"games"}' | cargo run -q -p studio-rules`.

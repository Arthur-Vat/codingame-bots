# The local server

Running it, on Windows too, and its API.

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
- `POST /api/sessions/{id}/takeback`: `{"turns": k}` keeps the first `k` turns by replaying the game and each bot's answers. 409 against a "realtime" bot, for `k` out of range, or while busy. A failed session accepts `k` = all its turns, which tries it again (also with a "realtime" bot). A release that does not replay identically fails the session.
- `POST /api/sessions/{id}/end`: `{"seat", "reason": "resign" | "timeout"}`: the other seat wins (`Resigned {seat}`, or `Timeout {seat, limit_ms: 0}`, since the front end runs human clocks). Human seats only (409 for a bot).
- `GET /api/sessions/{id}/record`: the game so far as a record, format 2 (1 and 2 are accepted), source `studio` ([ADR 0027](../../docs/adr/0027-game-records.md)). A bot's `command` is its release or baseline name. A game not over ends with `Aborted {reason: "unfinished"}`.
- `POST /api/sessions/{id}/save`: saves that record in the history; returns `{"id", "duplicate"}`.
- `DELETE /api/sessions/{id}`: stops the bots and forgets the session. Sessions untouched for two hours are dropped. A route with an unknown session answers 404 `The server no longer has this game.`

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
- `POST /api/filter?...`: the rows in the body (a JSON array as `GET /api/history` lists them) that pass the same filters, newest first; reads no saved game (used for arena games). 400 for a bad query (read first) or a body that is not an array of rows (`invalid request body: ...`, the same in both engines). The local server accepts 64 MiB here (the archive has no size limit), 1 MiB on every other route (beyond it, status 413).
- `DELETE /api/history/{id}`: 204, or 404.

#### Analysis routes

- `POST /api/analysis` ([ADR 0032](../../docs/adr/0032-analysis-engine.md)): the program's request plus `"game"`, such as `{"game":"uttt","moves":["4 4"],"iterations":1000000}`; returns `{"id"}`. 400 for a body that is not an object, a missing or unknown `game`, or a game without analysis. Other fields go to the program unchanged: its errors come back through `GET` as status `"error"`. Browser engine only: 500 `cannot load the analysis program: ...`.
- `GET /api/analysis/{id}`: `{"status": "running" | "done" | "error", "report": <latest "report" object, or null>, "error": <message or null>}`; 404 `unknown analysis`. Reading keeps it alive.
- `DELETE /api/analysis/{id}`: stops it, `{"deleted": true}`; 404 `unknown analysis` (also the second time).

### Analyses

Limits, the same in both engines ([ADR 0032](../../docs/adr/0032-analysis-engine.md)):

- At most 4 exist at once; a `POST` beyond that stops and removes the oldest.
- One not read (`GET`) for 10 seconds is stopped and removed, so an abandoned page frees the processor. A done one stays while read at least that often.
- A crash (panic, trap) or an end without a final report is status `"error"`.

A stop ends the search at once in the browser (the worker is terminated) and within 1000 iterations on the server, where it runs on its own thread (`studio/server/src/analysis.rs`, through the adapter's `has_analysis` and `analyse(request, emit, stop)`). Idle ones are looked for at each analysis request and each step of a running one, with no timer thread (`web/src/engine/analyses.ts` likewise).

The adapter links the analysis library only with the cargo feature `analysis` of `uttt-studio`, which the server turns on, so `studio-rules` (the browser's rules program) does not take it in.

## Running the studio on Windows

The studio is meant for a Windows computer ([ADR 0025](../../docs/adr/0025-studio.md)); CI's `Studio: Windows` job builds, tests and plays a game there. The commands are for PowerShell.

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

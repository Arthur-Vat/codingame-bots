# How a game plugs in

What a new game writes to be played and shown in the studio.

A game adds an adapter crate, `games/<game>/studio`, implementing `studio_game::StudioGame` ([game/](../game/)). It holds no rules of its own: positions come from replaying the game's referee, and a human's legal moves from the referee's turn input. Register it in `studio_core::games::registered`.

| Method | What it gives (default) |
| --- | --- |
| `info` | the id (the folder name) and display name |
| `new_referee` | a fresh referee for a setup (seed, opening plies), the arena's |
| `opening_turns` | the turns the referee imposes; the server plays them |
| `frames` | the JSON the renderer draws: frame 0 after the opening, then one per step; frame `i` of a turn-based game shows turns up to `opening_turns + i` |
| `human_moves` | the moves a human seat may play, each with its answer lines |
| `baseline_bots` (none) | folders of `games/<game>/bots/` offered as computer seats ([ADR 0040](../../docs/adr/0040-baseline-bots-in-the-studio.md)) |
| `human_play` (true) | whether a human can take a seat |
| `free_turns` (false) | whether a human types a free answer line |
| `preview(setup, turns, seat, answer)` (refuses) | the position after the commands, before the turn ends |
| `has_analysis`, `analyse` | the analysis program, if any (see [Analyses](server.md#analyses)) |

- **Baseline bots** are listed strongest first: `uttt` has `greedy` and `random`; `ice-and-fire` has `bronze`, `wood1`, `wood2`, `wood3` and `random`. A bot that only checks something (`rules-check`) is not one. The name is `<game>-<folder>`, as `scripts/bundle-bots.sh` names it (`studio_game::baseline_names`). A seat's `release` takes a release or a baseline name; `studio_core::request::validate` answers `unknown release "<name>"` for any other.
- **No human play**: a human seat is refused (`this game has no human play: both seats must be bots`), the front end shows only Bot vs bot, and `human_moves` is empty.
- **Free turns**: `POST /api/sessions/{id}/move` takes `{"seat", "answer"}` and refuses an `index` (a game without free turns refuses an `answer`); `human_moves` may be empty.
- **Preview**: fails with a `PreviewError`: `Broken` (the turns break the rules) and `NotAllowed` (not that seat's turn, or the game is over) are 409, `BadAnswer` (unreadable, so it would lose the game) is 400. It changes nothing. Ice and Fire answers `{"frame", "commands": [{"text", "ok", "reason"}]}`, with `to_move` still the seat and the referee's reason for each ignored command.

`studio_game::live_game` replays turns into a `cg_arena::live::LiveGame`. The frame format is documented in the adapter's crate (Ice and Fire's frames also list, in `steps`, what each command changed); `games/uttt/studio` is the first example, `games/ice-and-fire/studio` the first with free turns.

**The renderer** lives in `web/src/games/<game>/` and is registered in `web/src/games/registry.ts`:

- a React component that draws one frame and reports a chosen `onAction` (the `action` of a `human_moves` entry);
- optional: `turnSteps` (the positions inside a turn, for a game whose turns have several actions; without it, one position per turn), `resultDetails` (how a finished game ended), `moveLines` (a turn in the move list, one line per action), `moveSays` (what a screen reader hears of a move), `emptyFrames` (the board before a game), `thumbs` (the home card's picture, else Ultimate Tic-Tac-Toe's), `seatNames` (else X and O), `seatStats`, `seatAvatars` and `seatCards` (a player's figures, picture and card), `themes` (board and piece choices, read with `themesFor`).
- optional: `chances` (the first seat's chance of winning in a frame), for the evaluation bar beside the board once a game is over; a game without it has the bar when it has an analysis program ([the bar](app.md#the-evaluation-bar)). The renderer draws the bar it gets as `edge` against the right edge of its cells, and its board sets the sides' colours (`--side-0`, `--side-1`). Ice and Fire's adapter writes it in each frame's `chance`, from the plan bot's networks, in `frames_once_over` only: nobody is told while playing.
- optional, in Ice and Fire's board themes: a board's own `spot.svg`, the drawing of a free mine spot, in place of the usual diamond.

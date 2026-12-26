# The app

Every screen, for a person who plays or reviews games.

## What the app does

Ultimate Tic-Tac-Toe and A Code of Ice and Fire are playable, in three modes: **Human vs human** (same screen), **Human vs bot** and **Bot vs bot**.

- **Setup menu** (**Game setup**). It opens with the choices the last game was started with. Clocks, the bot (the latest release by default, else the first baseline bot), your side. Two bots: X defaults to the latest release, O to the second latest (else the second baseline bot). **Advanced mode** adds the seed. How long a bot thinks is not a setting ([ADR 0081](../../docs/adr/0081-one-game-screen-in-the-studio.md); [the two modes](server.md#running-the-server)). It warns that Start ends a game in progress.
- **Clocks** of human seats (minutes plus increment) run in the front end, which ends the game on a timeout. Two humans play without a time limit unless **Time limit** is on. Resign asks for a second click, in the same place.
- **A game in progress** is never hidden. The home page's card leads back to it, and the Play page without a session offers **Continue** or **New game**. Where the browser has `CloseWatcher`, a phone's back gesture closes the menu rather than leaving the page.
- **Failures.** A bot that did not load leaves **Try again** and **New game**; so does a list of games that did not load. A session that no longer exists is said, with New game and the history.
- **Looking back.** The move list and ← → Home End show earlier positions; input is accepted on the latest one only. A Code of Ice and Fire goes action by action ([The replay](#the-replay)), and a turn of the move list shows its last position.
- **Bot vs bot** is not shown while it is played: the board stays empty, the two sides facing each other over it with the turn or move being played, and no move, result or time appears. It is seen once over, opening paused on its first move.
- **After a game**, it is saved to the history by itself (Save stays where the browser cannot, and a new game then asks for a second press), and stays in the Play tab with a playback bar ([The replay](#the-replay)), Export file, **Rematch** (same settings, new seed; against a bot the sides swap) and **New game**. A game with an analysis engine also has **Analysis board**, which opens on the position that was looked at.
- **Reading.** The result stays under the move list; against a bot it says "You won" or "You lost". Off phones the panel shows the turn ("Turn 12 of 100"). A Code of Ice and Fire's list says each action in a few characters, one a line ("L1 7,4 → 8,4"); the raw text is the cell's title. A finished game on a phone has a one-line result and one row of buttons.
- **Screen readers and keys.** A live region says each Ultimate Tic-Tac-Toe move and every result, once. After Start and after a move the board takes the focus if it would be lost, its map in A Code of Ice and Fire. Each page has its own title.
- **Tabs.** Each game has one page: **Play** (`#/game/<game>[/<session>]`) and **History** (`#/game/<game>/history[/arena]`). The Play tab stays alive while hidden, so the game goes on (bots, clocks, timeouts).
- **Themes.** The palette in the top bar (or the rail) of a game's page opens a gallery of its pieces and boards, each shown by its own drawings. A choice changes the board at once and is remembered in the browser. A game without themes has no palette. A board loads all its themes' drawings at once and changes only when they are there (it waits a second at most), so a cell and the unit that takes it change together. A theme whose drawings cannot be loaded leaves the old one on the board, with a message, and is taken once they load.
- **Movement** (A Code of Ice and Fire). From a position to the next, forwards or back, a unit glides to its cell in 220 ms, and the ground and the pieces that change fade in the same time. A jump to a far position changes at once, and so does everything where the system asks for reduced motion. What to glide is worked out in `web/src/games/ice-and-fire/glide.ts`; the times are in `board.css`. What stays in place does not change meanwhile: a streak grows once, with its unit, and the movement creates no browser layer (`board.css`), which would blur the other pieces.
- **Wide screens** (520 px tall at least; from 1280 px and 5/3 as wide as tall, or from 1368 px and 8/5): the top bar is a rail at the left, and on the Play tab each player's card is left of the board, the opponent's at its top and ours at its foot, so that the board has the window's whole height, or what the cards and the panel leave of the width at their narrowest. In a squarer window the columns would cost the board more than they give: it keeps the top bar, and the players' strips above and below the board.
- **A player's card** has the name and the clock, and what the game adds (`seatCards` in `web/src/games/registry.ts`). A Code of Ice and Fire's: the seat's ground and headquarters as a banner, the gold, income, upkeep and power, and the units by level, towers and mines. It follows both themes: the drawings are the chosen pieces and board, and each board gives the card's colours (`BOARD_THEMES`; a test checks that its text reads well).
- **Phones** (800 px wide or less, or held sideways): the Play tab is one screen that never scrolls. The page installs on the home screen as a full-screen app.
  - Upright: the board between the players' strips, then the turn, then one bar with Options, the steps, Take back and End turn. The turn's actions are one row that slides sideways; on a short screen a cell's choices take its place while they are open.
  - Sideways: the board takes the height at the left, and the rest is right of it.
- **Tablets held upright** (801 to 1180 px wide): the panel is under the board, which takes the width.

### Reloading and leaving

- The browser engine keeps each game in `localStorage`; a reload finds it again, finished or not. A bot is restarted and answers its recorded turns. One playing in real time may answer differently then; the recorded answers stand, and it may play weaker for the rest of that game.
- The last 5 games touched are kept, for 7 days. If the browser refuses to store a running game, the page asks before being left.
- The clocks and the unfinished turn of A Code of Ice and Fire are kept too. A clock does not run while its game is not open (History, a replay and the analysis board keep it open).
- Two tabs on the same game each play their own copy; the last to write is the one kept.

### The replay

A game that is over is looked back at on the screen it was played on, whoever played it: a game of the history, an arena game or a file opens on that same screen, with its source and date in Options, unless its game has an analysis engine ([The analysis board](#the-analysis-board)). The playback bar is the same everywhere: a line that says where the board is, a slider over the positions, the steps, and the speeds (0.25× to 4×; on a phone one button goes through them).

- **Positions.** Ultimate Tic-Tac-Toe has one per move. A Code of Ice and Fire has one per action that changed the board, then "End of turn" when the next side's start of turn changes it too (a cut-off unit dies).
- **Marks.** The marks of the action shown (the streak behind a unit that moved, circle, dashed square, cross) are at full strength; those of the turn's earlier actions are faded, so the turn's last position shows it whole.
- **Keys.** ← → step, Home End jump, Space plays or pauses, also with the slider focused. Taking hold of the slider pauses.
- **Who is ahead.** In A Code of Ice and Fire, a bar beside the board goes from red to blue with each side's chance of winning the position shown, in the opinion of the plan bot's networks: a quick look, without any search. It never shows during a game a human plays, and the frames do not have the chances until the game is over. "Evaluation bar after a game" in Options turns it off, and is remembered.
- **Speed.** The whole game lasts 120 s at 1×, but a position never less than 400 ms, so a game of more than 300 actions lasts longer.

### History tab

"My games" lists the game's saved games with filters (release, result, source, dates) and, per game, Replay (Analysis board with an engine), Export and Delete. A click on a row opens the game; on a phone or a narrow tablet each game is a card. Arena games are a second set ([Arena games](records.md#arena-games)). "Load game files" adds several `.json` files and reports how many were imported, already there, or refused, with the reasons (unzip a workflow artifact first). Games of another game are named, with a link to that history. "Open a file" shows one file without saving it.

**Trap: seeds.** A record's seed is an unsigned 64-bit number, and JavaScript rounds past 2^53. So the front end never parses a record to write it again:

- Export saves the record's text byte for byte.
- "Load game files" checks the file is JSON and sends its text unchanged, so the engine judges the file as written (a seed written `7.0`, or a key given twice, is refused).
- The seed shown in the info card is read from the source text (an older browser without that shows the rounded number).

### A Code of Ice and Fire

Its adapter is `games/ice-and-fire/studio` ([ADR 0039](../../docs/adr/0039-ice-and-fire-maps-and-studio.md), decision 4; [ADR 0069](../../docs/adr/0069-ice-and-fire-human-play-free-turns.md)). A turn is any combination of commands, which cannot be listed, so a human's turn is a free answer line checked by a preview (see [How a game plugs in](games.md)). Its sides are named Red and Blue. It has no analysis program.

The **turn editor** (code in `web/src/games/ice-and-fire/`):

- Click a unit that can move, then a cell, to add `MOVE id x y`; or drag it there, with the mouse or a finger. A unit let go anywhere else returns to its cell, still selected, and on a cell of the map a line says why; Escape gives up a drag. Click elsewhere for training or building. The preview lists what the referee accepts, asked at the turn's start too: the cells a selected unit can move to are framed (in orange where it takes a piece) and the rest of the land is shaded, a choice it refuses is disabled ("not enough gold" or "not possible here"), and a cell with no choice says why in a line. On a phone each choice shows the level, the cost and the upkeep.
- A warning shows when the gold would fall below 0 at the seat's next turn, and a line says when the army has just died of it.
- Take back undoes the last action; with none it asks "Take back turn?" first. Undo after Clear brings the list back.
- After every change the whole list goes to `POST /api/sessions/{id}/preview` (one request at a time, older answers dropped). The board shows the previewed position, and each row shows a tick or a cross with the referee's reason.
- Pointing at a listed action marks its cell on the map; pressing it keeps the mark. On a phone the actions are chips (piece, cell, a cross to remove it) above the choices of the cell tapped. Between two choices, the line under them says why an action was refused: the one pressed, else the last refused.
- A refused action stays until deleted, or until a new action of the same unit (or, for a training or building, the same cell) takes its place. End turn (or Enter) sends only the accepted commands; with none, the button asks for a second press (a double click does not count as one), then sends the wait.
- A cell the mouse rests on shows its coordinates beside it, with the unit's level or the building it holds.
- Keys: arrows move a cell cursor, Enter clicks, Escape unselects, Ctrl+Z or Backspace undoes. A cell's choices opened by Enter take the focus: the arrows go through them, Enter picks, 1 2 3 pick the level, Escape returns to the board. The focus returns to the board after End turn, and a screen reader hears the choices opened and what the opponent did.
- The costs shown before a click come from `games/ice-and-fire/RULES.md`; everything else comes from the preview.

## The analysis board

A separate view of a game that has an analysis engine (Ultimate Tic-Tac-Toe), `#/game/<game>/analysis/<kind>/<id>`, where `<kind>` is `session` (a game played in this page, only once over: a hand-typed address of a running game shows no move; it opens where the game was looked at, the others at the start), `saved`, `file` (loaded in the browser) or `arena`. Any other address under `analysis` is the home page. In a game without an engine these addresses open the game's own screen. It is read-only except for side lines. **Rematch** and **New game** appear only for a game just played that the Play tab still holds.

### Side lines

- The board shows one side line at a time (the slider then goes through its own moves), for a game with a renderer and `actionTexts` / `moveCells` in the registry and one acting seat per turn. The engine is not needed.
- A move other than the game's next one, or a clicked engine line, starts or extends a side line. Playing inside it drops the moves after the cursor.
- Frames come from the rules (`POST /api/view` with a record of the game up to the frame plus the side line's moves), one request at a time.
- A side line stops at 200 moves in all, the game's turns included. It is not saved, exported or put in the address.

### The engine

Both engines behave the same, through the routes in [API](server.md#api). The engine works only on the analysis board, never on the Play tab or during a game ([ADR 0032](../../docs/adr/0032-analysis-engine.md), decision 6), and only for a game whose `analysis` flag in `GET /api/games` is true. It is on by default.

- It thinks about 2 seconds per position (counted from when the request was accepted), then stops. **Keep thinking** removes the limit until pressed again (**Stop**), the node limit or a proven position; it is forgotten when the position changes.
- The panel shows the best line (or 3), each with the side ahead and its win chance; clicking a line explores it as a side line. A win, draw and loss bar, a **Heatmap of best moves** (off by default) and an **evaluation chart** go with it.
- The chart is X's win chance after each frame: one analysis at a time, 50,000 iterations each with seed "1" ([ADR 0032](../../docs/adr/0032-analysis-engine.md), decision 5), cached per game. A failed position is retried once, then the chart stops and the panel says why.
- At most 2 analyses run at once (the live one and the chart's), under the routes' limit of 4.

Settings are kept in `localStorage`: `studio.analysis.on`, `studio.analysis.heat`, `studio.analysis.lines` (`1` or `3`), the evaluation bar's under `studio.board.chance`, and board themes under `studio.theme.<game>.pieces` and `.board`.

The page knows no game: `web/src/games/registry.ts` turns a move's answer text into the renderer's cell (`moveCells`; `uttt`: "r c"). A request for the position on frame `i` holds the turns up to `opening_turns + i`, each as its answer's lines joined by a newline.

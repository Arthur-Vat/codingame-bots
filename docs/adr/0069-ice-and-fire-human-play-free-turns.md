# 0069. Human play for A Code of Ice and Fire: free turns with a preview

- Status: accepted (owner, 2026-12-10); the setup menu's think time superseded by [0081](0081-one-game-screen-in-the-studio.md)
- Date: 2026-12-10
- Scope: framework

## Context

[ADR 0039](0039-ice-and-fire-maps-and-studio.md), decision 4, left human play in A Code of Ice and Fire for later: the studio replays and analyses its games, and no turn builder would be built "before the owner asks for one". The studio's human play lists a human's moves as complete answers (`HumanMove`, picked by index), which fits Ultimate Tic-Tac-Toe but not a game where a turn is any combination of moves, trainings and builds.

On 2026-12-10 the owner asked to play the game against the latest release in the studio, and chose in a form:
- clicks on the board: a unit then a cell to move, a cell next to his land to train (level 1, 2 or 3), his own cell to build a mine or a tower; each action listed beside the board, with undo and delete, then End turn;
- a live preview: the board updated after each action, with an action the rules would ignore flagged at once with its reason;
- the bots' think time adjustable in the setup menu;
- takebacks, side and map (seed) choice, and save and replay, as for Ultimate Tic-Tac-Toe.

He asked that every move be easy to make.

## Decision

1. **ADR 0039's decision 4 is superseded: A Code of Ice and Fire has human play in the studio**, locally and on the GitHub Pages site.
2. **A game may take free turns.** The studio's game interface gains `free_turns` (default false) and `preview`. A game with free turns takes a human's answer line as written, not an index into listed moves; the rules judge it as they judge a bot's answer.
3. **The preview comes from the referee.** `preview` carries out a seat's commands in order on the current position, without ending the turn, and returns the position and a verdict per command. The reason a command is ignored comes from the referee's own checks, never from a second copy of the rules: the referee's actions report why they are refused, with no change to what they do.
4. **Both engines answer the same.** The local server and the browser engine gain the same routes (a free answer on the move route, and a preview route), with the same answers, as the studio requires of every route.

## Consequences

- Ultimate Tic-Tac-Toe and any game without free turns keep the listed moves, unchanged.
- The referee's actions return their reason; its tests pin that their effects did not change, and a rules review checks it.
- The front end draws a turn editor for the game: selection, targets, a training picker, the list of commands with their verdicts, End turn.
- The setup menu's think time reaches this game's releases and its plan bot (they read `CG_FIXED_ITERS` and `CG_TIME_SCALE`); its baseline bots ignore it and keep their own budget, which the setup menu says. Released files never change.

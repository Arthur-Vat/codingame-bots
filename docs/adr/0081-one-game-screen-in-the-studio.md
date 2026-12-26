# 0081. The studio has one game screen, and nobody chooses how long a bot thinks

- Status: accepted (owner, 2026-12-26); decision 2's analysis board and decision 3's "without a search" superseded by [0082](0082-no-analysis-board.md)
- Date: 2026-12-26
- Supersedes: [0025](0025-studio.md), decision 5, for the think time that the owner picks; [0069](0069-ice-and-fire-human-play-free-turns.md), for the think time of the setup menu
- Scope: framework

## Context

The setup menu asked how long a bot thinks, and [ADR 0025](0025-studio.md) and [ADR 0069](0069-ice-and-fire-human-play-free-turns.md) relied on that choice. A game that was over opened on another board, the analysis board, even for a game with no analysis engine: the same game had two looks, depending on where it was opened.

On 2026-12-26 the owner asked, in the conversation:
- "Bot thinking time shouldn't not be a parameter anymore (anywhere in the studio)";
- "implement an evaluation bar (not during a game played by a human) that can be toggled";
- "I think we shouldn't have the analysis board, we should only have the classic board attached. When finishing a human game we should be able to see this, make as little changes as possible between human and bot screens", about A Code of Ice and Fire's replay.

## Decision

1. **How long a bot thinks is not a setting,** in the page, in the server's API or in the browser's engine. Against a human, a bot plays the iterations it does in 100 ms at its measured speed, as many as it had by default, so a takeback still replays it exactly. Bots that play each other keep their own time limits. A game kept from before this decision is still read.
2. **A game has one screen,** whether it is played, watched or replayed, and wherever it comes from. The analysis board is for a game that has an analysis engine ([ADR 0032](0032-analysis-engine.md)): Ultimate Tic-Tac-Toe today.
3. **A game may show who is ahead once it is over,** by a bar that the user can turn off. The evaluation comes from the current bot's code, without a search, and the frames of a game in progress do not have it: nobody is advised while playing.

## Consequences

- A game's adapter may give more in the frames of a finished game than in those of a game in progress (`frames_once_over`).
- A change to a bot's evaluation changes the bar: it shows what the current code thinks, not the release that played.
- A stronger or weaker opponent is chosen by its release, no longer by its time.

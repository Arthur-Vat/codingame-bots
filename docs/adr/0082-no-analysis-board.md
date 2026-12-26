# 0082. No analysis board: the analysis engine fills the evaluation bar

- Status: accepted (owner, 2026-12-26)
- Date: 2026-12-26
- Supersedes: [0081](0081-one-game-screen-in-the-studio.md), decision 2, for the analysis board of a game with an engine, and decision 3, for "without a search"; [0032](0032-analysis-engine.md), decision 5, for the chart and where it runs (its iterations and seed stay), and decision 6
- Scope: framework

## Context

The analysis board is a second, older screen beside the game screen, kept for a game with an analysis engine. The owner wants one screen a game. On 2026-12-26 he asked, in the conversation:
- "Actually I want to get rid of the analysis board, i have the normal game screen with the evaluation bar right? If so get rid of the analysis board";
- asked whether to keep the suggested moves, the heatmap or the side lines: "No, you can get rid of everything as suggested".

Of the two games, only A Code of Ice and Fire had the bar on its game screen then. The suggestion he agreed to was to give Ultimate Tic-Tac-Toe the same one first.

## Decision

1. **No analysis board.** A finished game is looked at on its game screen. The engine's suggested moves, heatmap, chart and side lines are gone.
2. **The analysis engine fills the evaluation bar** of a game whose frames have no chances of winning: 50,000 iterations a position with a fixed seed, the position shown first. A draw counts as half a win for each side.
3. **It never runs on a game being played, nor while bots play each other in the page,** so that it cannot help a player or slow the bots down. A game saved before its end has no bar, since it may still be going on.

## Consequences

- A game without chances in its frames gets a bar from its analysis program, with no change to the front end beyond its renderer drawing it.
- The studio has no way to explore other moves; a game against oneself does it.

# 0082. No analysis board: the analysis engine fills the evaluation bar

- Status: accepted (owner, 2026-12-26)
- Date: 2026-12-26
- Supersedes: [0081](0081-one-game-screen-in-the-studio.md), decision 2, for the analysis board of a game with an engine; [0032](0032-analysis-engine.md), decision 6
- Completes: [0032](0032-analysis-engine.md), decision 5; [0081](0081-one-game-screen-in-the-studio.md), decision 3 (the bar's values come from the analysis program for a game whose frames have none)
- Scope: framework

## Context

The analysis board is a second, older screen beside the game screen, kept for a game with an analysis engine. The owner wants one screen a game. On 2026-12-26 he asked, in the conversation:
- "I want to get rid of the analysis board, I have the normal game screen with the evaluation bar";
- asked whether to keep the suggested moves, the heatmap or the side lines: "you can get rid of everything".

## Decision

1. **No analysis board.** A finished game is looked at on its game screen. The engine's suggested moves, heatmap, chart and side lines are gone.
2. **The analysis engine fills the evaluation bar** of a game whose frames have no chances of winning: 50,000 iterations a position with a fixed seed, the position shown first. A draw counts as half a win for each side.
3. **It never runs while a game is being played,** so that it cannot help a human against a bot or slow the bots down.

## Consequences

- A game without chances in its frames gets a bar from its analysis program, with no change to the front end beyond its renderer drawing it.
- The studio has no way to explore other moves; a game against oneself does it.

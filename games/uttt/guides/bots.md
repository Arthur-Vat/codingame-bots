# The bots

Every bot of this game, and what it is for. The released bot is `mcts`.

| Bot | Strategy | Purpose |
| --- | --- | --- |
| [first-valid](../bots/first-valid/) | Plays the first valid action listed. CodinGame shuffles that list, so this plays randomly there. | Proved the paste-to-CodinGame path (Phase 0, 2026-10-07) |
| [random](../bots/random/) | Plays a uniformly random valid action, seeded | Baseline for every rating; first bot built from shared crates |
| [greedy](../bots/greedy/) | Looks one move ahead: wins the game or a small board when it can, avoids handing the opponent either, or a free choice; random among equals | Fixed baseline about 500 Elo above random: the first release's opponent, and the arena's controls in CI |
| [mcts](../bots/mcts/) | Monte Carlo tree search (UCT, no playouts: since E018 the first visit to a node creates all its children and gives each the estimate of an NNUE, updated incrementally from the node's accumulators, a game-winning move scoring a win; selection uses each node's minimax value and its average, half and half since E020, plus since E030 a bias toward children the network rates highly, PUCT with priors `softmax(estimate / 0.05)` and weight 0.5 since E032) for 90 ms of 100, keeping its tree from turn to turn and proving wins and losses; plays a forced or game-winning action at once | The real bot: released as `uttt-v001`, then improved by experiments (see the journal) |
| [wood](../bots/wood/) | Perfect 3×3 tic-tac-toe; among moves that never lose, the one that wins most against random play | Promotion out of Wood league, whose boss plays randomly. Expected score against random play: 99.7% moving first, 95.8% moving second. On the 9×9 board it plays randomly. |
| [rules-check](../bots/rules-check/) | Plays randomly; every turn, compares CodinGame's valid actions with the engine's | Checking the engine against real CodinGame games, from Bronze league |
| [timing](../bots/timing/) | Plays a random valid action that wins no small board, holds each answer back from 95 ms on turn 2, one more millisecond each turn while it times a fixed workload (`uttt-v018`'s search), and prints each turn one line with all it measured in the game | Measuring CodinGame's time limit as a bot's clock sees it and CodinGame's speed against ours, in test games only ([below](codingame.md#measuring-the-time-on-codingame)) |

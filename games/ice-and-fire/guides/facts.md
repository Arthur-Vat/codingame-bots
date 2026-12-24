# Facts and baseline numbers

Where the rules come from, what is still open, and numbers measured on simple bots.

## Facts

The game is the second of this framework, named by the owner on 2026-10-17 (phase 7 of the [main roadmap](../../../docs/ROADMAP.md)). It began as a 10-day contest, now over; bots can still be submitted to it as a multiplayer game (source's README).

[RULES.md](../RULES.md) gives the rules with their edge cases and a source for each. In short: two players who play in turn, no hidden information (each turn gives both players' gold and income, the whole map, and every building and unit), and no randomness but the map, drawn from the game's seed. A game ends on a captured headquarters, on a losing answer or after 100 game turns, then on military power. The time limits are 1,000 ms for the first turn and 50 ms for the others. In the source, the players are `config/config.ini` (`max_players=2`) and `antiyoy/Constants.java` (`PLAYER_COUNT`, and `MAX_TURNS = 100`), and the map's generator is `antiyoy/GameState.java` (`new Random(seed)`).

### Leagues

The rules grow with the leagues: Wood 3 (level 1 units only), Wood 2 (levels 2 and 3), Wood 1 (mines), then Bronze and above with everything (towers) ([RULES.md](../RULES.md#leagues)). The leagues above Bronze are not in the sources; [ROADMAP.md](../ROADMAP.md#open-questions) holds what the API answered.

### Disagreements and points to settle

- The statement template declares five league levels; the referee knows four and treats every level from 4 up as Bronze (`game/Referee.java`, lines 66-86).
- Equal military power after 100 turns: the referee gives both players their score (`discriminateEndGame`); whether CodinGame then reports a draw is a platform fact not seen yet ([RULES.md](../RULES.md#platform-facts-to-check)), not guessed here.
- Red always plays first, and blue's extra cell at (11,10) offsets that (statement, "Expert Rules"). CodinGame gives a bot either seat: the `rules-check` bot played both (2026-10-19).
- The source is the `develop` branch at commit `efe9e78` (2020-11-25); CodinGame's referee may differ. The `rules-check` bot found no difference in 4 Bronze games (2026-10-19), and CodinGame's behaviour wins.

## Sources

| Short name | What it is |
| --- | --- |
| Statement | The statement template in the game's source, `config/statement_en.html.tpl`. The owner chose it on 2026-10-17 over pasting CodinGame's page; the page may have changed since the source was written, so the `rules-check` bot of stage 5 compares it with CodinGame's real games |
| Wood 3 page | CodinGame's statement of the game in Wood 3, pasted by the owner on 2026-10-19. It agrees with [RULES.md](../RULES.md) on every rule it states (the map, active cells, income and upkeep, the wipe-out when upkeep cannot be paid, level 1 units and their fights, training and moves, the end after 100 turns, the input and output), says that all the rules are unlocked in Bronze, and lists the rules added by Wood 2, Wood 1 and Bronze only |
| Source | The referee, [Azkellas/a-code-of-ice-and-fire](https://github.com/Azkellas/a-code-of-ice-and-fire) on its `develop` branch, commit `efe9e78`, in Java on CodinGame's game engine. File paths below are relative to `src/main/java/com/codingame/` |

**License of the source: GNU GPL version 3** (`LICENSE.md`). Under [ADR 0035](../../../docs/adr/0035-new-game-lifecycle.md), the source is read for facts only: nothing of it is translated or copied here, the statement template and its pictures included. Our rules, referee and engine are written from our own `RULES.md`.

## Numbers

Measured on 2026-10-19 with `cargo run --release -p ice-and-fire-policy --example numbers -- 1000`: Bronze games played in-process through the reference referee, one per map, on maps 0 to 999. `random` is the random bot's turn, `bronze` the Bronze bot's policy.

The arena, with real processes, agrees: `ice-and-fire-arena match` on its own maps, 500 pairs of the bot against a copy of itself, gave red 47.6% of 1,000 games with the random bot, inside the interval below, and 56.6% with the Bronze bot, a little under the interval below but near the 58.1% of the 10,000 maps. Its maps are others, and 1,000 games give about 1.6 points of noise.

| Red | Blue | Red's score | 95% interval (Wilson) | Red wins | Draws | Blue wins | Mean game turns | Median | Reach turn 100 | HQ captured | Ended on power |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| random | random | 48.0% | 44.9% to 51.1% | 480 | 0 | 520 | 70.6 | 71 | 42.8% | 57.4% | 42.6% |
| bronze | bronze | 61.0% | 57.9% to 64.0% | 610 | 0 | 390 | 15.0 | 13 | 0.2% | 99.8% | 0.2% |
| bronze | random | 100.0% | 99.6% to 100.0% | 1000 | 0 | 0 | 12.3 | 12 | 0.0% | 100.0% | 0.0% |

- **Seat advantage.** It depends on the bots, and it is large. With random turns blue is ahead: red scores 48.0% (46.3%, 45.3% to 47.3%, over 10,000 maps) (blue starts with one more cell, and the cause is not studied here). With the Bronze bot red is ahead: 61.0% (58.1%, 57.2% to 59.1%, over 10,000 maps), and games are a race to the enemy HQ, which moving first helps (not studied here either). The seat-swapped pairs cancel it, and each pair plays one map from both seats; no opening needs to be imposed. The score of a bot is the score of its pairs.
- **Game length** is in game turns (both players have moved), at most 100. Random turns: mean 70.6, median 71, 42.8% of the games reach turn 100 (HQ captures on that turn included). The Bronze bot ends games with a chain of trainings to the enemy HQ after a mean of 15.0 game turns (median 13), against random turns after 12.3; fewer than 1 in 100 games reach turn 100. A game between the engine's random players is 141.0 answers long on average in the arena, 70.5 game turns.
- **How games end.** 57.4% by HQ capture and 42.6% by military power at turn 100 for random turns; 99.8% by capture for the Bronze bot. The share that reaches turn 100 is the first column's figure, so a search bot that survives early rushes will play many more turns than these baselines do.
- **Draws.** Equal military power at turn 100 is a draw in our referee, not yet seen on CodinGame ([RULES.md](../RULES.md#platform-facts-to-check)): 0 of 3,000 games above, 7 of 10,000 random games (0.07%), none of 10,000 Bronze games. Draws do not matter to the SPRT.
- **Distinct answers per turn,** counted by trying each command on a copy of the position, between two players of the same kind, both seats pooled, at the start of the turn. "Cells units can move to" sums, over the units that can move, the cells each can end on. "Move sets" is the product of (1 + end cells), ignoring that units block each other and the order of commands. A turn also holds trainings and buildings, chosen among those listed, in an order.

| Players | Game turn | Units that can move | Cells units can move to | Trainings (level, cell) | Buildings | log10 of the move sets |
| --- | --- | --- | --- | --- | --- | --- |
| random | 1 | 0.0 | 0.0 | 6.0 | 0.5 | 0.0 |
| random | 5 | 1.5 | 4.5 | 3.3 | 0.3 | 0.9 |
| random | 10 | 3.8 | 11.2 | 19.4 | 4.9 | 2.2 |
| random | 20 | 11.7 | 29.0 | 74.4 | 19.7 | 6.1 |
| random | 40 | 18.6 | 29.6 | 55.4 | 17.4 | 6.8 |
| random | 60 | 22.2 | 24.1 | 37.9 | 12.6 | 5.9 |
| bronze | 10 | 4.9 | 10.5 | 85.9 | 14.4 | 2.3 |

Bronze games are too short to be sampled later. In the middle of a game between random players a turn offers about 10^6 to 10^7 move sets before trainings, buildings and orders, which fits the estimate in [MODEL.md](../MODEL.md).

- **How the SPRT draws its seeds.** The arena derives the seed of pair *n* from the tournament seed (`--seed`: for an SPRT, a seed from the candidate's name, [ADR 0066](../../../docs/adr/0066-fresh-maps-for-each-sprt.md); elsewhere `SEED=1` in [evaluation.env](../evaluation.env)); both games of the pair use it, so the pair plays one map from both seats, and the referee builds the map from that seed alone. The seed of each bot's own random choices is derived from the pair's seed, the seat and the bot's name. Two deterministic bots (the Bronze bot) therefore tie every pair against a copy of themselves, which makes the A/A control exact: Elo 0, verdict REJECTED after 30 pairs.

## Notes on the owner's criteria

The owner named these on 2026-10-13. They inform; they do not grade the game he chose.

- **Interest and research value.** A turn is a sequence of commands with an economy behind it, so it has far more answers than one move, and a search over single moves no longer fits as is. Cutting territory off gives tactical shots a search can find.
- **Source and license.** Public, under the GPL ([Sources](#sources)): the referee, engine and map generator are our own. Bots never need the generator, since CodinGame sends the map.
- **Studio.** A 12×12 grid with territory, units and buildings draws well; human play builds a turn of several commands before sending it.
- **Depth of the leaderboard.** Not in the sources. Measured later: see [ROADMAP.md](../ROADMAP.md#open-questions).

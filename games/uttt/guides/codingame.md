# On CodinGame

Pasting a bot there, and two bots made to be pasted into CodinGame: one checks our rules, the other measures its clock.

## Putting a bot on CodinGame

Each release has a GitHub release with its paste-ready file attached; the same file is in `releases/`. For any other bot:

1. Bundle it into one file: `scripts/bundle-bots.sh` writes `target/cg/uttt-<bot>.rs` for every bot. CI also publishes these files as the `paste-ready-bots-uttt` artifact of each run. The steps of CI that only this game needs (the arena games, the evaluation controls, the engine speed) are in [`ci.sh`](../ci.sh) ([ADR 0029](../../../docs/adr/0029-ci-scoped-by-area-and-game.md)).
2. In the CodinGame IDE for this game, select **Rust**, replace the editor content with the file, then click **Play my code** or **Submit**.

## Checking the rules on CodinGame

The parity tests prove the engine and the referee agree with each other, not that both agree with CodinGame. To check that, once in Bronze league or above:

1. Paste the bundled `rules-check` bot into the IDE and click **Play my code** a few times.
2. In the console, every turn prints a line ending with `N turns checked, M with differences`. Any difference is printed on a line starting with `rules-check: DIFFERENCE`, with the actions only one side listed.
3. When the bot's own move ends the game, it prints the result the engine expects, to compare with CodinGame's.

## Measuring the time on CodinGame

A bot times a turn from the moment the turn's first line arrives; CodinGame times it from when it sends the input. The `timing` bot measures how long CodinGame lets a bot think by its own clock, CodinGame's overhead between turns, and CodinGame's speed against ours, as A Code of Ice and Fire's does ([ADR 0048](../../../docs/adr/0048-ice-and-fire-codingame-speed.md), [ADR 0049](../../../docs/adr/0049-parallel-evaluations-and-nightly-league.md) decision 8).

It plays test games against itself (opponent `me`) through CodinGame's API ([ADR 0047](../../../docs/adr/0047-codingame-api.md)), or in the IDE; it loses its games on purpose, so it is never submitted. Each side's last line in a test game's log holds that side's whole game.

From turn 2 the bot holds each answer until 95 ms after the turn's first line, then one more millisecond each turn (100 ms on turn 7, 134 ms on a side's 41st and last possible answer). Its actions win no small board while another action remains, so most games against itself last 60 plies or more. While it holds, it runs units of a fixed workload: a new search of `uttt-v018`'s (its network, copied into the bot, and its settings) of 2,000 iterations from one middle-game position written in the bot; on the first turn it runs them for 500 ms. Each turn, before its hold, it prints one line:

```text
timing v1 first | turn:target/read/gap/policy/answer/speed | 1:-/0.01/-/0.01/500.12/331.5 2:95/0.01/503.2/0.01/95.00/340.2 ... 7:100/0.01/97.9/0.01/-/-
```

For each turn, by the bot's clock in ms: the target it holds to, when the rest of its input had been read, the gap from its previous answer to this turn's first line, the time to choose its action, when its answer left (`-` for the turn in progress) and the workload's speed in search iterations a millisecond. Reading a game:

- **The limit.** The last turn of the side CodinGame cut off has a target and no answer: the limit by the bot's clock lies between that target and the answer of the turn before. If the game ends before a cut, raise `RAMP_START_MS` for the next game.
- **The overhead.** Against itself, a side's gap is the other side's hold plus what CodinGame spends between the two: the referee and the input and output.
- **The speed.** The workload's iterations a millisecond, against ours with the same file: `CG_WORKLOAD_MS=1000 target/release/uttt-bot-timing` prints 10 stretches.

In our arena at time scale 1 the bot is cut off on turn 7, when its hold first passes 100 ms. On a session's machine (4 CPUs, Rust 1.90.0, 2026-11-05) its workload ran about 300 to 390 iterations a millisecond, one copy at a time; the machine was as unsteady on Ice and Fire's workload. A line is about 50 characters, then about 30 a turn.

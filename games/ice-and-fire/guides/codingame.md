# Probes of CodinGame

Three programs to play on CodinGame: one checks our rules, one measures its clock, one its speed.

## Checking the rules on CodinGame

The parity tests show that the engine and the referee agree, not that either agrees with CodinGame. The `rules-check` bot checks that, and logs CodinGame's maps to set beside the generator's ([ADR 0041](../../../docs/adr/0041-ice-and-fire-source-maps-from-a-spec.md), decision 4). Run it in Bronze or above (it assumes the Bronze rules):

1. Paste `target/cg/ice-and-fire-rules-check.rs` (`scripts/bundle-bots.sh ice-and-fire`, or the CI artifact `paste-ready-bots-ice-and-fire`) into the IDE and click **Play my code** a few times, against different opponents.
2. Check that the MAP lines show both `red` and `blue`, and say so if they all show one seat: the rules differ between the seats, and each seat's first turn is checked.
3. For each game, copy from the console: the `rules-check: MAP ...` line, the last `rules-check: turn N, X checks, M differences` line, every `rules-check: DIFFERENCE` line, and the result on the end screen.

- **What it checks** each turn: the input alone (active cells, incomes, units on inactive cells, buildings), and the input against what the engine predicted after the bot's own commands. After a wipe-out, the income from before it is allowed.
- It prints `rules-check: EXPECT win for <red|blue> (HQ captured)` when its commands take the enemy HQ, and on turn 100 both military powers and the expected result, to compare with the end screen. Equal powers print as a draw, which RULES.md does not confirm.
- It answers `WAIT` to input it cannot read, a difference too. With `CG_RULES_CHECK_STRICT` set it exits at the first difference (CI only: the owner cannot set it on CodinGame).
- The MAP line is `rules-check: MAP <red|blue> <144 characters, row by row> <mine spots as x,y separated by spaces>`, with `#` for a void cell and `.` for any other.
- **It cannot check** the opponent's commands, gold and upkeep (only its income is shown), the order of its actions, the time limits, or the leagues below Bronze. Ids of the bot's new units are a guess: it only checks that they come after those it has seen. How CodinGame picks seats and map seeds is not in the input.

## Measuring the time on CodinGame

A bot times a turn from the arrival of its first line; CodinGame times it from when it sends the input. The `timing` bot measures how long CodinGame lets a bot think by its own clock, the overhead between turns, and CodinGame's speed against ours. Its three games of 2026-10-31 found a cut at about 63 ms and a machine 1.6 to 1.8 times slower than a session's ([docs/CODINGAME.md](../../../docs/CODINGAME.md#measured-in-a-code-of-ice-and-fire)). Run it in the IDE only: it loses on purpose, so never submit it.

1. Paste `target/cg/ice-and-fire-timing.rs` (built as above) into the IDE, set it to play against itself, and click **Play my code** a few times. Neither side takes the HQ, so a game lasts until CodinGame cuts one off.
2. For each game, copy the last line the console shows for red and for blue: each holds the whole game so far.

From turn 2 it holds each answer until 42 ms after the turn's first line, then 1 ms more each turn (50 ms on turn 10, at most 120 from turn 80). While it holds, it runs units of a fixed workload (500 ms on the first turn). Each turn it prints one line before its hold:

```text
timing v1 red | map <144 cells, # void> <mine spots x,y> | turn:target/read/gap/policy/answer/speed | 1:-/0.00/-/0.1/500.22/19.9 2:42/0.01/501.3/0.1/42.00/20.8 ... 10:50/0.01/49.9/0.1/-/-
```

Each turn gives, by the bot's clock in ms: the target, when the rest of the input had been read, the gap from the previous answer to this turn's first line, the policy's time, when the answer left (`-` for the turn in progress), and the workload's units a millisecond. A line is about 240 characters for its start and map, then about 30 a turn.

- **The limit.** The last turn of the side cut off has a target and no answer: the limit lies between that target and the answer of the turn before. (The other side's last turn shows no answer either, since its line comes before its hold; its answer was accepted if the game went on.)
- **The overhead.** Against itself, a side's gap is the other side's hold (its answer time on the same turn number, or the turn before for red) plus what CodinGame spends between them.
- **The speed.** Compare the units a millisecond with ours, from the same file.

In our arena (exactly 50 ms from sending the input, at time scale 1), the probe against itself was always accepted at 49 ms; at 50 ms some games cut it off and others not, so the limit by a bot's clock moves by about a millisecond: read several games. Its gaps were the other side's hold plus 0.5 to 1.6 ms, and its workload ran 14 to 22 units a millisecond (Intel Xeon at 2.8 GHz, Rust 1.90.0, 2026-10-30).

## Measuring the speed on CodinGame

The frozen file [`calibration/ice-and-fire-search.rs`](../calibration/ice-and-fire-search.rs) is the plan bot of `ice-and-fire-v056` with another loop: it searches eight fixed positions, 500 tries each, whatever the game shows. Every evaluation runs it to set its time scale ([arena guide](arena.md#evaluation-at-codingames-speed), [ADR 0083](../../../docs/adr/0083-ice-and-fire-calibrated-on-the-bots-own-search.md)).

- **In a game,** it runs all eight for 500 ms on the first turn, then one a turn, answers `WAIT`, and prints `speed <turn> <position> <tries> <microseconds>` to stderr. Never submit it.
- **With `CG_WORKLOAD_MS` set,** it plays no game and prints ten measures of its speed, in tries a millisecond.
- **A game's speed:** the median tries of each position after the first turn, summed over the eight, over the sum of their median times.

**The games `CG_SPEED` comes from** (2026-12-31, against itself, 198 turns each, no late answer): the median of the last column, 23.2.

| Played at (UTC) | First turn, tries a millisecond | Turns after it |
|---|---|---|
| 16:46 | 22.9, 20.9, 21.3, 21.9 | 23.5, 23.0, 22.5, 22.8 |
| 17:27 | 22.4, 20.3, 24.1, 24.3 | 23.4, 20.9, 23.9, 24.2 |
| 18:02 | 31.2, 23.5, 29.7, 22.4 | 30.8, 22.6, 31.0, 23.5 |
| 18:37 | 20.6, 23.3, 20.1, 20.1 | 21.9, 25.2, 21.9, 21.1 |
| 20:18 | 20.3, 24.4, 22.5, 20.3 | 23.1, 25.5, 23.6, 21.2 |

Two games of the twenty ran at 31, on faster machines: a game's speed is a matter of luck there.

**To make another one** for a later bot: take `session.rs` of commit f306f96d (branch `claude/ice-and-fire-speed-source`, or `claude/archive` once archived) in place of the bot's, and leave its `limit` out of `main.rs`, as that commit does. Bundle it, play about 20 test games against itself over several hours, then run it on GitHub's machines as a loop and inside games: both should give the same speed (within 2% for this one).

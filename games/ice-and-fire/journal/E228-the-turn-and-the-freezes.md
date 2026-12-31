---
id: E228
date: 2026-12-31
pull_request: none
parent: ice-and-fire-v056
hypothesis: "A turn as long as the machine's freezes allow loses fewer games to time on CodinGame than 54 ms always, and searches longer in calm games."
short: "Turns of 56 ms until the machine freezes, shorter ones after, beat `ice-and-fire-v056`"
change: "An answer leaves at 56 ms while no freeze was seen in the game, 50 after one, 46 after more, for 54 always; a freeze that ends past 30 ms of a turn makes it answer at once."
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "+2.0 [-2.7, +6.7] over 8,000 pairs at 57 ms (run 53009435463)"
decision: pending
cg_rank: not reported
---

## In short

- **The owner's question,** 2026-12-31: "Could you try to optimize search time again to get closer to the limit? Reason about elo gain".
- **A longer turn for every game would lose Elo.** Time brings 87 Elo a doubling, so 58 ms for 54 brings some +8; but it loses more games to freezes, and each 1% of games lost to time costs some 10 Elo to a bot that wins 83% of them.
- **A turn that follows the freezes gains,** by the model below: some +4 in a calm hour, +8 in an average one, +20 in a bad one. Estimates, not measured: the arena's machines hardly freeze.
- **In the arena, level with v056:** +2.0 [-2.7, +6.7] over 8,000 pairs at 57 ms (run 53009435463). It answered late in 76 of 16,000 games, v056 in 20.
- **56 ms for 57** since then: worth the same in the model, and further from the cut.

## What time costs

`ice-and-fire-v056` lost 4 of its 160 ranking games to time (2.5% [0.7, 6.3]), of 27 lost, at an hour that the check before the submission called calm. Its answers leave at 54.1 ms at the median, 56.0 at 99%.

The probes of [E227](E227-faster-and-its-own-games.md#when-codingame-cuts-an-answer) (80 games on CodinGame, 10,271 turns, every pause of the clock noted) say how freezes come:

- **In groups within a turn.** In the 10 ms after one of more than 4 ms ends, another of more than 6 comes at 20.7 a second (32 in 1.55 s), for 0.48 a second before any. Many start 1.0 or 4.0 ms after the last ended, as when a scheduler shares the core between two programs.
- **In groups within a game.** The first of a turn comes at 0.30 a second while the game has had none, 0.39 after one, 1.02 after four.
- **For 12.5 ms at the median,** 25.6 at 95%.
- **The first turn says little:** after one without a freeze (136 sides, 0.3 s in the probes) they come at 0.45 a second, after one with some (24 sides) at 0.61.

A simulation of games with these rates, lengths and groups, for a bot that wins 83% of its games; Elo over v056, on the ladder:

| Answers leave at | Very calm hour | Calm | Average | Bad |
|---|---|---|---|---|
| 54.2 ms, v056 (games lost to time) | 0.9% | 1.9% | 4.1% | 7.2% |
| 56 ms | +2.1 | -1.1 | -5.7 | |
| 58 ms | +3.8 | -3.1 | -12.8 | |
| 60 ms | +5.3 | -5.0 | -21.0 | |
| 54.2, at once after a freeze past 30 ms | +1.2 | +1.8 | +4.8 | +9.6 |
| **57 / 50 / 46 by freezes seen, and at once** | **+4.0** | **+3.7** | **+8.4** | **+23.2** |
| 60 / 50 / 46, and at once | +6.4 | +3.0 | +6.6 | +18.2 |
| 58 / 50 / 46, never at once | +3.4 | +1.7 | +3.4 | +14.8 |

- The model's losses to time in a calm hour (1.9%) are within the interval of the 160 games. In average hours, 4,985 older ranking games with their answers moved to 54.4 ms give 4.9%.
- **57 and not 58 or more:** those older games lose far more from 58 ms on than the model says (2.6% at 58 and 6.0% at 59 in quiet hours, for 0.7% at 54.4), since a few answers leave 1 or 2 ms late without a freeze.
- A length that follows the rate of freezes smoothly does no better than the three steps.

## How the bot sees a freeze

Every reading of the clock goes through one function, which counts a gap of more than 6 ms since the last one. The search reads it some 2,200 times a turn. On this session's machine the longest work between two readings took 2 to 3 ms, while the opponent answers again (`crossed`), so the clock is read there too: on CodinGame's slower processor it could have passed for a freeze. Noting freezes from 6 ms rather than 4 costs under 1 Elo in the model.

## In the arena

Run 53009435463 (commit 9a367f20, 8,000 pairs on 15 runners): **+2.0 [-2.7, +6.7]** over v056, for the +4 to +6 that 3 ms more should bring in games without freezes. It answered late in 76 of its 16,000 games, v056 in 20: some 0.35% more games lost, about 1 Elo of what is missing.

So the first length goes from 57 to 56 ms. The model run again with freezes noted from 6 ms, Elo over v056 (very calm, calm, average, bad hour):

| First length | Very calm | Calm | Average | Bad |
|---|---|---|---|---|
| 54.2 ms | +0.6 | +3.0 | +11.7 | +27.1 |
| 55 ms | +1.8 | +3.6 | +11.0 | +26.5 |
| **56 ms** | **+3.3** | **+3.8** | **+10.4** | **+25.4** |
| 57 ms | +4.5 | +4.0 | +9.4 | +24.0 |
| 58 ms | +5.4 | +4.2 | +8.4 | +23.2 |

Not played at 56 ms on its own: it is the base of the improvements that follow (ADR 0062, a gain below +15 waits).

**The rows' tables** now have room for 32,768 rows from the start, for 16,384 (E227's known limit): room not used costs nothing, and growing took 8 ms or more.

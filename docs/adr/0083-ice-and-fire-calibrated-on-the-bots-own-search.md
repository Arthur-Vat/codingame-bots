# 0083. A Code of Ice and Fire: machines calibrated on the bot's own search

- Status: accepted (owner, 2026-12-31)
- Date: 2026-12-31
- Completes: [0070](0070-ice-and-fire-frozen-calibration-workload.md), decisions 1 and 2 (the frozen file and `CG_SPEED`)
- Scope: ice-and-fire

## Context

[0070](0070-ice-and-fire-frozen-calibration-workload.md) sets each machine's time scale from a frozen file, a workload of the engine and of the first bots' policy, which ran at 35 units a millisecond on CodinGame. The bot has since become something else: most of its time goes to neural networks, whole numbers eight at a time.

The owner asked on 2026-12-31 whether the calibration is right, on every machine, and whether measuring once is enough. A first look, with an earlier bot of E227 and 6 test games ([journal](../../games/ice-and-fire/journal/E227-faster-and-its-own-games.md#does-the-calibration-still-stand-for-the-bot), run 52976847906): at the scale of 0070, the arena gave it 1.41 times CodinGame's work on the commonest machine (AMD EPYC 7763), 1.16 to 1.23 on four other kinds, 0.92 on one (AMD EPYC 9V45). The figures of the frozen file, below, replace these.

- **Processors do not rank the same for two kinds of work.** 0070's workload is 2.0 times as fast on the 9V45 as on the 7763, the bot's search 1.55 times.
- **The bot before it, `ice-and-fire-v055`,** would need another scale on the 7763 (0.93 where the bot of that first look needs 1.04): no single workload stands for every bot.
- **A machine keeps its speed:** most stay within 2% of their first measure over 15 minutes, one moved by 4%, Intel ones by up to 5%, the only 9V45 by 9%. One measure at the start of a job is enough.

The owner chose to replace the workload, right after the release of `ice-and-fire-v056`, so that this release's SPRT kept the scale of its judgement.

## Decision

1. **Every calibration runs the bot's own search.** The frozen file is `games/ice-and-fire/calibration/ice-and-fire-search.rs`: `ice-and-fire-v056` searching eight positions of its games from nothing, 500 tries each. A unit is a try. It is built from commit f306f96d and never changes.
2. **`CG_SPEED` is its speed on CodinGame, 23.2 tries a millisecond:** the median of 20 test games through the API, played over three and a half hours, each game's speed being that of its turns after the first. They ran at 20.9 to 31.0, half of them between 22 and 24 (their list is in the [CodinGame guide](../../games/ice-and-fire/guides/codingame.md#measuring-the-speed-on-codingame)).
3. **It is replaced when the bot's work changes in kind,** such as other networks or another way to compute them, not at each release. As 0070 says, a new workload is a new file with its own `CG_SPEED` from new games and a new record.
4. **The rest of the calibration does not change:** one measure at the start of each job, on as many copies as games at once, 13 ms allowed beyond 50 and the floor of 6 ms ([0064](0064-ice-and-fire-tolerance-floor.md)).

## Consequences

- **The work is CodinGame's on every kind of machine seen.** On 16 machines of seven kinds (run 53002221955), games at the new scale give the bot 0.98 to 1.00 of CodinGame's work, where 0070's scale gives 1.12 to 1.46.
- **Turns are shorter:** by 32% on the 7763, 12 to 24% on the others. Games end sooner, and so do the runs.
- **Results of the two scales do not compare exactly.** Each report gives its scale. The judgement of `ice-and-fire-v056` over `ice-and-fire-v055`, 8,000 pairs, gives +89.1 [+83.8, +94.4] at the new scale (run 53003932615, with a first `CG_SPEED` of 22.9, 1% less time) and gave +87.9 [+82.6, +93.2] at 0070's. Late answers of the new bot went from 22 to 54 in 16,000 games, 0.3%, where 1% is allowed; CodinGame's own test games had none in 1,275 answers.
- **A bot whose work is of another kind** is not timed as exactly: the fixed opponents of the league, and the releases before the networks.
- **CodinGame's own machines differ between games,** which no setting here removes, and may differ between days: 0070's workload ran there at 35 on 2026-12-17 and at 31.6 on 2026-12-31. The 20 games are of one afternoon; `CG_SPEED` is worth measuring again on another day.

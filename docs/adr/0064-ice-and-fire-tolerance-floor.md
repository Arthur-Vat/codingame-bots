# 0064. A Code of Ice and Fire: a floor of 6 ms on the calibrated tolerance

- Status: accepted (owner, 2026-11-29)
- Date: 2026-11-29
- Supersedes: [0048](0048-ice-and-fire-codingame-speed.md), decision 1, the tolerance's formula only
- Scope: ice-and-fire

## Context

[ADR 0048](0048-ice-and-fire-codingame-speed.md) plays every strength evaluation of A Code of Ice and Fire at CodinGame's speed, calibrated on each machine. The time scale is CodinGame's workload speed over the machine's. The tolerance that the arena adds to each scaled limit, without telling the bots, is CodinGame's 13 ms beyond its stated 50, times the scale. ADR 0048 measured the usual GitHub runners at about 13.4 units a millisecond with four games at a time, which gives a scale of about 0.82 and a tolerance of 11 ms. Its fastest runner gave about 0.45 and 6 ms.

On 2026-11-29 the SPRT of `ice-and-fire-v037` (#423) ran three times.
- **The runners.** They measured 24 to 51 units a millisecond, two to four times ADR 0048's: scales of 0.22 to 0.46, tolerances of 3 to 6 ms.
- **The first two runs.** Both passed the strength bound and were rejected because the candidate lost more than 1% of its games on time. The baseline, `ice-and-fire-v036`, timed out about as often in the same games: 33 against 38, then 26 against 17.
- **By time scale.** In the second run's block results, the timeouts of both bots rose as the scale fell: about 1% of games at 0.22 and 0.27, about 0.5% at 0.31, about 0.3% at 0.46.
- **The third run.** It drew slower runners, five of eight at 0.46, and was accepted with 15 timeouts against 14.

A bot's own budget is scaled, so a bot never plans to use the tolerance: it absorbs only the machine's stalls. Stalls last a few milliseconds whatever the machine's speed, so a tolerance scaled down to 3 or 4 ms no longer absorbs them. Strength tests then fail on faults that belong to the runner rather than to the bots.

The owner asked for the SPRT to be rerun once and for the calibration on fast runners to be studied. Shown the options, he chose (2026-11-29, in a form, "Floor the tolerance at 6 ms (Recommended)") a floor on the tolerance. He preferred it to playing fewer games at a time on fast runners (truer proportions, but each SPRT about twice as long) and to leaving ADR 0048 as it was.

## Decision

1. **The calibrated tolerance is CodinGame's 13 ms times the scale, rounded, and never less than 6 ms.** The floor is `CG_MIN_TOLERANCE_MS` in the game's `evaluation.env`. When it is empty or absent, there is no floor. The rest of ADR 0048 stands: the scale, the bots' own scaled budgets, the timeout cap and the calibration of each job.
2. **The floor is a fixed number of milliseconds, not a share of the limit.** It stands for the runner's stalls, which do not scale with the machine's speed. It changes only on evidence of timeouts that both bots share, cited in a new record.

## Consequences

- On runners at a scale above about 0.42, where 13 × scale rounds to 6 ms or more, nothing changes. On faster ones the tolerance is 6 ms where it was 3 to 5. That is the margin at which timeouts fell to about 0.3% of games on 2026-11-29.
- A bot that overran its own budget by more than the scaled 13 ms but less than 6 ms would no longer lose that game on a fast runner. The bots stop by their own scaled hard limit (56 ms of CodinGame's time), so this matters only for stalls and overruns, which CodinGame's own timeouts (counted in each release's journal entry) still show.
- Results played before this record keep their settings; the SPRT and league reports name the tolerance of each run.
- `scripts/lib/evaluation.sh` reads the optional floor, `games/ice-and-fire/evaluation.env` sets it to 6, and `scripts/tests/league-replay-test.sh` checks it. Ultimate Tic-Tac-Toe sets no floor; giving it one would be a decision of its own.

# 0078. Experiments hold sixteen machines together

- Status: accepted (owner, 2026-12-25)
- Date: 2026-12-25
- Supersedes: [0076](0076-experiments-leave-machines-free.md) decision 1
- Scope: framework

## Context

Decision 1 of 0076 lets screenings and studies together hold at most 14 of the 20 GitHub machines of the account, so that 6 stay free for pull requests. On 2026-12-25 the owner asked to use 16 for training and generation.

Measured from the start and end times of the jobs, over the 24 hours before 2026-12-25 06:54 UTC:

- Experiments held 307 machine-hours of the 336 allowed (91%).
- Jobs other than experiments needed more than 4 machines at once during 9.4% of the day, more than 6 during 5.6%, and at most 14.
- Since the limit began (2026-12-24 17:31 UTC), 13 of 350 such jobs waited more than 5 minutes for a machine, the longest 5.8 minutes.

An SPRT plays on 8 runners, which are not counted among the machines of the experiments: when experiments hold 16, it starts on the 4 left and takes longer.

## Decision

1. **Screenings and studies together hold at most 16 machines,** so that 4 stay free for pull requests and the other workflows.
2. **A single screening keeps at most 14 runners.** The owner's request was about training and generation. A single study may use all 16.

## Consequences

- Work that can be cut into parts gets up to 14% more machine time.
- One training gains nothing: it runs on one machine.
- During a full experiment, the checks of pull requests and the SPRT wait longer. If that hinders, the limit goes back to 14.

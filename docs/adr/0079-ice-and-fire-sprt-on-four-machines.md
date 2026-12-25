# 0079. A Code of Ice and Fire's SPRT plays on four machines

- Status: accepted (owner, 2026-12-25)
- Date: 2026-12-25
- Supersedes: [0074](0074-the-sprt-shares-its-pairs-between-runners.md) decision 8, for A Code of Ice and Fire
- Scope: ice-and-fire

## Context

Decision 8 of 0074 keeps every SPRT on 8 machines. On 2026-12-25 the owner proposed fewer when a judgement has shown a large gain, since the SPRT is then short. The last three releases of A Code of Ice and Fire came after such a judgement, of 8,000 pairs ([0073](0073-campaigns-judged-by-a-fixed-size-run.md)).

- The SPRTs of `ice-and-fire-v048`, `v049` and `v050` were accepted after 400, 160 and 240 pairs.
- `v050`'s was played twice, while other jobs held most machines: by 3 runners in run 51685507010 and 4 in run 51687028573. The rest of the 8 started 13 seconds before the verdict at the earliest.
- Experiments may hold 16 of the account's 20 machines ([0078](0078-experiments-hold-sixteen-machines.md)), which leaves 4.
- The SPRT's coordinator takes one more machine than its runners.

## Decision

1. **The SPRT of A Code of Ice and Fire plays on 4 runners** (`SPRT_RUNNERS` in `games/ice-and-fire/evaluation.env`). The bounds, the error rates, the cap and the pairs counted do not change (0074, decision 3).
2. **Ultimate Tic-Tac-Toe keeps 8.** None of its SPRTs has come after a judgement so far, and they can be long.

## Consequences

- An SPRT holds 5 machines with its coordinator, in place of 9, and fewer pairs are lost when the verdict comes.
- At about 54 pairs a minute for each runner, from the simulation in 0074, a test of 240 pairs takes about 1 minute of play in place of half a minute, one of 3,000 pairs 14 in place of 7, and one that reaches the cap of 8,000 pairs 37 in place of 19.
- A release without a large gain at its judgement waits longer for its verdict. If such releases become common, the number goes back up.

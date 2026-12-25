# 0074. The runners of an SPRT share its pairs

- Status: accepted (owner, 2026-12-23); decision 8 superseded for A Code of Ice and Fire by [0079](0079-ice-and-fire-sprt-on-four-machines.md)
- Date: 2026-12-23
- Supersedes: [0049](0049-parallel-evaluations-and-nightly-league.md) decision 1, for how an SPRT's pairs are split between runners
- Scope: framework

## Context

Under [0049](0049-parallel-evaluations-and-nightly-league.md), each of an SPRT's 8 runners played a tournament of its own, and the test counted rounds: one block of 10 pairs from every runner. GitHub's machines differ in speed by a factor of two, so every round waited for the slowest, and what the others had played beyond it was thrown away. One SPRT counted 2,320 of the 4,620 pairs played ([0066](0066-fresh-maps-for-each-sprt.md)), the last one of `ice-and-fire-v046` 1,440 of at least 2,200. Time went to three more places: each runner compiled the same programs, all of them waited for the smoke test, and results travelled every 2 minutes, to stay within the API's limit of requests.

On 2026-12-23 the owner asked for the runners to be used fully ("Don't some runners finish earlier? Could we make sure the usage is maximized?"). [0073](0073-campaigns-judged-by-a-fixed-size-run.md) did so for fixed-size runs, whose pairs the runners share in blocks, and left the SPRT for a change of its own, since it decides what is merged. The owner then asked for that change.

An SPRT differs from a fixed-size run in one way that matters: it stops, so which pairs count when it stops must not depend on their results. A long game is not a random game.

## Decision

1. **The runners of an SPRT share one numbered list of pairs.** A pair's games depend on its number and the test's seed ([0066](0066-fresh-maps-for-each-sprt.md)) only. The pairs are cut into blocks of 20 consecutive pairs. A runner claims one of the lowest free blocks when it is about to run out of games, and hands each block in as soon as it is played.
2. **Blocks count in the order of their numbers, whoever played them and whenever they finished.** The coordinator counts the unbroken run of blocks from the first pair on: a block that is finished early waits for those before it. When two runners played the same block, the copy of the one that claimed it first counts, which is settled before either has played.
3. **The test itself does not change:** the same bounds, error rates and cap, checked after every 80 pairs as before, so the simulation behind that number still holds (`games/ice-and-fire/evaluation.env`). The number of runners no longer enters it: more runners make a test shorter, and count the same pairs.
4. **A block that is claimed and never handed in ends the test with an error,** not with a verdict, after 15 minutes. A runner that fails makes the run fail, whatever the verdict.
5. **The programs are compiled once, and the smoke test runs beside the SPRT,** on the coordinator's machine, which has nothing else to do. A candidate that fails it stops the runners, and that is the result.
6. **A test without a verdict fails,** whatever the reason it ended for: the last step asks for a result, and a request to GitHub that is never answered is given up after a minute.
7. **A test has at most 400 blocks,** as many as 8,000 pairs make. A block leaves two artifacts, and GitHub's client lists no more than 1,000 of a run: a run that reaches them ends with an error.
8. **An SPRT stays on 8 of GitHub's ordinary machines.** ARM ones wait for what 0073, decision 6, asks of them.

## Consequences

- A test is over sooner. Of two SPRTs of A Code of Ice and Fire that counted 720 pairs each, the one before this record had its verdict 8 minutes 37 seconds after it started (run 50501745222), the one after it 3 minutes 29 (run 51456550172). In 10 minutes, 3,120 pairs were counted (run 51457786270), where 1,440 were (run 50563215737).
- Of the pairs played, 80% counted in that test of 720 pairs, 92% in that of 3,120.
- Some pairs are still played for nothing: those in progress when the verdict comes, 190 to 300 in the trials with 8 runners, whatever the length of the test. More runners would shorten a test and waste more: in a simulation with the runners' measured speeds, a test of 720 pairs takes 2.0 minutes of play with 8 runners and 1.4 with 16, one of 3,040 pairs 7.1 and 3.8.
- A candidate's SPRT plays other games than it would have before this record, since a pair's seed no longer comes from its runner. Earlier results stand.
- A candidate that fails its smoke test costs a minute or two of the 8 runners, where it cost none.
- Decisions 6 and 7 come from a trial made to reach the cap (run 51460513574): past 1,000 artifacts, 55 of its 480 blocks never showed to the coordinator, whose script then ended without an error and without a verdict, and the run was green. The likely cause is a connection dropped in the middle of an answer, which reproduces that ending. With the two rules, a trial to a cap of 400 blocks counted all of them and left 836 artifacts (run 51463334196). Fixed-size runs share the code that gives up a request.
- A higher cap needs larger blocks.
- The arena's options that played one runner's tournament in blocks are gone (`match --shard`, `--block-pairs`, `--block-dir`), and `sprt-check` refuses a game that is in two blocks, and a block that does not hold exactly its own pairs.

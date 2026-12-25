# 0080. A fixed-size run grows with the free machines

- Status: accepted (owner, 2026-12-25)
- Date: 2026-12-25
- Supersedes: [0076](0076-experiments-leave-machines-free.md) decision 2, for the fixed-size runs started with `runners` set to `auto`
- Scope: framework

## Context

A judgement of 8,000 pairs ([0073](0073-campaigns-judged-by-a-fixed-size-run.md)) needs 8 runners, and decision 2 of 0076 refuses a run whose machines do not all fit beside the experiments in progress. On 2026-12-25 the judgement of `ice-and-fire-v051` waited 20 minutes beside 3 to 7 idle machines. The owner asked for a run that adapts to the machines there are.

- The runners of a run already share its pairs in blocks (0073, decision 3): each claims the next one, so a runner may join at any time.
- A runner plays its first pair about 20 seconds after its job starts.
- With that morning's free machines, a simulation ends the run at 07:39 when it starts on the 4 that were free and counts them again every 5 minutes, at 07:49 when it waits for 8, and at 07:50 when it starts on 4 and stays there.

## Decision

1. **A fixed-size run started with `runners` set to `auto` takes the machines that are free,** from 1 to 14, within the limit of [0078](0078-experiments-hold-sixteen-machines.md). It is refused when none is, and when its variants need more than 800 blocks or more than 16,000 pairs in all.
2. **It counts the free machines again about every 5 minutes, five times, and takes them too.** One of its runners, the scout, stops after 5 minutes so that a job can count, and the next scout takes its place: no machine is held only to wait.
3. **What counts does not change.** The pairs, their maps and the rule for a block played twice are those of 0073, so neither the number of runners nor the moment they join depends on a result.
4. **A judgement is started with `auto`.** A number of runners can still be given.

## Consequences

- A judgement starts when it is ready, and idle machines work for it.
- Two runs that count at the same moment can both take the same machine: the experiments may then hold a few more than their limit until the first one ends.
- A run that finds few machines, and no more later, holds them for longer than the 20 minutes that 0076 asks of the parts of a study.
- A runner that joins stops claiming 300 minutes after it began to play, so that its job ends and keeps its games before GitHub cancels it. Pairs left then are reported missing.
- When a count of the machines fails, its scout plays on alone. When a scout fails, the machines are not counted again: the runners there finish the pairs, and a lone scout leaves them missing.
- While a growing run builds its bots, a few minutes, other runs count it as 14 machines.
- Between a lone scout's end and the next one, some seconds, other runs count it as 0 machines, so one machine too many can be held.

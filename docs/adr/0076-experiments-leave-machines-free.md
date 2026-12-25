# 0076. Experiments hold at most 14 machines together, in parts of about 20 minutes

- Status: accepted (owner, 2026-12-24); decision 1 superseded by [0078](0078-experiments-hold-sixteen-machines.md), decision 2 by [0080](0080-fixed-size-runs-grow-with-the-free-machines.md) for fixed-size runs started with `auto`
- Date: 2026-12-24
- Supersedes: [0073](0073-campaigns-judged-by-a-fixed-size-run.md) decision 5
- Scope: framework

## Context

GitHub runs [20 jobs at once](https://docs.github.com/en/actions/reference/limits) for the account, and a job that finds no free place waits for one in the order it came. On 2026-12-24, studies (`study.yml`) and screenings (`screen.yml`) took 90% of the machine time, and 17 to 20 machines were busy at most hours. Little was idle: the trouble was the order. A study's parts lasted an hour each, so a check that takes 2 minutes waited up to 49 minutes behind them, and a job of an SPRT up to 67. Decision 5 of 0073 limits each run to 16 runners, which does nothing about two runs at once.

The owner asked for a better use of the runners, and agreed to keep machines free for pull requests and to cut experiments into shorter parts.

GitHub can queue any number of jobs behind a named place (a concurrency group with `queue: max`), which would hold the limit by itself. The linter of the workflows, actionlint, refuses that option up to its newest version, 1.7.12, and an exception in a required check is not worth it here.

## Decision

1. **Screenings and studies together hold at most 14 machines,** so that 6 stay free for pull requests and the other workflows. A single run may use them all.
2. **A run says how many machines it uses, and does not start when they do not fit beside the experiments in progress.** Its plan refuses it before anything is compiled, and says how many are left (`scripts/machines.sh`). Of two runs started together, the older one wins. The session that wanted it starts it again later, or with fewer machines.
3. **A study is cut into parts of about 20 minutes when its work can be cut.** There may be more parts than machines, up to 60: they run in turn. Work that cannot be cut, such as the training of one network, runs on one machine for each piece.

## Consequences

- An experiment that would fill the 20 machines alone takes up to 43% longer.
- Each part compiles its programs again, for about a minute: around 5% of a part of 20 minutes, 3 more points than of an hour.
- Runs no longer wait on GitHub behind one another: whoever starts experiments starts the next one when the machines are free.
- A study or a screening started from a branch older than this record keeps the older workflow, which does not check: such a branch takes `main` in first. The others still count its machines.
- The jobs that plan, compile and sum up are not counted: one or two of a run at a time, for a few minutes. A screening compiles no more variants at once than it has runners.
- Only a run's plan checks the machines, so a new run is started, never the failed jobs of an old one alone.
- Training runs (`train.yml`), the league and the collection of games are not counted.
- When the account's limit changes, so does the number at the top of `scripts/machines.sh`.

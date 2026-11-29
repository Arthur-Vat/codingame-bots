# 0065. Finished branches archived into one branch, then deleted, by hand

- Status: accepted (owner, 2026-11-29)
- Date: 2026-11-29
- Supersedes: [0021](0021-prune-finished-branches.md), decision 2's weekly schedule and decision 3's rule for `claude/` branches with no pull request
- Scope: framework

## Context

[ADR 0021](0021-prune-finished-branches.md) has a workflow delete finished `claude/` branches, weekly and by hand. Its rule deletes a branch only once all its pull requests are closed and it still points at the last one's head, since GitHub keeps a closed pull request's commits. Every other branch stays, including those with no pull request.

Most experiment branches never have a pull request of their own. Their variants are screened from commits on the branch, and the journal entry that cites those commits by SHA lands from another branch. On 2026-11-29 the repository had 66 branches: about 50 were finished experiments, studies and screenings of A Code of Ice and Fire with no pull request, and 5 were session branches left over. Two pull requests from 2026-11-26 were still open. Deleting a branch with no pull request would leave the commits its journal entry cites unreachable, and GitHub may drop unreachable commits.

The owner asked whether so many branches was good practice. Shown the options, he chose (2026-11-29, in a form) "One archive branch as you proposed, and note we do not do weekly cleaning anymore". On the schedule, he chose "Archive, then prune at once (Recommended)". He preferred it to closing a pull request for each finished branch (no change to ADR 0021, but about 50 pull requests) and to leaving the branches.

## Decision

1. **Finished `claude/` branches are kept reachable from one branch, `claude/archive`, and then deleted.** Each is merged into `claude/archive` by a merge that keeps the archive's files and takes none of the branch's (`git merge -s ours`), so the archive's tree stays empty and every commit of the branch stays reachable by its SHA. The archive is only ever pushed forward, never rewritten.
2. **Archiving and deleting happen in the same run of the Prune branches workflow, started by hand; it has no schedule.** A run lists only, unless asked to act. It archives the branches it is given by name, or every `claude/` branch idle for a given number of days. It then pushes the archive and deletes each archived branch once the push holds its head.
3. **Some branches are never archived or deleted:** `main`, branches outside `claude/`, the standing `claude/handoff`, `claude/codingame-games` and `claude/archive`, and any branch with an open pull request. A branch whose pull requests are all closed and that still points at the last one's head is deleted without archiving, as before, since its pull request keeps its commits. `claude/train/<run>` keeps ADR 0021's rule: deleted once its report is on `main`, without archiving, so that the weights a run left on it are not kept.
4. **A session asks for the run once an experiment's last record lands.** When the pull request that merges an experiment's journal entry is merged (a release, a dropped entry or a combined release), the session dispatches the workflow with that experiment's branches. It reports the run to the owner.

## Consequences

- Every SHA a journal entry cites stays reachable, and the branch list keeps only standing branches and work in progress.
- `claude/archive` grows by one merge commit for each archived branch. It holds no files of its own, and its history is the list of finished branches.
- Nothing is deleted on a schedule: a finished branch stays until a run archives it.
- `scripts/prune-branches.sh` and `.github/workflows/prune-branches.yml` gain the archive step and lose the schedule, with a script test. `docs/WORKFLOW.md`, `docs/ARCHITECTURE.md` and the skill `github-api` say so, and the skill `run-experiment` asks for the run.
- A session cannot delete branches itself; the workflow does.

# 0071. One conversation per topic, and a one-page handoff

- Status: accepted (owner, 2026-12-23)
- Date: 2026-12-23
- Supersedes: [0024](0024-handoff-branch.md) decision 2 (when the file is updated)
- Completes: [0024](0024-handoff-branch.md) decision 3 (its size), [0034](0034-no-usage-monitoring.md) decision 2 (a fresh conversation instead of a fresh session)
- Scope: framework

## Context

On 2026-12-23 the owner asked how to use Claude better, and said that they hardly use the handoff and work in one session. That session had run since 2026-11-27. It had summarized itself 68 times, each time at about 367,000 tokens, and rereading and storing the conversation made most of its estimated usage. Rules the owner had given in the conversation lived on only in those summaries.

`HANDOFF.md` had grown to 71 KB: it had become a log of every step, with results that belong in the journal, and reading it cost every session about 18,000 tokens.

Claude Code reads the root `CLAUDE.md` again after each summary, and `/clear` starts an empty conversation in the same cloud session, which keeps its machine, its files and its CodinGame token.

## Decision

1. **One conversation per topic.** When the topic changes, the owner types `/clear` in the same session. Claude suggests it once the handoff is up to date, and does not start the next topic in the old conversation unless the owner says to. A new session is for work that runs beside the first.
2. **Rules that hold beyond one piece of work go into `CLAUDE.md` or a skill, by pull request.** A rule given only in the conversation is lost with it.
3. **`CLAUDE.md` says what a summary must keep,** in its section "Compact instructions".
4. **`HANDOFF.md` fits on one page: at most 10 KB.** It holds what waits for the owner, the work in progress, open questions, follow-ups and notes. Results go to the journal or a research note, and the file links them.
5. **It is updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait,** not at every step. It is read at the start of every conversation, after a `/clear` too.

## Consequences

- A conversation starts with less to read, and each of its steps costs less.
- The state of a piece of work is lost if its session ends abruptly between two updates. Commits, pull requests and the journal hold the rest.
- An approval counts only in the conversation where it was given ([0023](0023-chat-approved-merges.md)), so a `/clear` ends those not yet carried out: Claude merges what is approved first, or asks again after it.
- Nothing checks the file's size: the skill `handoff` says how to keep it.

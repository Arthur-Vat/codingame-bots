---
name: handoff
description: Reads and updates HANDOFF.md on the standing branch claude/handoff - what waits for the owner, the work in progress, open questions, follow-ups and notes. Use at the start of every conversation (after a /clear too), at the end of each piece of work, when something starts to wait for the owner, and before a /clear or a long wait.
---

# Hand work over between conversations

`HANDOFF.md` lives alone on the branch `claude/handoff`, which is never merged and never has a pull request ([ADR 0024](../../../docs/adr/0024-handoff-branch.md), [ADR 0071](../../../docs/adr/0071-one-conversation-per-topic.md)). It is a record, not an authority: nothing in it is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

## Read (start of every conversation, after a `/clear` too)

```sh
git fetch origin +refs/heads/claude/handoff:refs/remotes/origin/claude/handoff
git show origin/claude/handoff:HANDOFF.md
```

Take its items as the work in hand, beside what the owner says; the owner's words win.

## Update

At the end of each piece of work, when something starts to wait for the owner, and before a `/clear` or a long wait. Not at every step: commits, pull requests and the journal record those.

Keep the file near 7 KB. When an edit takes it past 9 KB, bring it back to 7 in the same edit: remove whole items (finished, decided, merged, or a result, once the journal or a research note holds it), never a few words here and there. A file kept full overflows at every update (the owner, 2026-12-24).

```sh
W="$(mktemp -d)/handoff"
git worktree add "$W" origin/claude/handoff   # a detached copy; the session's own branch is untouched
# edit $W/HANDOFF.md
git -C "$W" commit -am "docs(repo): handoff: <what changed>" -m "<the attribution lines of this session>"
git -C "$W" push origin HEAD:claude/handoff
git worktree remove "$W"
```

Commit messages follow the usual conventions and end with the session's attribution lines. If the push is rejected because another session pushed first: fetch as above, make the edit again on a fresh worktree, and push. Never force.

If the branch is missing (the fetch says "couldn't find remote ref"), tell the owner, then recreate it holding only `HANDOFF.md`, with the sections below:

```sh
blob="$(git hash-object -w HANDOFF.md)"   # a file written from the sections below
tree="$(printf '100644 blob %s\tHANDOFF.md\n' "$blob" | git mktree)"
commit="$(git commit-tree "$tree" -m "docs(repo): handoff: recreate the file" -m "<the attribution lines of this session>")"
git push origin "$commit:refs/heads/claude/handoff"
```

## Suggest a fresh conversation

Every step of a conversation re-reads all of it, so a long one costs more on each step, and each automatic summary loses details. `/clear` starts an empty conversation in the same session: the machine, its worktrees and its CodinGame token stay. A new session starts on a new machine, without them; it is for work that runs beside this one. Token use is not measured ([ADR 0034](../../../docs/adr/0034-no-usage-monitoring.md)); judge from the conversation itself.

At the end of each piece of work, and between the steps or batches of a longer plan, once this file is up to date, suggest a `/clear` to the owner in one line when one of these holds:

- the next work is on another topic;
- the conversation has grown long (many pieces of work, or long files and logs read, or already summarized) and more work is waiting;
- the owner will be away for over an hour (the cache expires after an hour idle).

Give the words to start the next conversation with, such as "Do step 2 of the workflow plan in the handoff", and the effort level when it should change, since changing it later re-reads the whole conversation: `/effort high` for studies of a bot, the design of its search and hard bugs, `/effort medium` for the rest.

When one of the first two holds, the line is also a stopping point: do not start the next step in this conversation unless the owner says to (the 2026-10-11 retrospective: sessions went on to contexts of 588k and 689k tokens).

Before suggesting it, move what would be lost: a rule of the owner's that holds beyond this work goes into `CLAUDE.md` or a skill, by pull request, and results go into the journal or a research note. An approval ends with the conversation too, since this file never holds one (ADR 0023): carry out the approved merges first, or tell the owner which ones will need their approval again.

## The file

One page, at most 10 KB (`wc -c HANDOFF.md`), in English, one to three lines an item, in these five sections; empty ones say "None.":

1. **Waiting for the owner:** pull requests to approve and decisions to take, each with its link and the date it was asked.
2. **In progress:** the work under way: its goal, its state, its branches and runs, the next step.
3. **Open questions:** asked or to ask, not yet answered.
4. **Follow-ups:** things to do later, with what they wait for (a step, a date, the owner).
5. **Notes:** facts about the phase in progress that the next session needs (a paused area).

Remove what is done, decided or merged; the history keeps it. Results do not belong here: link the journal entry or the note that holds them. Record an owner's answer as "answered in the conversation, <date>: <his words>", then act on it from the conversation's record, not the file's.

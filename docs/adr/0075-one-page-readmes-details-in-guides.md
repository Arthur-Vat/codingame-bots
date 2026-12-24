# 0075. A README is one page for people, and the details are in guides

- Status: accepted (owner, 2026-12-24)
- Date: 2026-12-24
- Supersedes: [0072](0072-results-once-tables-generated.md) decision 2, for the page that holds a game's table of releases
- Scope: framework

## Context

On 2026-12-24 the owner found the READMEs hard to read for a person, perhaps because they were written for Claude. He asked for a better balance: shorter and more relevant for people, still efficient for Claude, easy to maintain, and enforced, perhaps with hooks.

That day the README of A Code of Ice and Fire had about 6,700 words, the studio's 6,200, Ultimate Tic-Tac-Toe's 5,000 and the root one 1,000. Each mixed three readers' needs: what the project is, how to do each task, and lists of facts. Claude pays for the length too, since it loads a whole page to find one fact.

Two versions, one for people and one for Claude, would drift apart, as copied results did before [0072](0072-results-once-tables-generated.md). The owner chose instead one text per topic, after reading a trial page for A Code of Ice and Fire.

## Decision

1. **A README is one page written for a person who knows nothing of the project:** what it is, where it stands, how it works in a few steps, how to try it, and where to read more. This binds the root README, each game's and the studio's. It has at most 600 words, as `wc -w` counts them in the file, and ends its text with a section "Read more". It has a section "Try it" as soon as there is something to try: always for the root README and the studio's, from its first release for a game.
2. **Details go in guides, one topic a page:** `guides/<topic>.md` beside the README, or `docs/` for the framework. The README links every guide beside it, so nothing is out of reach.
3. **No text is written twice for two readers.** `CLAUDE.md` is a map: it names the page for each topic, and the traps, and repeats neither.
4. **A game's table of releases has its own page,** `games/<game>/RELEASES.md`. The game's README keeps one line, with the current release and its CodinGame rank. Both are generated from the journal, as 0072 says.
5. **The lists of workflows and scripts are in `docs/ARCHITECTURE.md` alone.** The docs check goes on requiring each of them there, and no longer in the root README.
6. **The docs check enforces what a program can judge:** a README's length, its two sections, and its links to every guide.
7. **Hooks remind and never refuse:** one gives the docs check's findings on a document just after it is edited, the other names the documents that mention the files a session changed. The check on GitHub decides.

## Consequences

- A person reads one page, and Claude loads the page of the topic at hand.
- Every topic has one place, so a change is written once.
- Splitting moves the text as it is. The guides are no easier to read than the pages they come from, and are improved when their subject changes.
- Links from outside the repository to a section of an old README land on the page, not on the section.
- A new game starts with this layout: the intake writes its facts in `guides/facts.md`.
- To do, in this order: A Code of Ice and Fire with this record; the root README, Ultimate Tic-Tac-Toe and the studio; the rules in the docs check, and the two hooks.

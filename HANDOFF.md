# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Cut to one page on 2026-12-23. The long version, with every step since November: `git show ecde27b32:HANDOFF.md` (after fetching `claude/handoff`).

## Waiting for the owner

- **2026-12-23, two decisions of the workflow plan:** (a) judge a campaign on one fixed-size run on new maps, plus a fixed number of games against zasmu per release, the SPRT staying the gate for a merge (recommended; v046 took four SPRTs, +25.0, +15.0, +33.4 and +52.5, while fixed-size games said about +38); (b) records-only pull requests: carried by the next experiment's (recommended), or a standing approval once checks are green (changes ADR 0023).
- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding still holds: the SPRTs' gains do not show in the gap to zasmu on CodinGame.

## In progress

**Workflow and documentation plan (owner, 2026-12-23).** One pull request per step, each on the owner's go-ahead:

1. Rules and agents, and this file cut to one page: done, merged as #501 (bd37c1e21).
2. Hooks: refuse a push to a pull request's branch while its SPRT runs; refuse edits to released files once merged.
3. Finding things: a root `.ignore` for the frozen copies, research CSVs and review data; a short `CLAUDE.md` in each game folder and in `studio/`; a code map of the plan bot.
4. Smaller documents: a shorter Ice and Fire README (103 KB) and journal index; past experiments by theme, with the findings below that are not in the journal; long one-line paragraphs split, and a maximum line length in `scripts/check-docs.sh`.
5. Release records: each release's results written once in its journal entry, the tables generated from it (needs a decision record); one script to submit, poll, read the rank and record it.
6. Instruction audit: `/doctor prompt-audit` over `CLAUDE.md`, the skills and the agents, once the rest is in.

Proposed order, in three waves (2026-12-23), each on the owner's go-ahead; within a wave, one implementer per pull request, in parallel, each in its own worktree:

- **Wave 1 (next):** step 2; step 3; step 5's script (submit, poll, rank, record). Steps 2 and 5 each add a script to the list in `docs/ARCHITECTURE.md`: a small conflict, settled at the merge. Meanwhile, prepare step 5's decision (results written once, tables generated) for the owner.
- **Wave 2:** step 4, split by file: Ice and Fire's README; the journal by theme; the long lines of the other documents (most in `studio/README.md`, `docs/GAME_ANALYSIS.md`, `docs/ARCHITECTURE.md`, `docs/WORKFLOW.md`), then the check on line length, last. After wave 1, since step 3's files point into these documents.
- **Wave 3:** step 5's generated tables, once decided (they rewrite the README and the journal index that wave 2 shortens), then step 6.

**No bot experiment is running.** `ice-and-fire-v046` is current on `main` and on CodinGame: 2nd of 104 in Legend twice (33.55, then 34.32; v045 34.02; zasmu 37.70 to 38.14). Details: E199 and the entries it lists.

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **How pull requests are merged:** ADR 0023 (decision 4) and the skill `github-api` say a merge commit; most merges since 2026-12-17, #501 included, were squashed. The owner chooses: back to merge commits, or a new record for squashing.
- About 150 worktrees of finished branches are left on the machine of the long session (session_014KgfM3mqiq8PPjH6iFaj1D), and one stash: to clean there, after checking that each branch is merged or archived.
- **v046's surprise check** (skill `deliver-release`). Its first 160 games were stored before its submission lines reached `main`: they may need `scripts/codingame.sh fetch --backfill-releases`. The table stops at v039: v040 to v045 are missing too.
- **The nightly league is off** since 2026-12-17 (`disabled_manually`). Before it is enabled again, Ice and Fire's file on `league-results` must restart from `main`'s fresh replay (#494); that push needs the owner's permission.
- **The CodinGame collection often ends red** (6 of its last 8 runs on 2026-12-23) because the replays of a few zasmu games cannot be fetched (936507381 and 936507810 first, error 422). The other games are played and stored. To fix: skip a replay that keeps failing.
- **Next change to the bot's search:** two doc comments in `search.rs` (the "most damaging first" line and `KILLER_FIRST`/`rate`), left because they change the readable release.
- **Next change to the evaluation or the search, older nits:** no test that `explain`'s terms add up to `eval` (#384); E070's step and guard (no `allows_towers()` check, the enemy's reach computed twice, its test not checking the guarded cell); `think`'s doc (#344); E060's `IDLE_CAP` doc; E058's comments on `mines`.
- E032, when the owner says go: a 56 ms hard limit by the bot's clock, every phase bounded.
- Ultimate Tic-Tac-Toe, with the next trainer pull request: self-play's progress lines, the width plan (rANS, 5- or 6-bit weights). Its experiments proposed on 2026-10-16 wait for the owner (this branch's history of that date).
- Studio: records re-serialised on export and import, 64-bit seeds rounded on the review page, WebAssembly built twice in CI, `deploy-pages@v4` on Node 20, e2e port 4173 hard-coded. A new release updates the e2e test that names the two newest ones.
- The collection's token (secret `CODINGAME_TOKEN`, environment `codingame`) expires 2027-11-07: remind the owner from 2027-10-07.

## Notes

- **Paused by the owner, not to resume without them:** the position bank and its labelling page (2026-12-13, #475 to #480 closed); cell values (2026-11-27, E090 to E094 lost); E077, parked (#383).
- **Asked and never answered:** E080's turn-1 front goals (its entry is only on its archived branch, `claude/ice-and-fire-e080-opening-roles`); a term for mine spots (2026-11-26).
- **Findings not in the journal,** measured in December on v042; numbers and conditions in the long version:
  - Looking 2 to 3 turns ahead with whole searches at game turns 7 to 10 gains a lot when its time is not bounded (+92 and +162 over 200 pairs against itself; less against other releases). Cheap rollouts lose or stay within noise.
  - Playing distant units apart, and climbs without the confirming pass, did not pay. (What a faster core is worth, and the exact speed-ups: E156, E157.)
  - Constants tuned around v045 look spent (E190, E192, E193, E195).
- **zasmu:** 86 of 300 collection games won on 2026-12-23. Observed tower data is biased (the owner): no causal conclusion from it.
- **Branches:** finished ones are in `claude/archive` (ADR 0065); `git log --grep='archive <branch>' origin/claude/archive` finds one.
- **Weekly league pull request:** scheduled task trig_01RsVuLPUe8dmAx2kpEFVA3x, Thursdays 06:00 UTC, wakes session_014KgfM5m6dDdZ6PAX8ZHZW1: do not archive that session.
- **CodinGame token:** only in the machine of the session that asked for it; a new session needs the device flow again. Account Tarleya. Never ask the owner for ranks.
- **Every GitHub screening or run is approved by the owner,** one by one or for a stated campaign; training runs too. SSE2 only, no change to the time budget.
- **GitHub:** the ruleset requires `CI passed`, `SPRT passed` and `Pull request title and labels`; an old cancelled hygiene run can block a merge (HTTP 405): run it again. `sudo dockerd` starts Docker (actionlint). Agents sharing `target/` can leave test binaries with a dead path: `touch crates/cg-arena/src/lib.rs`.
- The exact network entry the owner allowed stays out of the repository and of this file.

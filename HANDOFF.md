# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Cut to one page on 2026-12-23. The long version, with every step since November: `git show ecde27b32:HANDOFF.md` (after fetching `claude/handoff`).

## Waiting for the owner

- **2026-12-23, the go-ahead for wave 2** of the workflow plan (below).
- **2026-12-23, #507 for merging: an SPRT's runners share its pairs (ADR 0074).** Reviewed, findings fixed. To choose, if the owner wants: 16 runners instead of 8 (a test of 720 pairs 2.0 to 1.4 minutes of play, more pairs played for nothing); recommended: stay on 8.
- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding still holds: the SPRTs' gains do not show in the gap to zasmu on CodinGame.

## In progress

**Workflow and documentation plan (owner, 2026-12-23).** One pull request per step, each on the owner's go-ahead:

1. Rules and agents, and this file cut to one page: done, merged as #501 (bd37c1e21).
2. Hooks (running SPRTs, released files): done, #504.
3. Finding things (`.ignore`, folder guides, plan bot map): done, #502.
4. Smaller documents: a shorter Ice and Fire README (103 KB) and journal index; past experiments by theme, with the findings below that are not in the journal; long one-line paragraphs split, and a maximum line length in `scripts/check-docs.sh`.
5. Release records: each release's results written once in its journal entry, the tables generated from it (decided, ADR 0072, #505 merged; to build); the script to submit, poll, read the rank and record it: done, #503.
6. Instruction audit: `/doctor prompt-audit` over `CLAUDE.md`, the skills and the agents, once the rest is in.

Proposed order, in three waves (2026-12-23), each on the owner's go-ahead; within a wave, one implementer per pull request, in parallel, each in its own worktree:

- **Wave 1:** done, #502 to #504 merged on 2026-12-23 (`main` at b2eaca5b0).
- **Wave 2 (next):** step 4, split by file: Ice and Fire's README; the journal by theme; the long lines of the other documents (most in `studio/README.md`, `docs/GAME_ANALYSIS.md`, `docs/ARCHITECTURE.md`, `docs/WORKFLOW.md`), then the check on line length, last. After wave 1, since step 3's files point into these documents.
- **Wave 3:** step 6. Step 5's generated tables (ADR 0072) are better done before wave 2's README and journal parts, which they replace in large part.

**Campaigns and runners.** #506 merged on 2026-12-23 (965685fc5, `main` green): a campaign is judged by one run of 8,000 pairs on GitHub, final bot against the release it started from, new maps, no games against zasmu; games against two older releases reported, not judged (ADR 0073). v046 against v045, 8,000 pairs: +39.0 [+34.4, +43.7] on ordinary machines (run 51449609147), +43.0 [+38.3, +47.6] on ARM (51447474897); its SPRT had said +52.5. Ordinary machines stay the default.

**The same sharing for the SPRT (#507, branch `claude/sprt-shared-blocks`, ADR 0074).** The owner on 2026-12-23: "Merge 506 and start the SPRT pull request"; not yet an approval to merge it. A test that counts 720 pairs: 3 min 29 to its verdict instead of 8 min 37. A trial to the cap (51460513574) ended green without a verdict, since GitHub's client lists 1,000 artifacts at most and hangs without an error on a dropped connection; fixed, and shown on 51463334196. `main`'s fixed-size runs have the second fault until this merges, but their summary refuses missing pairs. The trials' settings are on `claude/scratch-runner-speed`, never to merge; the owner can delete that branch (a session gets 403).

**Records-only pull requests (owner, 2026-12-23, "Agreed"):** carried by the next experiment's pull request. `docs/WORKFLOW.md` and the skill `deliver-release` must say so.

**No bot experiment is running.** `ice-and-fire-v046` is current on `main` and on CodinGame: 2nd of 104 in Legend twice (33.55, then 34.32; v045 34.02; zasmu 37.70 to 38.14). Two submissions of 2026-12-20 after those were recorded with #503: v030 (42053513), then v046 pasted (42053577), the live one: 2nd of 105, 35.30 on 2026-12-23. Details: E199 and the entries it lists.

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **A flaky test on `main`** (2026-12-23, run 51443342885, green when run again): `scripts/tests/codingame-test.sh`, "index line of 9001", wants two times taken one after the other to fall in the same second.
- **Pull requests are merged with a merge commit, never squashed** (owner, 2026-12-23), as ADR 0023 says. GitHub still offers squashing: the owner can turn it off in the repository's settings.
- The first real submission with `scripts/submit-release.sh` is untried: only its dry run and read-only commands met the real API.
- About 150 worktrees of finished branches are left on the machine of the long session (session_014KgfM3mqiq8PPjH6iFaj1D), and one stash: to clean there, after checking that each branch is merged or archived.
- **v046's surprise check** (skill `deliver-release`). Its first 160 games were stored before its submission lines reached `main`: they may need `scripts/codingame.sh fetch --backfill-releases`. The table stops at v039: v040 to v045 are missing too.
- **The nightly league is off** since 2026-12-17 (`disabled_manually`). Before it is enabled again, Ice and Fire's file on `league-results` must restart from `main`'s fresh replay (#494); that push needs the owner's permission.
- **The CodinGame collection often ends red** (6 of its last 8 runs on 2026-12-23) because the replays of a few zasmu games cannot be fetched (936507381 and 936507810 first, error 422). The other games are played and stored. To fix: skip a replay that keeps failing.
- **Next change to the bot's search:** two doc comments in `search.rs` (the "most damaging first" line and `KILLER_FIRST`/`rate`), left because they change the readable release; also `main.rs`'s crate docs ("next 9 turns", `OPENING_TURNS` is 8) and `explain`'s terms, which lack `stuck`, `cut_threat`, `kill_threat`, `l3_front` and `flank` (so their sum is not `eval`).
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

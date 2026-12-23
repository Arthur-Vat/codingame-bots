# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Cut to one page on 2026-12-23. The long version, with every step since November: `git show ecde27b32:HANDOFF.md` (after fetching `claude/handoff`).

## Waiting for the owner

- **2026-12-23, the go-ahead for wave 2** of the workflow plan (below).
- **2026-12-23, #505, the record of step 5's decision (ADR 0072), for merging.** The owner chose in a form: "Generate index and README", "Add two fields", "Point to one entry". Reviewed, checks green at f3348af1d.
- **2026-12-23, ARM runners for Ice and Fire's evaluations** (`ubuntu-24.04-arm`), proposed after the owner asked "can't we optimize runners more before that?". Results below, under "Campaigns".
- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding still holds: the SPRTs' gains do not show in the gap to zasmu on CodinGame.

## In progress

**Workflow and documentation plan (owner, 2026-12-23).** One pull request per step, each on the owner's go-ahead:

1. Rules and agents, and this file cut to one page: done, merged as #501 (bd37c1e21).
2. Hooks (running SPRTs, released files): done, #504.
3. Finding things (`.ignore`, folder guides, plan bot map): done, #502.
4. Smaller documents: a shorter Ice and Fire README (103 KB) and journal index; past experiments by theme, with the findings below that are not in the journal; long one-line paragraphs split, and a maximum line length in `scripts/check-docs.sh`.
5. Release records: each release's results written once in its journal entry, the tables generated from it (decided, #505, then to build); the script to submit, poll, read the rank and record it: done, #503.
6. Instruction audit: `/doctor prompt-audit` over `CLAUDE.md`, the skills and the agents, once the rest is in.

Proposed order, in three waves (2026-12-23), each on the owner's go-ahead; within a wave, one implementer per pull request, in parallel, each in its own worktree:

- **Wave 1:** done, #502 to #504 merged on 2026-12-23 (`main` at b2eaca5b0).
- **Wave 2 (next):** step 4, split by file: Ice and Fire's README; the journal by theme; the long lines of the other documents (most in `studio/README.md`, `docs/GAME_ANALYSIS.md`, `docs/ARCHITECTURE.md`, `docs/WORKFLOW.md`), then the check on line length, last. After wave 1, since step 3's files point into these documents.
- **Wave 3:** step 6. Step 5's generated tables (ADR 0072) are better done before wave 2's README and journal parts, which they replace in large part.

**Campaigns, the owner's answers of 2026-12-23:** judged by one fixed-size run on GitHub, 8,000 pairs of the final bot against the release the campaign started from, on new random maps; no games against zasmu ("I want it to be fully on the CI"); games against two older releases reported, not judged. To write as a decision record, with the runners' change, on the owner's go-ahead. Runners measured that day (scratch runs 51440279507 and 51441294754, v046 against v045): four games at once keep a runner 97-99% busy, five gain nothing on ordinary ones; ordinary runners play 37, 44 and 59 pairs a minute (16 screening shards: 11 to 21 minutes for 800 pairs), ARM ones 81, 81 and 97. Same answers on the 200 positions of the speed bank; tries for each calibration unit 2.10 to 2.42 on ARM, 2.02 to 2.33 on ordinary ones. Not checked: that a whole match gives the same Elo on both, and Ultimate Tic-Tac-Toe. The comments of `screen.yml` saying 800 pairs take 1.5 hours are out of date. Waiting (the owner asked, 2026-12-23, to maximize usage): fixed shares leave runners idle 4 to 30% of a screening, and v046's second SPRT counted 1,440 of the 2,200 pairs played, since rounds wait for the slowest shard; each runner also spends about 2 minutes building the same files. Proposed: small numbered blocks taken from a common list, counted in number order, and one build for all. `claude/scratch-runner-speed` holds the scripts; a session cannot delete it (403).

**Records-only pull requests (owner, 2026-12-23, "Agreed"):** carried by the next experiment's pull request. `docs/WORKFLOW.md` and the skill `deliver-release` must say so.

**No bot experiment is running.** `ice-and-fire-v046` is current on `main` and on CodinGame: 2nd of 104 in Legend twice (33.55, then 34.32; v045 34.02; zasmu 37.70 to 38.14). Two submissions of 2026-12-20 after those were recorded with #503: v030 (42053513), then v046 pasted (42053577), the live one: 2nd of 105, 35.30 on 2026-12-23. Details: E199 and the entries it lists.

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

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

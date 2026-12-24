# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Cut to one page on 2026-12-23. The long version, with every step since November: `git show ecde27b32:HANDOFF.md` (after fetching `claude/handoff`).

## Waiting for the owner

- **2026-12-24, the merge of #510 (v047, E218: a learned evaluation)**: SPRT accepted at a8022c6, +57.0 [+32.0, +82.6] after 320 pairs; reviewed; submitted to CodinGame on the owner's advance approval of accepted releases ("When the SPRT is validated you can directly submit"), which is not one to merge.
- **2026-12-24, the merge of #508 (faster front-end checks, aaac82573) and #509 (no false red runs, 2b39a4030)**, both reviewed, CI green. "Start both pull requests and clean up the machine" (2026-12-23) is not an approval to merge.
- **The go-ahead for the rest of the workflow plan** (below), paused while the bot campaign runs.
- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding still holds: the SPRTs' gains do not show in the gap to zasmu on CodinGame.

## In progress

**Ice and Fire bot campaign (owner, 2026-12-24).** The owner's words: "iterate on the bot during the whole session. Make sure you don't ask me for any validation. Your goal is to iterate on the bot to achieve +40 elo via an judgement. When the SPRT is validated you can directly submit. [...] try various approaches in parallel. You can then stack many variants. You can also use games which were already played [...]. Go on and do not wait for any instruction from me." Then, the same day, after v047: "someone released a very strong bot: Yizhi1026. Could you analyze why games were lost and keep iterating on our bot? Try to have +40 elo again on judgment then SPRT". Read as: +40 over v047 on the judgement (ADR 0073, 8,000 pairs), then the SPRT, then the submission, with no question. Nothing was said of merges: they still wait for an approval.

- Done: **v047** (#510, entry E218), a small network scores the search's leaves, fitted on the scores of the search itself. CodinGame: 3rd of 105, 33.39 (v046 that morning 33.28), 5 of 20 against zasmu.
- Next, E219, branch `claude/ice-and-fire-e219-net-search` (stacked on #510, local until its pull request). Smaller tables for the network: +9.8 [-1.3, +20.9]. The 12 search settings screened gain nothing (runs 51501722564, 51524173492; commits on `claude/ice-and-fire-e219-variants`), nor do more positions or other forms of network; being tried: new inputs.
- Scratch, never to be merged: `claude/ice-and-fire-e218-net` holds the generator, the trainer (`games/ice-and-fire/bots/datagen/`) and the study `net` that runs both on GitHub (`study.yml`; artifacts kept 7 days). Data runs: 51477363796 (37M positions), 51490638060 (from the first network's games), 51497154235 (played and labelled by v047's network), 51509338102 (played by it, evenly drawn leaves). Cleaned, they should come to `main` in a pull request of their own.

**Workflow and documentation plan (owner, 2026-12-23).** One pull request per step, each on the owner's go-ahead. Done: #501 to #507 (rules, hooks, finding things, `scripts/submit-release.sh`, ADR 0072, campaigns judged by one fixed-size run (ADR 0073), SPRT runners sharing pairs (ADR 0074)). Left, in this order:

1. The release tables generated from the journal entries (ADR 0072, decided, to build), with the records-only rule below in the docs.
2. Wave 2, smaller documents, one implementer per file: Ice and Fire's README (103 KB, a line of 20,000 characters) and journal index; past experiments by theme, with the findings below that are not in the journal; the long lines of `studio/README.md`, `docs/GAME_ANALYSIS.md`, `docs/ARCHITECTURE.md`, `docs/WORKFLOW.md`; then a maximum line length in `scripts/check-docs.sh`.
3. Wave 3, instruction audit: `/doctor prompt-audit` over `CLAUDE.md`, the skills and the agents.
4. A speed regression check against `main` (roadmap).

**Runners.** The SPRT stays on 8 (the owner). v046 against v045, 8,000 pairs: +39.0 [+34.4, +43.7] on ordinary machines (run 51449609147), the default. Not tried: two games' SPRTs in one run, a re-run after a very long test (both may reach GitHub's 1,000 artifacts, and then end with an error that says so).

**Records-only pull requests (owner, 2026-12-23, "Agreed"):** carried by the next experiment's pull request. `docs/WORKFLOW.md` and the skill `deliver-release` must say so.

`ice-and-fire-v046` is current on `main` (v047 is live on CodinGame): 2nd of 104 in Legend twice (33.55, then 34.32; v045 34.02; zasmu 37.70 to 38.14). Two submissions of 2026-12-20 after those were recorded with #503: v030 (42053513), then v046 pasted (42053577): 2nd of 105, 35.30 on 2026-12-23, 3rd, 33.28 the day after. Details: E199 and the entries it lists.

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **Merge commits, never squashed** (owner, 2026-12-23; ADR 0023). For the owner on GitHub: turn off squash and rebase merges in the settings.
- **Machine of session_014KgfM3mqiq8PPjH6iFaj1D,** cleaned on 2026-12-23 with the owner's go-ahead: 110 finished worktrees and 32 build folders deleted. Left alone: about 60 worktrees with changes or commits only there, and one stash.
- **v046's surprise check** (skill `deliver-release`). Its first 160 games were stored before its submission lines reached `main`: they may need `scripts/codingame.sh fetch --backfill-releases`. The table stops at v039: v040 to v045 are missing too.
- **The nightly league is off** since 2026-12-17 (`disabled_manually`). Before it is enabled again, Ice and Fire's file on `league-results` must restart from `main`'s fresh replay (#494); that push needs the owner's permission.
- **The collection and the archive are often red without a cause to repair** (17 and 9 of their last 30 runs on 2026-12-23): CodinGame answers `ERROR_548`, "Game not found", for replays of games about 11 days old, and GitHub's artifact list is late. Fixed by #509 once merged, with a flaky check of `codingame-test.sh`.
- **Before the nightly league returns:** two shards of a night give their game records the same names (`record_file_name` in `crates/cg-arena/src/cli.rs`), and `league-night.yml` merges the folders, so files get mixed: the likely cause of the archive's 7 other red runs (read in the code; the files had expired).
- **CI on a pull request:** 5.9 to 6.1 minutes, 4.8 with #508 (two runs each). Next longest: "Game: bots (uttt)", about 230 s.
- **Next change to the bot's search:** two doc comments in `search.rs` (the "most damaging first" line and `KILLER_FIRST`/`rate`), left because they change the readable release; also `main.rs`'s crate docs ("next 9 turns", `OPENING_TURNS` is 8) and `explain`'s terms, which lack `stuck`, `cut_threat`, `kill_threat`, `l3_front` and `flank` (so their sum is not `eval`).
- **Next change to the evaluation or the search, older nits:** no test that `explain`'s terms add up to `eval` (#384); E070's step and guard (no `allows_towers()` check, the enemy's reach computed twice, its test not checking the guarded cell); `think`'s doc (#344); E060's `IDLE_CAP` doc; E058's comments on `mines`.
- E032, when the owner says go: a 56 ms hard limit by the bot's clock, every phase bounded.
- Ultimate Tic-Tac-Toe, with the next trainer pull request: self-play's progress lines, the width plan (rANS, 5- or 6-bit weights). Its experiments proposed on 2026-10-16 wait for the owner (this branch's history of that date).
- Studio: records re-serialised on export and import, 64-bit seeds rounded on the review page, `deploy-pages@v4` on Node 20, e2e port 4173 hard-coded.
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

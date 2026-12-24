# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Cut to one page on 2026-12-23. The long version, with every step since November: `git show ecde27b32:HANDOFF.md` (after fetching `claude/handoff`).

## Waiting for the owner

- **#520, v048 (E219):** accepted by its SPRT; its merge, and a test that no longer holds: `the_search_scores_its_own_plan_as_a_played_one` (analysis mode) expects that doing nothing never scores above a 60-try plan, which the search does not promise. Asked twice on 2026-12-24: remove that one comparison, then merge once its SPRT and checks pass again. Its conflict with `main` is resolved and v048's submission line committed at 159d7a0a7, on this session's machine only and in `claude/ice-and-fire-e220-net-opening`: a push to #520 starts its SPRT again, so one push with the test's fix.
- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding still holds: the SPRTs' gains do not show in the gap to zasmu on CodinGame.

## In progress

**Ice and Fire bot campaign (owner, 2026-12-24).** The owner's words: "iterate on the bot during the whole session. Make sure you don't ask me for any validation. Your goal is to iterate on the bot to achieve +40 elo via an judgement. When the SPRT is validated you can directly submit. [...] try various approaches in parallel. You can then stack many variants. You can also use games which were already played [...]. Go on and do not wait for any instruction from me." After v047: "someone released a very strong bot: Yizhi1026. Could you analyze why games were lost and keep iterating on our bot? Try to have +40 elo again on judgment then SPRT".

- The same day, the owner: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." And: "Keep iterating on the bot without asking me". Merges are not named: they wait for the owner.
- Done: **v047** (#510, entry E218), a small network scores the search's leaves. CodinGame: 3rd of 105, 33.39.
- **E219 = v048, #520:** weights fitted on the games' results, 23% fewer instructions. Judged at +52.9 [+47.8, +58.0] over v047 (8,000 pairs); SPRT +51.6 [+29.1, +74.6]. Submitted as 42092663: **3rd of 105, 34.98** (Yizhi1026 35.79, zasmu 37.43); 12 of 20 against Yizhi1026, 7 of 18 against zasmu. To run: the report against v046 and v045 (ADR 0073 decision 2: `g2` = 1d70bc191 and v047 = 18cacef51, 4,000 pairs each, seed 21901, from `claude/ice-and-fire-e219-variants`).
- **E220, from v048** (`claude/ice-and-fire-e220-net-opening`, entry E220, its numbers written there). Screened over v048, 1,600 pairs each: networks fitted on more games +14 to +22; with the search from turn 5, mended plans and a 25% share of the hand-made evaluation +100.0 [+88.0, +112.2]; with the second round's settings +110 to +111 (three variants). Running: the judgement of the candidate 9368aaa63 on 8,000 pairs (run 51599586224). Then v049, SPRT, submission; its pull request stacks on #520's branch if #520 is not merged.
- **E221, next:** networks fitted beside the hand-made share (`he=` in `train.py`, `batch15.txt`, run 51597297660), from turn 1 (`batch14.txt`, 51590878566), other inputs and sizes (`batch13.txt`, 51576728137: offline, all close); compare them in one run of the settings' games; then new playouts by the new bot (`study.sh`, seeds from 500).
- Looked at and left: a cheaper order of the search's tries has little to win (3.9 tries a pass of 19.5 actions, two thirds of them refuted by one leaf). 20 search settings gain nothing clear. The owner wants 4-5 tasks at once.
- Yizhi1026 (v047 won 7 of 24): level at turn 5; in v047's playouts from the real positions our chances go from 41% at turn 6 to 26% at turn 8, yet no move of either side at turns 6 to 8 is measurably better than our own choice (48 games).
- Scratch, never to be merged: `claude/ice-and-fire-e220-factors` holds the generator, the trainer and the settings' games (`games/ice-and-fire/bots/datagen/`, mode `factors`) and the study `net` that runs them on GitHub (`study.yml`; artifacts kept 7 days). To clean and bring to `main` in their own pull request.

**Studio's front end (owner, 2026-12-24: "improve the front end in parallel"):** #525, a modern look that fits phones (upright, sideways), tablets and computers, with a gallery of themes. Reviewed and approved; #526 fixes a race in the test of the SPRT over runners that turned its CI red (reviewed too). Both merges wait for the owner (asked on 2026-12-24).

**Runners.** The SPRT stays on 8 (the owner). v046 against v045, 8,000 pairs: +39.0 [+34.4, +43.7] on ordinary machines (run 51449609147), the default. Not tried: two games' SPRTs in one run, a re-run after a very long test (both may reach GitHub's 1,000 artifacts, and then end with an error that says so).

**Records-only pull requests (owner, 2026-12-23, "Agreed"):** carried by the next experiment's pull request.

`ice-and-fire-v047` is current on `main`. v046: 2nd of 104 in Legend twice (33.55, 34.32; zasmu 37.70 to 38.14); v047: 33.39, 3rd. v046 was submitted again on 2026-12-24 (42090977, not by a session), then replaced by v048.

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **Merge commits, never squashed** (owner, 2026-12-23; ADR 0023). For the owner on GitHub: turn off squash and rebase merges in the settings.
- **Machine of session_014KgfM3mqiq8PPjH6iFaj1D,** cleaned on 2026-12-23: about 60 worktrees with changes or commits only there, and one stash left.
- **v046's surprise check** (skill `deliver-release`). Its first 160 games were stored before its submission lines reached `main`: they may need `scripts/codingame.sh fetch --backfill-releases`. The table stops at v039.
- **The nightly league is off** since 2026-12-17 (`disabled_manually`). Before it is enabled again, Ice and Fire's file on `league-results` must restart from `main`'s fresh replay (#494); that push needs the owner's permission.
- **The collection and the archive are often red without a cause to repair** (17 and 9 of their last 30 runs on 2026-12-23): CodinGame answers `ERROR_548`, "Game not found", for replays of games about 11 days old, and GitHub's artifact list is late. Fixed by #509 (merged 2026-12-24).
- **Before the nightly league returns:** two shards of a night give their game records the same names (`record_file_name` in `crates/cg-arena/src/cli.rs`), and `league-night.yml` merges the folders, so files get mixed: the likely cause of the archive's 7 other red runs (read in the code; the files had expired).
- **CI on a pull request:** about 4.8 minutes; next longest: "Game: bots (uttt)", 230 s.
- **Next change to the evaluation or the search, older nits:** (the stale comments and `explain`'s terms are fixed in E219) E070's step and guard (no `allows_towers()` check, the enemy's reach computed twice, its test not checking the guarded cell); `think`'s doc (#344); E060's `IDLE_CAP` doc; E058's comments on `mines`.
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

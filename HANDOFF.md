# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding: the SPRTs' gains do not show in the gap to zasmu on CodinGame.

## In progress

**Merges approved in the conversation on 2026-12-24,** each a merge commit once green, then the approval as a comment and a look at `main`'s CI:

- **#520, v048 (E219),** head 6b0802f09, "Merge 520 once it checks green": its SPRT is run 51609184678.
- **#528, the replay by action,** head 960ab4b36, "Merge 528 once it checks green"; then check the published page.
- **The audit fixes' pull request,** "Merge the audit fixes pull request once it checks green": from `claude/studio-audit-fixes`, after #528, once reviewed. Three parts by implementers and the long games' stutter, still only on the session's machine.

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Merges are not covered. 4 to 5 tasks at once.

- **E219, v048 (#520):** still to run, its report against v046 and v045 (ADR 0073 decision 2): `g2` = 1d70bc191 and v047 = 18cacef51, 4,000 pairs each, seed 21901, from `claude/ice-and-fire-e219-variants`.
- **E220, v049 (#527, stacked on #520):** SPRT accepted, submitted, 2nd of 105. After #520 is merged: push its records (in `claude/ice-and-fire-e221-fresh-playouts` up to 1d5859037) with `main` merged, once, since a push restarts its SPRT; retarget to `main`; ask the owner to merge it.
- **E221, next** (`claude/ice-and-fire-e221-fresh-playouts`, entry E221): uses of the time left over and new networks. Runs: 51608524136 and 51619396748 (settings played at random), 51590878566 and 51597297660 (networks), 51606075449 (playouts by v049 to fit on).
- **Scratch, never to be merged:** `claude/ice-and-fire-e220-factors`, the generator, the trainer and the settings' games (`games/ice-and-fire/bots/datagen/`), run by the study `net` (`study.yml`; artifacts kept 7 days). To clean and bring to `main` in their own pull request.

**Rules the owner set:** the SPRT stays on 8 runners; records-only changes travel with the next experiment's pull request (2026-12-23).

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **For the owner on GitHub:** turn off squash and rebase merges in the settings (merge commits only, 2026-12-23).
- **Not reviewed yet:** Dependabot's #523 and #524, both green.
- **Surprise checks of v046 to v049** (skill `deliver-release`); the table stops at v039. v046's games may need `scripts/codingame.sh fetch --backfill-releases`.
- **Only on the machine of session_014KgfM3mqiq8PPjH6iFaj1D:** about 60 worktrees with changes or commits, and one stash (2026-12-23).
- **The nightly league is off** since 2026-12-17 (`disabled_manually`). Before it returns: Ice and Fire's file on `league-results` must restart from `main`'s fresh replay (#494; that push needs the owner's permission), and two shards of a night must stop giving their records the same names (`record_file_name` in `crates/cg-arena/src/cli.rs`; `league-night.yml` merges the folders).
- **Next change to the evaluation or the search, older nits:** E070's step and guard (no `allows_towers()` check, the enemy's reach computed twice, its test not checking the guarded cell); `think`'s doc (#344); E060's `IDLE_CAP` doc; E058's comments on `mines`.
- E032, when the owner says go: a 56 ms hard limit by the bot's clock, every phase bounded.
- Ultimate Tic-Tac-Toe, with the next trainer pull request: self-play's progress lines, the width plan (rANS, 5- or 6-bit weights). Its experiments proposed on 2026-10-16 wait for the owner (this branch's history of that date).
- The collection's token (secret `CODINGAME_TOKEN`, environment `codingame`) expires 2027-11-07: remind the owner from 2027-10-07.

## Notes

- **Paused by the owner, not to resume without them:** the position bank and its labelling page (2026-12-13, #475 to #480 closed); cell values (2026-11-27, E090 to E094 lost); E077, parked (#383).
- **Asked and never answered:** E080's turn-1 front goals (its entry is only on its archived branch, `claude/ice-and-fire-e080-opening-roles`); a term for mine spots (2026-11-26).
- **Tried without gain, not in the journal** (December, on v042; numbers in the longest version): playing distant units apart, climbs without the confirming pass. Constants tuned around v045 look spent (E190, E192, E193, E195).
- **zasmu:** observed tower data is biased (the owner): no causal conclusion from it.
- **Branches:** finished ones are in `claude/archive` (ADR 0065); `git log --grep='archive <branch>' origin/claude/archive` finds one.
- **Weekly league pull request:** scheduled task trig_01RsVuLPUe8dmAx2kpEFVA3x, Thursdays 06:00 UTC, wakes session_014KgfM5m6dDdZ6PAX8ZHZW1: do not archive that session.
- **CodinGame token:** only in the machine of the session that asked for it (session_014KgfM3mqiq8PPjH6iFaj1D); a new session needs the device flow again. Account Tarleya. Never ask the owner for ranks.
- **Every GitHub screening or run is approved by the owner,** one by one or for a stated campaign; training runs too. SSE2 only, no change to the time budget.
- **GitHub:** the ruleset requires `CI passed`, `SPRT passed` and `Pull request title and labels`; an old cancelled hygiene run can block a merge (HTTP 405): run it again. `sudo dockerd` starts Docker (actionlint). Agents sharing `target/` can leave test binaries with a dead path: `touch crates/cg-arena/src/lib.rs`.
- The exact network entry the owner allowed stays out of the repository and of this file.

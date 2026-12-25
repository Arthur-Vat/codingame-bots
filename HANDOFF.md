# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- **2026-12-09, the [project audit](https://claude.ai/artifact/XAkxQePrNWDfHG2sXJ9GbK)'s section "Decisions for the owner":** the goal measure, the target and the cap on tweaks were never decided; its main finding: the SPRTs' gains do not show in the gap to zasmu on CodinGame.
- **Merge of [#534](https://github.com/Arthur-Vat/codingame-bots/pull/534)** (studio test on any map; reviewed, green) **and [#535](https://github.com/Arthur-Vat/codingame-bots/pull/535)** (CodinGame games collected by hand, in review).

## In progress

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Then: "Keep going autonomously and now the goal is +80 elo !" (over v049, at the judgement). Merges are not covered. 4 to 5 tasks at once; at most 14 machines, in parts of about 20 minutes (ADR 0076).

- **E219, v048:** still to run, its report against v046 and v045 (ADR 0073 decision 2): `g2` = 1d70bc191 and v047 = 18cacef51, 4,000 pairs each, seed 21901, from `claude/ice-and-fire-e219-variants`.
- **E221, v050** (#532, merged): 2nd of 106 on CodinGame, score 36.72 (recorded in E222's branch). Its ADR 0073 report against v048 and v047 is still to run.
- **E222, next** (`claude/ice-and-fire-e222-own-games`; its entry holds rounds 6 to 8): over v050, two networks averaged, four turns played out in the first two turns, nine terms less: +50.4 [+40.0, +60.9] (variant `t2`, `ab9471b07`, kept by `claude/ice-and-fire-e222-variants`); a wide network with a normal one, +58.7 [+48.2, +69.4] (`w128p`, `4ae186254`); with a third (`m3`, `a0362208a`), run 51722270902. To reach +80: six trainings on `claude/ice-and-fire-e222-width` (51701898019, `batch19.txt`, by 04:30 UTC on 2026-12-25: wide, with dropout as the owner asked, taught by the mean of two), and `t2`'s own playouts (51714087674, `claude/ice-and-fire-e222-playouts`, by 04:35), to train the next eight on (`batch20.txt`, `claude/ice-and-fire-e222-train`). Then screening, the judgement, the SPRT.
- **The owner's condition, 2026-12-25** ("I'd try the last two next if relying more on the search's score helps") is answered: it does not (-6.0 ± 5.5). Fewer but stronger games, and labels averaged over several games, are left aside.
- **Scratch, never to be merged:** `claude/ice-and-fire-e220-factors`, the generator, the trainer and the settings' games (`games/ice-and-fire/bots/datagen/`), run by the study `net` (`study.yml`; artifacts kept 7 days). To clean and bring to `main` in their own pull request.

**Rules the owner set:** the SPRT stays on 8 runners; records-only changes travel with the next experiment's pull request (2026-12-23).

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **The collection is stopped** (the owner, 2026-12-25: "Stop daily collection"): the workflow is `disabled_manually`. Once #535 is merged, enable it (`gh api -X PUT .../actions/workflows/codingame-collect.yml/enable`; it then runs by hand only). Merge #535 before the next release: until then the Release workflow's last job would fail.
- **For the owner on GitHub:** turn off squash and rebase merges in the settings (merge commits only, 2026-12-23).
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
- **CodinGame's top, 2026-12-25:** the owner notes that we are now better than zasmu and that someone new released a very strong bot: `testing_llm`, 37.46 against our 36.72; v050 won 12 of 22 against it. Not a copy of v046 to v050 by its moves (E222's entry).
- **zasmu:** observed tower data is biased (the owner): no causal conclusion from it.
- **Branches:** finished ones are in `claude/archive` (ADR 0065); `git log --grep='archive <branch>' origin/claude/archive` finds one.
- **Weekly league pull request:** scheduled task trig_01RsVuLPUe8dmAx2kpEFVA3x, Thursdays 06:00 UTC, wakes session_014KgfM5m6dDdZ6PAX8ZHZW1: do not archive that session.
- **CodinGame token:** only in the machine of the session that asked for it (session_014KgfM3mqiq8PPjH6iFaj1D); a new session needs the device flow again. Account Tarleya. Never ask the owner for ranks.
- **Every GitHub screening or run is approved by the owner,** one by one or for a stated campaign; training runs too. SSE2 only, no change to the time budget.
- **GitHub:** the ruleset requires `CI passed`, `SPRT passed` and `Pull request title and labels`; an old cancelled hygiene run can block a merge (HTTP 405): run it again. `sudo dockerd` starts Docker (actionlint). Agents sharing `target/` can leave test binaries with a dead path: `touch crates/cg-arena/src/lib.rs`.
- The exact network entry the owner allowed stays out of the repository and of this file.

# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- Studio, asked twice, no clear answer: (1) drag new units, towers and mines from a tray; (2) while a unit is dragged, fade the enemy units its move would cut off and show the next income; (3) pick matching pieces and board in one press; (4) a key that shows the cells the enemy can take.
- Studio, not to build for now (the owner, 2026-12-26): the installed app opening offline.
- Proposed, no answer yet: `scripts/ci-scopes.sh` treats `codingame-submissions.txt` as docs.
- Dropped or settled, not to be raised again: the project audit's open decisions, the merge settings on GitHub (2026-12-25).

## In progress

**Studio:** #550 (the second audit's fixes) and #551 (no analysis board, record 0082) merged 2026-12-27. Their branches wait for the next prune.

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Then: "Keep going autonomously and now the goal is +80 elo !" (over the current release, at the judgement). Merges are not covered. 4 to 5 tasks at once; at most 14 machines, in parts of about 20 minutes (ADR 0076).

- **ADR 0073 reports owed:** in E223's entry: v047 and v048 against v045; v050 and v051 against v049 (+76.4, +156.2). Left: v050 and v051 against v048, v049 and v050 against v047. Then archive `claude/ice-and-fire-e219-variants`.
- **E225, v054** (#548, merged 2026-12-26): SPRT +82.6 [+52.7, +113.8] over v053, **1st of 108 in Legend, score 40.82** (submission 42119650, 29 lost of 160). Its scratch branches are archived (run 52025269107), its ranking games collected (run 52025215105). Its report over v051 is in E226's entry; the release's check goes there too.
- **E226, v055** (#552, merged 2026-12-27 at 99f182c, on "Once submitted you can do the SPRT and merge"): +77.0 [+69.4, +84.6] over v054 in 4,000 pairs; SPRT +54.7 [+29.9, +80.1] after 320 pairs. Submission 42128525: **1st of 111 in Legend**, score 41.11 as its ranking ended and 40.93 minutes later, 139 of 171 games won. The released file was made again after the submission (an overflow in debug builds) and plays the same: its SHA-256 differs, so `submit-release.sh` refuses to record or follow this submission from `main` (it works from commit b9463ab). Its rank and the release's check are on `claude/ice-and-fire-e227`, to travel with its pull request. **Left:** the branches `claude/ice-and-fire-e226*` archived once nothing needs them.
- **E227, v056** (#553, merged 2026-12-31 at 1cf25f6d): judged at +87.9 [+82.6, +93.2] over v055; submission 42164473, **1st of 114 in Legend**, score 42.64, 133 of 160 won, 4 lost on time. The release's check is on E228's branch. **Left:** the scratch branches archived (`claude/ice-and-fire-e227-*`, `e226*`).
- **No submission before the owner has discussed it,** 2027-01-01: "Keep iterating the whole night, and we will discuss tomorrow morning about submitting". It replaces the earlier go-aheads to submit.
- **E228** (branch `claude/ice-and-fire-e228`, 67834891d; bot: dba8c360). **The goal in force,** the owner, 2026-12-31: "The goal is still +80 elo from now on" (over v056, at the judgement). **The find:** a threat on our HQ took 500,000 points off a score since v001; without it **+73.2 [+66.3, +80.2]** (run 53026891475). Also in: a turn of 56 ms, then 50 and 46 after freezes, and the networks' positions read in place. Planning a turn by the position gives nothing clear (study 4475): told to the owner. Study 4476 (112,162 games): no setting moves but the formula's pressure term, half of it **+6.9 ± 3.5**. A tiny estimator in place of the formula: no better, dropped (the owner's question, answered). Study 4477 (69,657 games): the same, only half the pressure after turn 8 gains (+7.7 ± 4.5). Second round of networks (run 53039600895, threatened positions learnt too). In games: the new networks +78 ± 5 over v056 (two runs of 4,000 pairs), their retrained corrections no better. Study 4478 on them: half the pressure no longer gains, the opponent's time at 135% does (+3.6 ± 2.9): in (branch `-nets`, 1f89af4f). **Running:** a third round, its games (run 53062664103, seed 236, branch `-play`) then six trainings (`batches/e228-third.txt`, branch `-train`, mean of lines 0 to 3 large, 4 and 5 small). **Next:** pack (0.001:96, 0.0015:56:no-cuts), screen over v056 beside 1f89af4f, then the one 8,000-pair judgement, the release, SPRT. The trainer's changes (`-train`) travel with the release.
- **The new speed test:** merged (#556, 2026-12-31, `main` green after it), record 0083: `CG_SPEED` 23.2, from 20 games of one afternoon, worth measuring again on another day. E228's results before 21:00 UTC that day are at the old scale. **Left:** archive `claude/ice-and-fire-speed-source` and `-speed-test`.
  - The older games expire from 2027-01-01 12:27 UTC; no training on them gained, so let them go.
  - A bot packed with too few of the second layer's pairs (`KEPT`) plays, but badly: only the test `the_weights_are_read_to_the_last_byte` tells.
- **Use of GitHub's 20 machines** (the owner, 2026-12-25, after hearing of GitHub's terms): no cap, "reduce only if it is ineficcient", "make sure that everything is oriented towards iterating fast on the release". So: run all day what serves the next release, stop what no longer does. While machines train, look for gains apart from the network. `claude/background-studies` (games that fill idle machines) stays set aside.
- **Judgements that grow with the free machines:** merged (#540, ADR 0080): dispatch `screen.yml` with `runners=auto`.
- **Training in Rust:** merged (#539): `study.yml`, `games/ice-and-fire/guides/training.md`.

**Rules the owner set:** the SPRT on 4 runners here, 8 for Ultimate Tic-Tac-Toe (ADR 0079); records-only changes travel with the next experiment's pull request (2026-12-23).

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **The collection runs by hand only** (#535, merged 2026-12-25; the workflow is enabled again, with no schedule): dispatch it after each submission's ranking games, before the next submission (ADR 0077).
- **Lost on 2026-12-27,** when that session's machine was replaced: its worktrees and stash, whatever was not pushed; the PyTorch scripts that judge a correction on plans played out, and those that train it together with a network (the trainer `near.py` is pushed); the first corrections' files (their rounded weights are in the bot's `net/near/` on `claude/ice-and-fire-e226-near`).
- **The nightly league is off** since 2026-12-17 (`disabled_manually`). Before it returns: Ice and Fire's file on `league-results` must restart from `main`'s fresh replay (#494; that push needs the owner's permission), and two shards of a night must stop giving their records the same names (`record_file_name` in `crates/cg-arena/src/cli.rs`; `league-night.yml` merges the folders).
- **Next change to the evaluation or the search, older nits:** E070's step and guard (no `allows_towers()` check, the enemy's reach computed twice, its test not checking the guarded cell); `think`'s doc (#344); E060's `IDLE_CAP` doc; E058's comments on `mines`.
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
- **CodinGame token:** in the machine of the session that submitted v055 (`~/.config/codingame/token`); once that machine is replaced, the next submission needs the device flow again. Account Tarleya. Never ask the owner for ranks.
- **Every GitHub screening or run is approved by the owner,** one by one or for a stated campaign; training runs too. SSE2 only.
- **GitHub:** the ruleset requires `CI passed`, `SPRT passed` and `Pull request title and labels`; an old cancelled hygiene run can block a merge (HTTP 405): run it again. `sudo dockerd` starts Docker (actionlint). Agents sharing `target/` can leave test binaries with a dead path: `touch crates/cg-arena/src/lib.rs`.
- The exact network entry the owner allowed stays out of the repository and of this file.

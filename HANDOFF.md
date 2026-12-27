# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- Studio, asked twice, no clear answer: (1) drag new units, towers and mines from a tray; (2) while a unit is dragged, fade the enemy units its move would cut off and show the next income; (3) pick matching pieces and board in one press; (4) a quieter mark than the dashed gold circle on units that can still move; (5) a key that shows the cells the enemy can take.
- Studio, not to build for now (the owner, 2026-12-26): the installed app opening offline.
- Proposed, no answer yet: `scripts/ci-scopes.sh` treats `codingame-submissions.txt` as docs.
- Dropped or settled, not to be raised again: the project audit's open decisions, the merge settings on GitHub (2026-12-25).

## In progress

**Studio:** #550 (the second audit's fixes) and #551 (no analysis board, record 0082) merged 2026-12-27. Their branches wait for the next prune.

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Then: "Keep going autonomously and now the goal is +80 elo !" (over the current release, at the judgement). Merges are not covered. 4 to 5 tasks at once; at most 14 machines, in parts of about 20 minutes (ADR 0076).

- **ADR 0073 reports owed:** in E223's entry: v047 and v048 against v045; v050 and v051 against v049 (+76.4, +156.2). Left: v050 and v051 against v048, v049 and v050 against v047. Then archive `claude/ice-and-fire-e219-variants`.
- **E225, v054** (#548, merged 2026-12-26): SPRT +82.6 [+52.7, +113.8] over v053, **1st of 108 in Legend, score 40.82** (submission 42119650, 29 lost of 160). Its scratch branches are archived (run 52025269107), its ranking games collected (run 52025215105). Its report over v051 is in E226's entry; the release's check goes there too.
- **After v054 (E226):** the goal stays +80 over the current release. The entry, on `claude/ice-and-fire-e226`, has what was tried since: v054's 29 lost games, studies 9 and 10 (no setting gains), a fitted choice between the compared plans (no gain), measures the networks lack (none helps), and how much a better score could bring (two players agree at 0.63 on which of a turn's plans is better; the bot's scores tell a quarter of it).
  Also in the entry: a small convolutional network neither gains as a chooser of the final plan nor teaches the fast network (it cannot take in what the other says), though averaged with today's three teachers it doubles their lead in foreseeing results.
  **In progress (2026-12-27):** one layer that reads each cell with its neighbours, as a correction of the networks. Trained for longer, and counting 2/3 beside the networks' mean, it gains about **+21 Elo over no correction at equal time** (runs 52094231123 and 52099417523, 197,000 games). Screened over v054, 4,000 pairs each (run 52106382722, branch `claude/ice-and-fire-e226-bot`): 2/3 all along (52b7cd0) +21.6; **less of it on turns 7 to 12 (`a`, 4122b43) +39.0 [+31.6, +46.4]**; more of the formula late and less of the large network besides (75b87c7) +37.5. Study 52108960479: no other weight by turn gains, so `a` stays. The small network and its correction alone lose 49 ± 3 (52117438741). Study 52126015698: 40% more time is worth +42, **+31 of it in the short games alone**; both corrections averaged, capped, a third round, the reverse order all lose. Corrections that see farther (52105747090): no gain. **Each short game's answers tried in the two others: +26.1 ± 4.0** (studies 52132344586 and 52140932119; nearly all of it from the opponent's answers), **screened at +65.3 [+57.9, +72.7] over v054** (59b7d6d on `claude/ice-and-fire-e226-bot`, run 52149161905; the head, fc1189d, is a little faster with the same answers). **Running:** 52148931069 (four corrections taught in other ways, `near6.txt`, in games; none foresees better), 52150312786 (more made of these answers, 640de96); next, the opponent answering again once our answers are known (same branch's head). `trainer/conv/export.py` (conv branch) writes a trained correction as the bot's weights. Dropped too: the last weights moved by games. Dropped: an output for each kind of position, cuts offered with a tower or after a move, training on the correction's own games.
  Tried and dropped: plans built against a line of three turns (-36.9 ± 5.1). The games of the training already start from positions that searches imagine: nothing to add there.
  A bot packed with too few of the second layer's pairs (`KEPT`) plays, but badly: only the test `the_weights_are_read_to_the_last_byte` tells.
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
- **CodinGame token:** none on any machine since 2026-12-27; the next submission needs the device flow again. Account Tarleya. Never ask the owner for ranks.
- **Every GitHub screening or run is approved by the owner,** one by one or for a stated campaign; training runs too. SSE2 only, no change to the time budget.
- **GitHub:** the ruleset requires `CI passed`, `SPRT passed` and `Pull request title and labels`; an old cancelled hygiene run can block a merge (HTTP 405): run it again. `sudo dockerd` starts Docker (actionlint). Agents sharing `target/` can leave test binaries with a dead path: `touch crates/cg-arena/src/lib.rs`.
- The exact network entry the owner allowed stays out of the repository and of this file.

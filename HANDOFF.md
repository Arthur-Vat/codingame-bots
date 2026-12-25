# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- Nothing.
- Dropped or settled, not to be raised again: the project audit's open decisions, the merge settings on GitHub (2026-12-25).

## In progress

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Then: "Keep going autonomously and now the goal is +80 elo !" (over v049, at the judgement). Merges are not covered. 4 to 5 tasks at once; at most 14 machines, in parts of about 20 minutes (ADR 0076).

- **E219, owed:** v047 (18cacef51) against v045, 4,000 pairs, seed 21901, from `claude/ice-and-fire-e219-variants`; v048's is run 51760524291, +139.4 [+131.8, +147.1], to record.
- **E221, v050** (#532, merged): 2nd of 106 on CodinGame, score 36.72 (recorded in E222's branch). Its ADR 0073 report against v048 and v047 is still to run.
- **E222, v051** (#538, merged): 1st of 106 in Legend, score 38.01 (submission 42101256). Its rank is on `claude/ice-and-fire-e223-newest-networks`, for E223's pull request. The collection of its games runs (51751596125). The goal for the next release is +80 again, submission included (the owner, 2026-12-25).
- **E223, next** (entry on `claude/ice-and-fire-e223-newest-networks`; #539 and #540 are merged): networks with less error do not beat v051; `later` (rare actions tried last) is +7.4 [+1.6, +13.1] over five looks, to be stacked; twice the thinking time is worth +29.8 ± 10, half -52.2 ± 10. **Networks of twins** (units by pairs, one seeing the mirrored map: the old ones cannot tell the flanks apart), branch `-e223-twins`: less error than the old design's. A third of their units never change and are left out when packed, so two of 256 units fit in the file. Taught by other networks and by the results (`--beside 3`), over v051 (± 10): te0 +30.0, te3 with te0 +41.4 (hand-made share 20%), **te0 with tf6 +51.3, the best so far (x1, 957cbbedc)**. **The smaller bot** (the owner, 2026-12-25: "look at ways to save a lot of characters"): `-e223-smaller`, 78,504 characters for x1's 91,130, same play; four networks now fit, but each costs time (a third +21%, a fourth +30%). **In screening:** `-e223te-variants` (run 51785520279: a third network, share 20%, no old planner) and `-e223rm-variants` (run 51788832827: without the deep step, near ties or four hand-made terms, against the smaller bot, kept as a file of `releases/` on that branch only). **In training:** `e223-twins10.txt` (run 51782181774); then `e223-twins11.txt`, on games by te0's bot (run 51782327350). Errors, agreement between networks and games at a quarter of the time do not foresee strength. The ideas agreed with the owner are in the entry.
- **Use of GitHub's 20 machines** (the owner, 2026-12-25, after hearing of GitHub's terms): no cap, "reduce only if it is ineficcient", "make sure that everything is oriented towards iterating fast on the release". So: run all day what serves the next release, stop what no longer does. While machines train, look for gains apart from the network. `claude/background-studies` (games that fill idle machines) stays set aside.
- **Judgements that grow with the free machines:** merged (#540, ADR 0080): dispatch `screen.yml` with `runners=auto`.
- **Training in Rust:** merged (#539): `study.yml`, `games/ice-and-fire/guides/training.md`.
- **Scratch, never to be merged:** `claude/ice-and-fire-e220-factors` and `-e222-teach`, the Python generator and trainer (`games/ice-and-fire/bots/datagen/`); artifacts kept 7 days. To archive once the training's pull request is merged.

**Rules the owner set:** the SPRT on 4 runners here, 8 for Ultimate Tic-Tac-Toe (ADR 0079); records-only changes travel with the next experiment's pull request (2026-12-23).

## Open questions

- Ice and Fire: equal military power at turn 100 is still unseen on CodinGame (draw?).

## Follow-ups

- **The collection runs by hand only** (#535, merged 2026-12-25; the workflow is enabled again, with no schedule): dispatch it after each submission's ranking games, before the next submission (ADR 0077).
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

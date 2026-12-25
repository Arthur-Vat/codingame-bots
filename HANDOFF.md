# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- Nothing to approve on 2026-12-25 at 18:35.
- Proposed, no answer yet: a pull request that only records a rank should not run the game's whole test suite (`scripts/ci-scopes.sh` and `codingame-submissions.txt`).
- Dropped or settled, not to be raised again: the project audit's open decisions, the merge settings on GitHub (2026-12-25).

## In progress

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Then: "Keep going autonomously and now the goal is +80 elo !" (over the current release, at the judgement). Merges are not covered. 4 to 5 tasks at once; at most 14 machines, in parts of about 20 minutes (ADR 0076).

- **ADR 0073 reports owed:** in E223's entry: v047 and v048 against v045; v050 and v051 against v049 (+76.4, +156.2). Left: v050 and v051 against v048, v049 and v050 against v047. Then archive `claude/ice-and-fire-e219-variants`.
- **E221, v050** (#532, merged): 2nd of 106 on CodinGame, score 36.72 (recorded in E222's branch).
- **E222, v051** (#538, merged): 1st of 106 in Legend, score 38.01 (submission 42101256). Its rank: #543, merged, as is the studio's new layout (#541). The collection of its games runs (51751596125). The goal for the next release is +80 again, submission included (the owner, 2026-12-25).
- **E223, v052** (#544, merged on 2026-12-25 as 0d96997fe): +93.9 [+88.5, +99.4] over v051 at the judgement; **1st of 106 in Legend, score 38.66** (submission 42106222), 126 of 160 ranking games won; 16 of the 34 losses are to zasmu, 12 to Miek93. Its rank and submission line are on `claude/ice-and-fire-e224`, for the next pull request; then dispatch the collection for its games. Its reports against v050 and v049 are still to play.
- **E224, the release after** (entry and code on `claude/ice-and-fire-e224`; `claude/ice-and-fire-e224-fits` is scratch: its `study.sh` also reads the older runs of games, stored as `study-*` until 2027-01-01). The bot is limited by how it judges turns, not by the turns it finds. Running or ready, 2026-12-25 at 18:00:
  - *Leaves:* networks learn the positions that a search asks about, and how those of one search compare (`playouts --leaves 1`, `fit --leaves --apart`); positions of seed 50 being made.
  - *Factors* (run 51823851649, branch `claude/ice-and-fire-e223-factors`): games that draw 32 settings of the search at random, to tune them all at once.
  - *Games of v052* (seed 40, run 51827954664), then new networks. **The trainings of E223 never read the newer games** (corrected there), so what a better bot's games teach is still to measure: `e224-leaves.txt`, its fifth line.
  - *Networks that see both sides with the same weights* (`--both`): the bot of this branch reads them; as good with half the weights at 256 units.
  - Tried without gain, in E223: squared units, predicting the land, a second layer of 32, more networks, time kept for the look-ahead. A policy network was designed on paper only.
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

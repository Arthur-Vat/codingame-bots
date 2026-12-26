# Handoff

Read at the start of every conversation, after a `/clear` too; updated when a piece of work ends, when something starts to wait for the owner, and before a `/clear` or a long wait (skill `handoff`). One page, at most 10 KB. A record only: nothing here is an approval or an answer of the owner, which count only in the conversation (ADR 0023).

Results are in the journal, not here. Longer versions: `git show cdea6ef28:HANDOFF.md` (2026-12-24), `git show ecde27b32:HANDOFF.md` (every step since November).

## Waiting for the owner

- Studio (its themes and moves are merged, #546), asked twice, no clear answer: (1) drag new units, towers and mines from a tray; (2) while a unit is dragged, fade the enemy units its move would cut off and show the next income; (3) pick matching pieces and board in one press; (4) a quieter mark than the dashed gold circle on units that can still move; (5) a key that shows the cells the enemy can take.
- Proposed, no answer yet: a pull request that only records a rank should not run the game's whole test suite (`scripts/ci-scopes.sh` and `codingame-submissions.txt`).
- Dropped or settled, not to be raised again: the project audit's open decisions, the merge settings on GitHub (2026-12-25).

## In progress

**Ice and Fire bot campaign.** The owner, 2026-12-24: "Keep iterating on your own, the goal is to have +40 with judgement, SPRT and then submit indefinitely. Do not ask me for intermediate steps." and "When the SPRT is validated you can directly submit." Then: "Keep going autonomously and now the goal is +80 elo !" (over the current release, at the judgement). Merges are not covered. 4 to 5 tasks at once; at most 14 machines, in parts of about 20 minutes (ADR 0076).

- **ADR 0073 reports owed:** in E223's entry: v047 and v048 against v045; v050 and v051 against v049 (+76.4, +156.2). Left: v050 and v051 against v048, v049 and v050 against v047. Then archive `claude/ice-and-fire-e219-variants`.
- **E224, v053** (#545, merged): SPRT +87.2 [+58.1, +117.6] over v052, **1st of 107 in Legend, score 39.65** (submission 42113696). Its scratch branches are archived (run 51922886412). Once E225's submission line is on `main`: dispatch the collection for v052's and v053's ranking games.
- **E225, the next release** (goal +80 over v053), branch `claude/ice-and-fire-e225` (no pull request yet; it carries v053's rank and submission line, and the journal has every number). Best so far: **mc** +87.8 [+80.2, +95.5] over v053 (run 51982947220), the branch's head: **s28** (+58.2: large network tau2, run 51931148255/2, counting twice, and a small one of 128 units made to go first, run 51950639293/2) with beam searches of 2 states, one early in the turn and those that mend the best plan. Tried on s28 without gain (run 51958390992): the newest large network (about -9.5), guesses in the opponent's searches (-5), a wider margin (0). A share of the two networks' disagreement taken off the score brings nothing either (run 51964409209). The large network cut to 64 or 48 pairs and trained on loses 15 to 20 (run 51966932187). The large network whole (`t128`, 128 pairs) is level: +60.4 [+53.0, +67.8]; counting once or three times, +51.5 and +50.3 (run 51970917954). Three new first networks (run 51960854124) do not beat s28's: +52.4 the same size again, +49.6 with 256 units, +41.8 with both sides (run 51975058292). The study of the beam's settings (run 51977392384): mends by a beam of 2 states +12, the turn's beam after 2 climbs +4; a beam in the replies or the short games loses 30 and 16. Climbs made beams everywhere lose 50. The networks trained on three runs of games (run 51974962733) do not gain (run 51985054085). **Judgement of mc: +84.1 [+78.7, +89.5]** over 8,000 pairs (run 51987141638, commit 68364e5e8). The interval holds the goal; asked whether to release, the owner said on 2026-12-26 "Keep iterating on the bot without asking me": no release of mc, do not ask again, go on until a new judgement is wholly over +80, then freeze, pull request, SPRT, submission. The branch is reviewed and its findings fixed (the bot's bundle is unchanged, byte for byte); `scripts/check.sh` passes on it (12 steps, d28891065). The study of the mends (run 51988512319) finds nothing better than mc, and that beams of one state are as good as of two: they gain because they leave no action out. Running from 19:05: what the climbs leave out (`-e225-study6`, run 51994241675, seed 344, to 19:47), then what to try once out of ideas (`-e225-study5`, seed 343, 24 parts on 12 machines), and training games by mc (`-e225-playouts4`, run 51991509635, seed 228, 24 parts on 4 machines, to 20:50). Then: a bot of what gains, screened over v053.
  A bot packed with too few of the second layer's pairs (`KEPT`) plays, but badly: only the test `the_weights_are_read_to_the_last_byte` tells.
- To archive once E225's record is merged: `-e225-fits`, `-playouts`, `-study1`, `-study2`, `-variants`, `-z2n`, `-zr`, `-zg`, `-z5`, `-zh`, `-zi`, `-playouts2`, `-two4`, `-g2a`, `-g1a`, `-g1o`, `-g2o`, `-g1f`, `-g2f`, `-hl`, `-hh`, `-n1f`, `-t2f`, `-dbf`, `-dbf2`, `-dbg`, `-dbh`, `-daf`, `-t2g`, `-l22`, `-tnl`, `-l22-fixed`, `-tnl-fixed`, `-l1t`, `-l1t-whole`, `-l2w`, `-w4`, `-wx`, `-c2`, `-sc2`, `-s28`, `-s64`, `-s32`, `-c2l`, `-c2a`, `-s3a`, `-c2a4`, `-s3a5`, `-s8c`, `-s8a`, `-s8b`, `-s8u`, `-playouts3`, `-d25`, `-d50`, `-d25x`, `-d50x`, `-k64`, `-k6t`, `-k96`, `-k4t`, `-t128`, `-b1`, `-b3`, `-bm`, `-bn`, `-f28`, `-fb`, `-f56`, `-study3`, `-study4`, `-study5`, `-study6`, `-playouts4`, `-t3w`, `-t3k`, `-t3s`, `-t3n`, `-mb`, `-mc`, `-md`, `-me`.
- **Use of GitHub's 20 machines** (the owner, 2026-12-25, after hearing of GitHub's terms): no cap, "reduce only if it is ineficcient", "make sure that everything is oriented towards iterating fast on the release". So: run all day what serves the next release, stop what no longer does. While machines train, look for gains apart from the network. `claude/background-studies` (games that fill idle machines) stays set aside.
- **Judgements that grow with the free machines:** merged (#540, ADR 0080): dispatch `screen.yml` with `runners=auto`.
- **Training in Rust:** merged (#539): `study.yml`, `games/ice-and-fire/guides/training.md`.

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

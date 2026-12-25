---
name: run-experiment
description: Runs one bot strength experiment end to end - hypothesis, journal entry, screening, candidate release, SPRT, and the merge or the dropped entry. Use when the owner has asked for an experiment on a game's bot.
---

# Run a bot strength experiment

The steps and rules are in `docs/WORKFLOW.md` ("An experiment, step by step") and decision records 0012 to 0015, 0020 and 0042. This is the checklist.

## Before starting

- The owner has asked for this experiment, or approved it from a proposal: experiments are heavy (implementation, CI hours, the owner's usage). Strength work on a game is paused when the roadmap says so.
- One experiment per pull request, one hypothesis per experiment; a combined release also carries the entries of gains that waited (ADR 0062).
- Number: the next `ENNN` in `games/<game>/journal/README.md`. Branch: `claude/<game>-eNNN-<short-name>`.

## Steps

1. **Journal entry first:** `games/<game>/journal/ENNN-<short-name>.md` from `template.md`, with the hypothesis, `short`, `screening` and the change; `scripts/results-tables.sh --write` adds its row to the journal's index (never edit a generated table).
2. **Change the bot** (an `implementer` agent can do it from a spec, skill `land-work`). Run `CLAUDE.md`'s checks; the bundle must stay within 100,000 characters (ADR 0037).
   For a complex change, an optional position check can come before screening: the variants on chosen positions against the control, to see that they play as intended; how to keep it free of bias is in `docs/WORKFLOW.md` (step 1, "a position check before screening").
3. **Screen on GitHub** before spending an SPRT (ADR 0049, decision 2; `docs/WORKFLOW.md`): push each variant of the bot as a commit (or a branch) of the experiment's branch, then dispatch `screen.yml`: up to 14 calibrated runners share the pairs in blocks (ADR 0073), at CodinGame's speed and real limit (ADR 0048; ADR 0049 decision 8 for Ultimate Tic-Tac-Toe).

   Variants are `NAME=REF` (a commit SHA, a branch or a tag), 1 to 8; `baseline` is a release name (empty: the newest); `pairs` is 400 for each variant by default, `runners` is `auto` for a judgement (it takes the free machines and counts them again every 5 minutes, five times: ADR 0080), and empty for one per 250 pairs in all, but give the number: until its games start, a run without it counts as 14 and holds back the other experiments; and with a given number of runners each plays at most 1,000 (a run that asks for more fails at its plan, and so does one that does not fit beside the experiments in progress, which hold together at most 16 machines: ADR 0078).

   While an `auto` run builds its bots (a few minutes), other runs count it as 14 machines; between a lone scout's end and the next wave they count it as 0 for some seconds, so one machine too many can be held.

   `seed` is empty for the run's own maps (ADR 0066; the SPRT plays maps of the candidate's own, so a screening and the SPRT share none); `arena` is empty for whole games, or `early` for games cut by the game's early arena (`games/<game>/arena/src/bin/<game>-arena-early.rs`).
   ```sh
   R=Arthur-Vat/codingame-bots
   gh api -X POST repos/$R/actions/workflows/screen.yml/dispatches -f ref=claude/<game>-eNNN-<short-name> \
     -f 'inputs[game]=<game>' -f 'inputs[bot]=<bot>' -f 'inputs[variants]=a=<sha> b=<sha>' \
     -f 'inputs[pairs]=1200' -f 'inputs[runners]=10' -f 'inputs[experiment]=ENNN'
   ```
   Find the run with `gh api "repos/$R/actions/workflows/screen.yml/runs?per_page=3"`, then its jobs (`gh api repos/$R/actions/runs/<run>/jobs --jq '.jobs[] | {name, conclusion, id}'`), and read the results from the annotations of the job `Summary` (`gh api repos/$R/check-runs/<job id>/annotations`: one notice per variant with its Elo, interval, pairs and faults, a warning per variant that lacks pairs) or from that job's log. The workflow's header lists the inputs.

   For a quick look, screen locally instead: `scripts/screen.sh local <game> <bot> <name> <ref> games/<game>/releases/<release>.rs <pairs> <seed>`, or the game's arena directly (`target/release/<game>-arena --help`). Say in the entry what was played.

   When a change to the opponent model is stacked on a candidate (a waiting one included, step 7), screen it against the SPRT's baseline release too, and count only a gain that shows there: a gain against a bot that plays as the model predicts may not hold against another ([E209](../../../games/ice-and-fire/journal/E209-transfer.md)). If a variant is clearly weaker, drop it; if all are, stop here (step 7) without a release.

   **After each screening, tell the owner in one message** (the owner, 2026-11-30): the summary's first table, as the workflow writes it, the experiment, the variant and its Elo over the latest release:

   | Experiment | Variant | Elo over ice-and-fire-v037 [95%] |
   |---|---|---|
   | E131 | control | +16.1 [+7.7, +24.5] |
   | E131 | rank | +3.3 [-5.1, +11.6] |

   with the rows of the experiment's earlier screenings when there are any, nothing else in the table; then a short summary of the variants screened altogether, in plain words (what each changes, which hold up, what was learned); then a form (skill `ask-decision`) with the next step and its options (an SPRT of a variant, a confirmation on a fresh seed, a retry changed, a drop), the recommended one first. In a campaign the owner told you to run without questions, no form: take the recommended step and say so; a merge still needs the owner's approval, and a submission too unless the owner gave it in advance (ADR 0023, ADR 0047).
4. **Freeze the candidate:** `scripts/new-release.sh <game> <bot>`, which writes the minified release and its readable copy (ADR 0045). In the same commit, run `scripts/results-tables.sh --write` (the game README's current release) and point the root README's games table to the new release: `scripts/check-docs.sh` requires them. The same pull request carries any change of records that waits (a rank, a promotion): it gets no pull request of its own (the owner, 2026-12-23).
5. **Open the pull request** (`feat(<game>): ENNN, <what changed>`), review at the bot tier (skill `review-pr`). Push nothing more to the branch until its SPRT ends: any push cancels it, which is wanted only when the bot under test must change (a bug the review found).

   The SPRT workflow plays the smoke test and the SPRT: at CodinGame's speed and real limit in every game (ADR 0048, ADR 0049 decision 8); a game with several SPRT runners (`SPRT_RUNNERS`: 4 for A Code of Ice and Fire, 8 for Ultimate Tic-Tac-Toe) shares its pairs between calibrated runners (`sprt-parallel.yml`, ADR 0074), and the pull request adds exactly one release.

   If it accepts, the league of the release runs on the same pull request (800 pairs per pairing: about 3 to 3.5 hours for Ultimate Tic-Tac-Toe at scale 1) and posts its result lines in a comment. A game with a nightly league (`LEAGUE_NIGHTLY=true`, today both games) has no league job on the pull request: the release merges on its SPRT and the nightly league rates it overnight on the branch `league-results`.
6. **Record the result:** copy the SPRT comment's summary into the entry (`sprt`, its state alone, `elo`, `pairs`, `full_time`, `screening`, `decision`), then run `scripts/results-tables.sh --write`.

   For a game without a nightly league, copy the league comment's lines verbatim and in order at the end of `games/<game>/league.jsonl`, never through `jq` (the seeds are 64-bit), and regenerate `LEADERBOARD.md` with the command in the comment, on Linux, in the same pull request: the check `League results` fails until both match. A game with a nightly league skips this copy: its results reach `main` in the weekly pull request. Commits that change only Markdown and the results file reuse the SPRT's and the league's results.
7. **Accepted:** ask the owner to approve the merge (skill `land-work`, step 4; ADR 0023), then skill `deliver-release`.

   **Accepted below +15 Elo** (ADR 0062): do not merge; record the SPRT with the pull request and head commit it tested, set `decision: waiting`, leave the pull request open, and start the next experiment from its branch, screened against its release file. If that experiment gains, remove the waiting release file and its readable copy before `scripts/new-release.sh`, so that its pull request adds one release with the same number, carrying both entries; it ships on acceptance whatever its estimate.

   In that pull request, give the waiting entry `shipped_with: ENNN` in place of `release` and `decision` (ADR 0072); once it is merged, close the waiting pull request. If it fails, merge its dropped entry from a branch of `main`; the gain keeps waiting.

   **Rejected or inconclusive:** remove the release file, its readable copy and the bot change, revert the root README's line, set `release: none` and `decision: dropped` (and give each entry that pointed to it these again, except a waiting gain's), run `scripts/results-tables.sh --write`, explain in the entry what was learned, and ask the owner to approve merging the entry alone (skill `land-work`, step 4).

## The end of a campaign

A campaign (experiments stacked toward one goal) is judged by one run of 8,000 pairs of its final bot against the release it started from, never by an SPRT's estimate, and is reported with games against two older releases: "A campaign's result" in `docs/WORKFLOW.md` (ADR 0073).

## Keep

Code worth keeping from a dropped experiment stays reachable: a closed pull request keeps its commits (ADR 0021), and `claude/archive` keeps those of a branch with no pull request (ADR 0065). Name it in the entry. Once the pull request that carries an experiment's last record is merged (its release, its dropped entry or a combined release), dispatch the Prune branches workflow with `dry_run` unchecked and `archive` set to the experiment's branches, and tell the owner what it archived and deleted (ADR 0065, decision 4).

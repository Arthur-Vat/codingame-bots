# Game analysis: CodinGame games recorded and analysed

The tool that records games played on CodinGame, rebuilds them with our engines, and reports how the top players play and where our bots lose to them ([ADR 0056](adr/0056-codingame-game-analysis.md)). It is a framework for any two-player game of the repository, applied first to A Code of Ice and Fire. Built: fetching and collection, conversion and check, profiles and weaknesses, the economy-or-fighting tables, versions of players, decisive moments and the judge comparison. The studio opens such a game's record like any other; showing CodinGame games apart is outside this plan.

**Contents**

- [What it is for](#what-it-is-for)
- [What CodinGame gives](#what-codingame-gives)
- [Overview](#overview)
- [The framework's parts and the game's parts](#the-frameworks-parts-and-the-games-parts)
- [Stored data](#stored-data)
- [Fetching and playing](#fetching-and-playing) (collection, `scripts/codingame.sh`)
- [The analysis](#the-analysis) (check, reports, judge, decisive moments)
- [The owner's answers (2026-11-06)](#the-owners-answers-2026-11-06)

## What it is for

The owner's goal: identify the strategies of the top bots, and our weaknesses against them. A report gives one profile per top bot: its opening, when it attacks, how it uses its resources (in Ice and Fire: towers, mines, gold), how it beats us, and what we could copy.

## What CodinGame gives

From CodinGame's API reference, read 2026-11-06 ([CODINGAME.md](CODINGAME.md#api)):

| Source | What we get | Cost |
| --- | --- | --- |
| Ranking games (`GET .../battles`, `GET /games/{id}`) | every game a submission of ours played, with opponents' names and agent ids | requests only (120 a minute) |
| Test games (`POST .../test-games`) | any code of ours against chosen opponents (our league and lower), fixed or random game options | one at a time; 80 an hour, 600 a day, shared with the owner |
| Replays (`replay_game_id`) | a ranking game of ours replayed with other code: same options, opponents and our seat | as a test game; only current-league games, against opponents we can still test against, and not old games, which CodinGame drops ([CODINGAME.md](CODINGAME.md)) |
| Other players' games | not listed; a known id can be read (`GET /games/{id}`) unless its challenge disables replays | requests only |

A game's log (JSON) has the options (for Ice and Fire, `seed=<signed 64-bit number>`), the players and frames. A frame carrying a player's output is that player's answer for one turn (`;`-separated commands); the frames between describe their effects. The log ends with ranking and scores. Debug output (stderr) is there for our code in test games only.

In test games our code is player 0. Replays keep our seat in the ranking game.

## Overview

```
CodinGame API ──scripts/codingame.sh──► branch claude/codingame-games: logs + index (network)
                                              │
                    game's conversion ────────┤ records (ADR 0027) + origin     (offline from here)
local arena games ── already records ─────────┤
                                              ▼
                    game's engine: rebuild and check against CodinGame's result
                                              ▼
                    game's review binary: trace (boards, metrics, phases, moments)
                                              ▼
            cg-review: profiles, events, openings, weaknesses, judge comparison
                                              ▼
            Markdown report in games/<game>/research/codingame/  (main)
```

Only the first arrow touches the network. The rest reads files, so it runs in a session, in CI or on the owner's computer.

## The framework's parts and the game's parts

| Part | Framework (any game) | Game |
| --- | --- | --- |
| Fetching | `scripts/codingame.sh` | the puzzle id (`CODINGAME_PUZZLE` in `games/<game>/evaluation.env`) |
| Storage | the data branch | nothing |
| Conversion | reading a log, the record's `origin`, the check report | frames to answers, options to a seed |
| Rebuild and check | run it on every game, leave out and list disagreements | its engine and referee |
| Trace, events, openings | the trace type, metrics reports, rates and counting | its review binary's metrics, phases, moments; which events a ply has; a side's first plies as tokens, the same from both seats |
| Profiles and weaknesses | all of it | nothing more |
| Judge comparison | running the judge, agreement and score gaps | a position as the bot reads it, reading the answer, comparing moves |
| Report | the Markdown sections and tables, with the game's names | optionally a section of its own |

### What a game provides

Four traits; read their doc comments for each method. Ice and Fire implements them in `ice-and-fire-review`.

| Trait | Where | What it covers |
| --- | --- | --- |
| `FromCodinGame` | `cg_arena::codingame` | the game's folder name, the seed from the options, every turn's answers from a log |
| `Profiling` | `cg_review::profile` | the key metrics, events, openings, compared turns, which metrics are better lower, the resource and its spending; optional `EconomyHooks` |
| `Decisive` | `cg_review::moments` | the decisive kinds of moments, the exposure metric and its thresholds |
| `Judging` | `cg_review::judge` | how two moves compare, the gap threshold, the decided bound |

- `cg-review` reads traces only and does not depend on `cg-arena`. The game's judge runs outside the crate, as a child process fed a bank of positions; the module aggregates its judgements.
- The bank (positions with the move played) and the judge's output (a line a position) are the game's to define (Ice and Fire: `games/ice-and-fire/bots/plan/src/analysis.rs` and `analysis/judge.rs`). A game without a judge leaves that section out.
- The trace and rebuild come from the game's review binary (a new game adds its own, [ADR 0043](adr/0043-game-reviews-by-haiku.md)).

### Kinds of games

- Alternating and simultaneous turns both fit: a record's turn holds the answer of every seat that answered.
- With several commands a turn, `answers` keeps the line as the referee reads it, and `events` counts what it holds.
- More than two players, or none (optimization, code golf), are outside the framework: the record and trace have two seats. Index and profiles keep players as lists, so the record would be the main change.

## Stored data

The branch `claude/codingame-games` has no pull request and is never merged, like `claude/handoff` ([ADR 0024](adr/0024-handoff-branch.md)): sessions may push only to `claude/` branches ([ADR 0021](adr/0021-prune-finished-branches.md)), and pruning keeps it as a standing branch ([ADR 0065](adr/0065-archive-finished-branches.md)). It holds:

```
<game>/logs/<game_id>.json        the log as the API gave it, without the response's rate limits
<game>/index.jsonl                one line a game
<game>/batches/<batch>.json       a test-game batch
<game>/leaderboard/<date>.json    the leaderboard's top 100 at each fetch: ranks, names, agent ids
<game>/candidates/<name>.rs       a test day's candidate
```

**Index line**: CodinGame's game id; kind (`ranking`, `test`, `replay`); end and fetch times; submission id (ranking) or release and batch (test); our seat; every player's name and agent id; the ranking; the game options.

- Ranks come from the leaderboard snapshots (logs give none). Players are matched by name, since an agent id changes at each submission. "The top 10" of a report means the top 10 of the snapshot it names.
- Test games and replays add optional keys at the end: `batch`, `release` (test), `replay_of`, `release` (replay). A test game's `ended_at` is when the script saw it done; a `fetch-ids` game has `ended_at` null, and `our_seat` null when we did not play.

**Batch file**: name, game, puzzle, release and the SHA-256 of the file sent, date, the leaderboard snapshot, opponents (name, agent id, rank), maps (`game_options` lines) and one entry per planned game: opponent, agent id, options, `status` (`planned`, `done`, `failed` after 3 attempts), attempts, ids, seconds, failure. It is rewritten after every game, so an interrupted batch resumes with its planned games only. A test day's batch ([ADR 0067](adr/0067-zasmu-test-days.md)) also has `candidate`, `candidate_sha256`, and in each game `bot` (`release` or `candidate`).

Records are not stored: they are rebuilt from the logs, so a fix in a conversion applies to every game. A record ([ADR 0027](adr/0027-game-records.md)) has an optional `origin` (CodinGame's game id, kind, each seat's agent id), from format 2. CodinGame gives no answer times, so the record says they are unknown.

## Fetching and playing

### The collection

The workflow `codingame-collect.yml` runs by hand, once a submission's ranking has ended and before the next submission ([ADR 0077](adr/0077-codingame-games-collected-by-hand.md)), with a token the owner stored ([ADR 0058](adr/0058-codingame-collection-on-github-actions.md)). It fetches our new ranking games, pushes them to `claude/codingame-games` and writes a job summary.

With its input `test_games`, on the owner's word, it also:

1. replays, with the newest release, the ranking games where zasmu had the first seat ([ADR 0061](adr/0061-daily-collection-against-zasmu.md));
2. plays the day's batch: up to 500 test games of the newest release against zasmu, the first 50 on `games/ice-and-fire/codingame-seeds-50.txt`, the rest on fresh random maps drawn when the batch is made (`--fresh-maps`, [ADR 0063](adr/0063-fresh-maps-and-copies-left-out.md)). It leaves 100 of the 600 test games of 24 hours to the owner, and stops before the job's time runs out or when `main` has a newer release ([ADR 0059](adr/0059-collection-follows-the-newest-release.md)); another run of the same day resumes the batch.

Token setup: [CODINGAME.md](CODINGAME.md), "The collection's token". Checks: skill `collect-games`.

### scripts/codingame.sh

A shell script with `curl` and `jq`. The token is read from `~/.config/codingame/token` ([ADR 0047](adr/0047-codingame-api.md)) or `CODINGAME_TOKEN_FILE`, and never printed. `--help` lists every option.

| Command | What it does |
| --- | --- |
| `fetch GAME [--submission ID]` | takes a leaderboard snapshot and stores the new ended ranking games of the current (or given) submission |
| `fetch-ids GAME [--kind ranking\|test\|replay] ID...` | stores the logs of ids the owner gives (`ranking` by default). Ids are never guessed or scanned |
| `batch GAME RELEASE.rs [...] [--play]` | plays a release against top players |
| `replay GAME RELEASE.rs [...] [--play]` | replays our stored ranking games with a release |

- All take `--data DIR` and `--push` (commits `chore(repo): codingame games: <game>, <what>` with logs, index, snapshots and batch files only, and pushes to `claude/codingame-games`). A rejected push keeps the worktree and prints its path, commit and push command; a run that fails midway still commits what it stored.
- **Without `--play`, `batch` and `replay` only print the plan** and write nothing.
- The script sends the release file unchanged, never touches the IDE (`show_in_ide`, `overwrite_ide_code`) and never submits.
- The release must be a file of `games/<game>/releases/`.
- Exit 3: CodinGame refused the token.

**batch.**

- Options: `--top N` (10) or `--opponents NAME,...` (top-100 nicknames), `--games-per-opponent K` (10), `--seeds FILE`, `--fresh-maps`, `--name NAME`.
- Maps come from `games/<game>/codingame-seeds.txt` (cycled if it has fewer than K): 10 seeds drawn once, so every release and opponent play the same maps. Games are interleaved: every opponent on the first map, then the second.
- A batch of the same name is resumed, not made again. Without `--name`, the newest unfinished batch of the same release, number of maps and opponents is resumed, else one is named date-release-topN. A resume plays planned games, and failed ones except refusals of the request (such as `INVALID_OPPONENT`).
- `batch`, `replay` and `fetch-ids` exit 1 when a game failed.
- Three failed games in a row (3 attempts each, or one for a 422 or a 409 other than a running test game) stop the run with exit 1; they stay planned, so an outage burns about 9 starts.
- `--keep N` stops cleanly (exit 0) before a game that would leave fewer than N of the 600 of the last 24 hours (read with `GET /limits` before each start; an unreadable limit stops with exit 1). `--max-hours H` stops cleanly after H hours, also before any wait that would cross it. `--max-games N` stops after N games. `--until-newer-release` stops when `main` has a newer release. TERM or INT publishes what is stored.

**Test day** ([ADR 0067](adr/0067-zasmu-test-days.md)): `batch ... --candidate FILE --candidate-name NAME`.

- K is still the number of maps: each is played by the release and by the candidate (any `.rs` file, sent unchanged), the release first on even map indexes and the candidate first on odd ones. So 2 K games per opponent.
- The name may not be the release's or look like `GAME-vNNN`. Another file under a stored name is refused (exit 2). A batch resumes only with the same candidate (name and SHA-256). Totals are split by bot.
- Its index lines carry the candidate's name as `release`, so release analyses leave them out.
- `--candidate-of-the-day` (the workflow's runs with `test_games`) resumes today's unfinished test day of this release and opponents instead of the normal batch.
- `ice-and-fire-review codingame-test-day --data DIR --batch NAME [--turn 14] [--resamples 10000] [--seed 1]` prints each bot's results and land at that turn, and paired differences over the maps both played, with 95% intervals.

**replay.**

- Takes our stored losses (`--all`: wins too), filtered by `--opponents`, `--seat N`, `--since DATE`, newest first, at most `--limit` (20), skipping those already replayed with this release. `--keep` and `--max-hours` as for `batch`.
- A game older than 7 days that CodinGame no longer has ("Game not found") is no failure: asked once, and after three in a row the older ones are left alone.

**Release of our ranking games.** `games/<game>/codingame-submissions.txt` lists `<submission id> <release> <date>`. `fetch` writes `release` into new index lines; `fetch GAME --backfill-releases` adds it to old ones with no request.

**Waiting.** On a 429 it waits the API's `Retry-After`; a failed test game (no code machine) waits a minute (`CODINGAME_RETRY_WAIT`), at most 3 attempts, each counted against the limits; with no test games left it waits for the window's reset.

**Copies and maps** ([ADR 0063](adr/0063-fresh-maps-and-copies-left-out.md)): on the same map and seat both bots often play the same game move for move (8% of games by 2026-11-29). A statistical analysis leaves out each game whose moves (both sides) repeat an earlier game's, and resamples whole maps (`game_options`), not single games.

## The analysis

It reads traces made by a game's review binary (Ice and Fire's today). The report and moments commands of `ice-and-fire-review` take `--data DIR` and `--me NAME`; its `--help` lists the rest.

### Check

Every converted game is replayed by the engine; the report starts with how many were read and the ids that disagreed. `codingame` checks that every answer is used, the winner, that every command is read, and per ply the commands carried out and refused against CodinGame's summaries.

### Reports (`codingame-report`)

- **Profiles**, per player (top 10 or any name): games and results against us by seat; key metrics (medians) at game turns 5, 10, 15, 20 and 30 and means by phase, beside ours; when each event first happens; how its wins come; its openings and how often each won. Events and openings count commands carried out, not refused ones.
- **Weaknesses**: in our losses, the decisive moments against us by phase and opponent, the first turn from which a metric stays behind to the end, and the largest gaps. The same share in our wins is the control: a metric as often below in wins does not decide games.
- **What separates wins from losses**: per metric and turn, the AUC of our wins against our losses (0.5 is no difference; a turn needs 5 values per side), ranked by mean AUC at the compared turns, with the first turn it stays at 0.7 or more ("separate for good"). Also for top players against us.
- **Spending**: mean gold per own turn by category and phase, and the share left unspent.
- **Economy or fighting** (`economy_*.csv`, `economy-SET-*.svg`, part of `signals.md`): the two explanations side by side, without interpretation:
  - *exchange*: value of enemy units removed less own lost. In Ice and Fire, units taken by a move or training, and units cut off from their HQ by the other side's play, count as kills; a debt wipe-out is a loss, not a kill;
  - *efficiency*: cells taken and value killed per gold;
  - *investment mix* (economy, army, defence), *upkeep burden* (share of gross income);
  - *tempo*: first contact and the turns to the first decisive moment;
  - *value of a lead*: wins from each lead size on material and income.
- **Curves** (static SVG, no dependency): each key metric's median by turn with the middle half shaded, and each event's share of games, for us against the top players and our wins against losses. Blue is the first group, orange the second.
- **Data**: the folder of `--out` holds one CSV per kind of table, the turn-by-turn data of every metric and event, the charts, a `README.md` naming the columns, and `signals.md`, the strongest findings picked by code. `--json FILE` also writes the numbers as JSON.
- **Versions** (`profile_versions.csv`, `versions.csv`; [ADR 0057](adr/0057-daily-collection-of-codingame-games.md), decision 3): `--release NAME` keeps only our games of that release; a player with several agent ids is listed by version; `versions.csv` flags each day a top player's agent id changes.
- **Seats** (`--our-seat 0|1`, also on `codingame-moments`): the seats do not start alike (in Ice and Fire the second player has one more cell, and test games always make us first), so compare within one seat ([the report of 2026-11-11](../games/ice-and-fire/research/codingame/2026-11-11-v014-against-the-top-10.md), which corrects the first one on this).

### Judge comparison (`codingame-judge`)

At each ply of a top player, the position as our bot reads it goes to the judge: the current release built for analysis (the plan bot with `--features analysis`), with a fixed number of tries so runs repeat.

- The bank block carries the move played (a `played` line). The plan bot's `judge` mode chooses its own plan and scores the given one as the search scores a candidate: accepted commands applied, the opponent's replies searched, the worst evaluation taken. The opening is treated as over.
- Output folder: `judgements.csv` (a row a ply), `summary.csv` (agreement: same move, same first command or different; score gap by player and phase), `largest-gaps.md` (the 20 plies with the largest gap, with boards), `README.md`. The largest gaps point at moves our evaluation underrates.
- A position is decided when either score is a forced result (Ice and Fire: a quarter of `WIN`, which separates a lethal plan and the `WIN / 2` HQ penalty, which the evaluation counted up to v056, from board evaluations). Decided plies are counted apart and left out of the gap statistics. On a lethal position the played plan is scored by its end state; those plies are left out anyway.
- `--bank FILE` (instead of `--judge BIN --out DIR`) only writes the blocks, `--limit` still applying, and runs no bot: real plies for other analysis modes of the plan bot (such as `types`).

### Decisive moments (`codingame-moments`)

For each of our losses, the first moment against us of the game's decisive kinds, with the boards before and after, our exposure after each of our last 3 own plies before it, both sides' key metrics and the moment's text.

- The summary counts kinds and their median turn for the focus players and the others, and losses with none.
- **Matched control** (is high exposure special to losses?): for each kind, the median exposure and the share of losses at or above each threshold, beside the same numbers in our wins that reached the turn of each such moment, pooled; split into focus players and others.
- With `--out DIR`: `moments.csv`, `summary.csv`, `examples.md` (up to `--examples K`, 3 by default, losses per focus player) and `README.md`. It proposes no defence move (a question for the judge).

### The report

One Markdown file a batch, `games/<game>/research/codingame/<date>-<name>.md`, with its data folder `<date>-<name>/` beside it: text written by the session from the charts, CSV and signals, then what we could copy. The judge comparison and decisive moments write their own folders (`<date>-<name>-judge/`, `<date>-<name>-decisive-moments/`), which the report refers to. Numbers come from code; the reading of them is the session's.

## The owner's answers (2026-11-06)

- Other players' logs: the branch stores them in full, as the API gives them ("Store full logs"); CodinGame shows the same games to anyone as replays. Its terms on republishing logs were not checked.
- Games between top players: no API call lists them, and a test game always plays our code. `fetch-ids` stays for any id that turns up; the analysis rests on our ranking games and test-game batches.

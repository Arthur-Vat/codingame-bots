---
name: deliver-release
description: Finishes a release after its pull request is merged - checks the GitHub release, submits it to CodinGame through the API on the owner's approval (or hands him the file), and records its CodinGame rank. Use right after an accepted candidate is merged, and when a submission's ranking ends or the owner reports a rank.
---

# Deliver a release

## After the merge

1. The Release workflow tags the version (`<game>-vNNN`) and publishes a GitHub release with the paste-ready file. Check its run succeeded (skill `github-api`); the nightly league (or, for a game without one, the league of the release's pull request) rates it; the new release's rating is on the branch `league-results` the morning after, and in `main` with the weekly pull request.
2. Tell the owner, in one message: the version, its SPRT result, the link to its GitHub release, and ask (skill `ask-decision`) whether to submit it to CodinGame through the API ([ADR 0047](../../../docs/adr/0047-codingame-api.md)). Submit only on his approval of that release in the conversation; if he would rather paste it himself, the delivery is done once he has the file.

## Submitting

When the session starts the device flow, write the approval link (`verification_uri_complete`) and the code (`user_code`) in the chat message itself, in plain text, every time: the owner does not see tool output, so a link shown only there never reaches him (the owner, 2026-11-20). Write them again if he asks, and say how long the code stays valid (`expires_in`, 15 minutes so far). Never show the `device_code` or the token.

With the CodinGame Agent Skill (`docs/CODINGAME.md`, section "API"; the owner approves the device flow if the session has no token):

1. A few test games against the league's boss first, to check that the release compiles and answers in time on CodinGame.
2. `scripts/submit-release.sh submit <game> games/<game>/releases/<release>.rs`: a dry run, which says what would be sent and which submission it would replace (tell the owner if that one's ranking is still in progress). Once he has approved that release, run it again with `--submit`, and commit the line it adds to `codingame-submissions.txt`.
3. `scripts/submit-release.sh follow <game> --write` in the background until the ranking ends (`--entry` when it cannot tell the entry): the normal way to record a rank, since games keep coming after the ranking ends; it also regenerates the tables. Never ask the owner for a rank.
4. Once the ranking has ended, and before any other submission, fetch the submission's games (skill `collect-games`, "After a submission"): nothing else does it ([ADR 0077](../../../docs/adr/0077-codingame-games-collected-by-hand.md)).

The script's header comment says the rest (what it refuses, what it retries, how to resume).

## A probe (ADR 0060)

An experiment's bot that is not a release, submitted on the owner's approval of that probe: freeze its minified bundle at `games/<game>/probes/<game>-eNNN-<variant>.rs` in the experiment's pull request (committed, never changed afterwards), and submit that file as above, with `scripts/submit-release.sh`. Once its ranking ends, its rank is recorded (`follow <game> --write`); record it and its games' reading (`--release <name>`) in the experiment's journal entry; if it ranks lower than the release it replaced, submit that release's file again.

## Recording a rank

When a submission's ranking ends, or when the owner reports a rank of his own accord. A change of records only (a rank, a promotion) gets no pull request of its own: the next experiment's pull request carries it (the owner, 2026-12-23). There:
- the entry's `cg_rank`: what `follow --write` wrote, or, when no `follow` saw the ranking end, `scripts/submit-release.sh record <game> --write`, whose value says when it was read (`--pasted` when the owner pasted the file himself; `--entry` and `--append` when it asks: the latest ranking comes first);
- the tables: `--write` runs `scripts/results-tables.sh --write`; after a `cg_rank` edited by hand, run it yourself;
- the roadmap's "Ongoing" row when the league or a milestone changes.

Never guess a rank or a league: record what `/progress` says, and if the owner's report is unclear, ask.

## The release's check (A Code of Ice and Fire)

Once the collection holds the release's games (its ranking games, about 160, under the release's name; skill `collect-games`), run `codingame-surprise` on them, judged by the release's own search, and add its row to `games/ice-and-fire/research/codingame/surprise-by-release.md`, in the next experiment's pull request:

```sh
W="$(mktemp -d)"; DATA="$W/data"; SRC="$W/src"; OUT="$W/out"
git fetch --depth=1 origin claude/codingame-games && git worktree add "$DATA" FETCH_HEAD
git worktree add "$SRC" ice-and-fire-vNNN   # the release's tag: its own search judges
(cd "$SRC" && cargo build --release -p ice-and-fire-bot-plan --features analysis)
cargo build --release -p ice-and-fire-review
target/release/ice-and-fire-review codingame-surprise --data "$DATA/ice-and-fire" --me Tarleya \
  --judge "$SRC/target/release/ice-and-fire-bot-plan" --release ice-and-fire-vNNN --jobs 4 --out "$OUT"
git worktree remove --force "$DATA"; git worktree remove --force "$SRC"
```

The bot's mode `surprise` came after `ice-and-fire-v026`, so the tags up to v026 cannot judge: the table's first rows were judged by main's build while its search was v026's.

The row is the table of the section "The release's check" in `$OUT/README.md`; add the data branch's commit and the judge. It takes about a minute. Tell the owner the row beside the previous release's (large misses, foreseen large removals, HQ threats not foreseen): a rise is a finding to report, not a reason to withdraw a release that passed its SPRT.

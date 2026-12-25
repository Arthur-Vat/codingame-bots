# Training the bot's networks

How to make a network for the plan bot: play games, fit, pack, compare. What each network was fitted on, and what was learned, is in the [journal](../journal/README.md) (E218 to E222).

## The steps

1. **Playouts.** The bot plays both sides on random maps. From turns 1 to 16 a search draws positions it looks at, each is played out, and the positions of its next 12 turns are written with their search's score and the game's winner. The mode is `playouts` of the plan bot's analysis build ([source](../bots/plan/src/search/playouts.rs)).
2. **Fit.** `ice-and-fire-trainer fit` ([trainer](../trainer/)) learns the score and the winner, or, with `--teach`, the mean of earlier networks. It keeps one search in 25 aside, with all its starts, and prints the error on those. The error follows the number of positions seen, not the number of steps.
3. **Pack.** `ice-and-fire-trainer pack` rounds the networks, packs them into characters and writes the bot's `src/net/weights.rs`.
4. **Compare in games,** with a screening ([workflow](../../../docs/WORKFLOW.md)). The error only sorts out bad fits: differences of 0.001 say nothing of the games ([E222](../journal/E222-own-games.md)).

## On GitHub

Steps 1 and 2 are studies of the workflow [`study.yml`](../../../.github/workflows/study.yml), whose arguments are in the header of [`scripts/study.sh`](../../../scripts/study.sh). `ref` is the branch that holds the bot, or the batch.

```sh
W=repos/Arthur-Vat/codingame-bots/actions/workflows/study.yml/dispatches
gh api -X POST $W -f ref=main -f 'inputs[study]=playouts' -f 'inputs[ref]=main' \
  -f 'inputs[args]=--seed 7 --minutes 18' -f 'inputs[shards]=24' -f 'inputs[machines]=8'
gh api -X POST $W -f ref=main -f 'inputs[study]=fit' -f 'inputs[ref]=claude/my-branch' \
  -f 'inputs[args]=--batch games/ice-and-fire/trainer/batches/my-batch.txt' -f 'inputs[shards]=2'
```

- A batch holds one training a line: `runs=ID,ID --units 128 --seed 1 --teach RUN/0,RUN/2`. `runs` are playouts; `RUN/K` is the network of line K of an earlier fit.
- Keep a batch whose networks are used: it says how they were made.
- Networks are committed by the study to `claude/study/<run>`. Positions stay 30 days as artifacts of their run.
- A full training (110,000 steps of 4,096 positions, 64 units) took 61 minutes on one of GitHub's machines, and would take about 26 at the pace of a faster one.
- **Take a new seed for each run of playouts,** or it plays the same games again.

## Here

```sh
cargo build --release -p ice-and-fire-bot-plan --features analysis
target/release/ice-and-fire-bot-plan playouts --out target/p/a.bin --seed 1 --minutes 1
RUSTFLAGS="-C target-cpu=native" cargo run --release -p ice-and-fire-trainer -- \
  fit --data target/p --out target/a.net --steps 2000
target/release/ice-and-fire-trainer pack --data target/p --source "E222, run ID" \
  --out games/ice-and-fire/bots/plan/src/net/weights.rs wide.net a.net b.net
```

`pack` takes the networks in the order in which the bot reads them: the one of 128 units first.

## When the network's inputs change

`planes` and `globals` of the bot's `src/net.rs` have their twins in [`inputs.rs`](../trainer/src/inputs.rs), and what a record holds is in [`record.rs`](../trainer/src/record.rs). A test of the plan bot (`the_training_reads_what_the_network_reads`) fails when they differ. Older positions and networks cannot be read once the shape changes.

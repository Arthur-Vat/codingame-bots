# Training the bot's networks

How to make a network for the plan bot: play games, fit, pack, compare. What each network was fitted on, and what was learned, is in the [journal](../journal/README.md) (E218 to E229).

## The steps

1. **Playouts.** The bot plays both sides on random maps. From turns 1 to 16 a search draws positions it looks at, each is played out, and the positions of its next 12 turns are written with their search's score and the game's winner. With `--starts FILE.bank.gz --share N`, N games in a hundred start from positions of that file, such as CodinGame's. The mode is `playouts` of the plan bot's analysis build ([source](../bots/plan/src/search/playouts.rs)).
2. **Fit.** `ice-and-fire-trainer fit` ([trainer](../trainer/)) learns the score and the winner; with `--teach` and `--beside 3`, the mean of earlier networks and the winner, which played best (E223); with `--teach` alone, that mean only. It keeps one search in 25 aside, with all its starts, and prints the error on those. The error follows the number of positions seen, not the number of steps.
3. **Pack.** `ice-and-fire-trainer pack` leaves out the units that change least, rounds the weights, packs them into characters and writes the bot's `src/net/weights.rs`.
4. **Compare in games,** with a screening ([workflow](../../../docs/WORKFLOW.md)). The error only sorts out bad fits: differences of 0.001 say nothing of the games ([E222](../journal/E222-own-games.md)).

## What a training reports

Five lines of progress: the losses on the games kept aside, and how much of a step's gradient is noise (the batch where that is half is near the best one: a larger one wastes work). Then a table by phase, which `ice-and-fire-trainer judge --data DIR a.net b.net:no-cuts` also makes for several networks, beside the searches' own scores and, with `--learnt`, on the games learnt from:

- **Loss**: the cross-entropy of the winner, 0.693 for a coin's toss; "doubt lifted" is the share of that which is gone.
- **Own entropy**: the loss to expect if the win chances were exact. A loss well above it means too sure; the slope is what the log odds should be multiplied by, and "loss if rescaled" what is then left.
- **Calibration error**: the mean gap between the chances said and the games won, by groups. **Brier**, **winner right** and **ranking** (how often a won game has better odds than a lost one) are the usual ones.
- **Close positions in the right order**: the same ranking among positions of one turn, in games that began with the same search.
- **Units**: those of the first layer that vary, only switch, or never work.

- **Threatened**, in the lines of progress: the loss on the positions where the other side could take our HQ if we passed. They are learnt from the winner alone, neither from scores nor from teachers, since bots before [E228](../journal/E228-the-turn-and-the-freezes.md) misjudged them.

None of them says which of two close networks plays better: only games do.

## On GitHub

Steps 1 and 2 are studies of the workflow [`study.yml`](../../../.github/workflows/study.yml), whose arguments are in the header of [`scripts/study.sh`](../../../scripts/study.sh). `ref` is the branch that holds the bot, or the batch.

```sh
W=repos/Arthur-Vat/codingame-bots/actions/workflows/study.yml/dispatches
gh api -X POST $W -f ref=main -f 'inputs[study]=playouts' -f 'inputs[ref]=main' \
  -f 'inputs[args]=--seed 7 --minutes 18' -f 'inputs[shards]=24' -f 'inputs[machines]=8'
gh api -X POST $W -f ref=main -f 'inputs[study]=fit' -f 'inputs[ref]=claude/my-branch' \
  -f 'inputs[args]=--batch games/ice-and-fire/trainer/batches/my-batch.txt' -f 'inputs[shards]=2'
```

- A batch holds one training a line: `runs=ID,ID --units 256 --seed 1 --decay 0.01 --beside 3 --teach RUN/0,RUN/2`. `runs` are playouts; `RUN/K` is the network of line K of an earlier fit. `--init RUN/K` goes on from that network.
- A large network needs a strong decay and a full training: 512 units with `--decay 0.03` or `0.1` judge better than any mean of smaller ones, and no better than 256 units when trained in short or without that decay (E223).
- `--parts N --at K` reads one part in N of each run, from the Kth: more runs in the same memory, and other positions for each network of a batch.
- `--threats RUN[,RUN...]` learns the threatened positions from those runs alone: in older games both sides played them badly, so their results promise too much. Networks taught by them said 36.5% where 32.7% were won ([E228](../journal/E228-the-turn-and-the-freezes.md)).
- `--both true` makes the network see the position from both sides with the same weights: 256 units then judge as well as 512 of one side, for half the weights ([E224](../journal/E224-what-the-search-asks.md)).
- To try an idea on 256 units, `--steps 27500` is enough: taught by good networks, it reaches in 22 minutes the error of a full training without such teachers.
- Keep a batch whose networks are used: it says how they were made.
- Networks are committed by the study to `claude/study/<run>`. Positions stay 30 days as artifacts of their run.
- A full training (110,000 steps of 4,096 positions, 256 units) takes 46 to 83 minutes on one of GitHub's machines, by the machine, and 78 to 127 with 512 units.
- **Take a new seed for each run of playouts,** or it plays the same games again.

## Here

```sh
cargo build --release -p ice-and-fire-bot-plan --features analysis
target/release/ice-and-fire-bot-plan playouts --out target/p/a.bin --seed 1 --minutes 1
RUSTFLAGS="-C target-cpu=native" cargo run --release -p ice-and-fire-trainer -- \
  fit --data target/p --out target/a.net --steps 2000
target/release/ice-and-fire-trainer pack --data target/p --source "E223, run ID" \
  --out games/ice-and-fire/bots/plan/src/net/weights.rs a.net:0.002:256 b.net:0.004:88
```

Each network of `pack` is `FILE:STEP:PAIRS`: the size of the rounding's steps, and the pairs of units kept, whose weights take over those of the pairs left out; `:no-cuts` after them for a network trained with `--no-cuts`. It prints how many points off this leaves the network: 3 to 6 are fine. A network trained with a strong decay has small weights and needs the finer step.

The bot reads two networks in that order: the large one has `WIDE` pairs, the small one `HIDDEN`, constants of its `src/net.rs` to set by hand. `VIEWS` says from how many sides each sees the position (2 for one trained with `--both true`), and `KEPT` how many of the second layer's 16 pairs its output is read from: 12 lose nothing with a strong decay, to be checked for a new network. It asks the small one first, then the large one when the score is not clear.

## When the network's inputs change

`digits` and `on` of the bot's `src/net/cells.rs`, and `globals` of its `src/net.rs`, have their twins in [`inputs.rs`](../trainer/src/inputs.rs), and what a record holds is in [`record.rs`](../trainer/src/record.rs). A test of the plan bot (`the_training_reads_what_the_network_reads`) fails when they differ. Older positions and networks cannot be read once the shape changes.

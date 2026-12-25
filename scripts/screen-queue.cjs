// One runner's part of a fixed-size run (ADR 0073; scripts/screen.sh and
// .github/workflows/screen.yml): claims blocks of pairs, one after the other,
// and has the arena play them, until every block of every variant is claimed.
// scripts/lib/pair-queue.cjs says how blocks are claimed and played.
//
// A claim is the artifact screen-claim-ATTEMPT-VARIANT-BLOCK-RUNNER (numbers,
// from the plan). `nextBlock` says which block a runner asks for. A runner
// starts with variant RUNNER modulo the number of variants, so that they share
// the runners evenly, and then helps with the variant that has the most pairs
// left. The results are RESULTS/VARIANT-RUNNER.jsonl and .txt, kept only when
// the arena ended well: the summary reports the pairs that are missing, and
// counts one copy of a block that two runners played.
//
// In a run that grows (`runners` auto), runner 100*k is the scout of wave k: it
// is given STINT_SECONDS. It claims the smallest free block each time, so that
// it ends soon after its time, stops claiming that long after it began, finishes
// what it holds, and writes `left=N` to GITHUB_OUTPUT: the pairs no runner had
// claimed then.
//
// The other runners of such a run are given CLAIM_SECONDS: they claim as usual,
// stop claiming that long after they began to play, and finish what they hold,
// so that the job ends, and keeps its games, before GitHub cancels it.
//
// A claim that GitHub does not answer after the client's own retries ends this
// runner's claims: it finishes what it holds and then fails, while the others
// go on. So does an arena that finishes no game for HUNG_SECONDS (900).
//
//   node scripts/screen-queue.cjs
// Environment: VARIANTS and BLOCKS (the plan's JSON), BASELINE_NAME, RUNNER,
// RUN_ATTEMPT, SCREEN_WORK (target/screen, as screen.sh lays it out),
// ARTIFACT_LIB (or DRY_DIR), and optionally STINT_SECONDS (none), CLAIM_SECONDS
// (none), POLL_MS (200) and SETTLE_MS (500).
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { openStore, Claims, playBlocks, guarded, main } = require('./lib/pair-queue.cjs');

// The block that the runner of rank `rank` asks for among the numbers `free`,
// in order (so the largest first). The largest must not wait: a runner that
// took it at the very end would play it alone while the others stand idle. But
// runners that all ask for it get in each other's way. So each asks, by its
// rank, for one of those at least 3/4 as large as the largest: several at any
// time, and only the largest once the others have shrunk. (With all the free
// blocks to choose from, 16 runners were idle 16% of run 51447474897.)
function nextBlock(free, blocks, rank) {
  const near = free.filter((block) => blocks[block][1] >= 0.75 * blocks[free[0]][1]);
  return near[rank % near.length];
}

async function run(env = process.env) {
  const work = path.resolve(env.SCREEN_WORK || 'target/screen');
  const results = path.join(work, 'results');
  const variants = JSON.parse(env.VARIANTS).map((variant) => variant.variant);
  const blocks = JSON.parse(env.BLOCKS);
  const runner = Number(env.RUNNER);
  const rank = Math.floor(runner / variants.length);
  const stint = Number(env.STINT_SECONDS || 0);
  const seconds = stint || Number(env.CLAIM_SECONDS || 0);
  const deadline = seconds > 0 ? Date.now() + seconds * 1000 : Infinity;
  const options = fs.readFileSync(path.join(work, 'options'), 'utf8').trim().split(/\s+/);
  const claims = new Claims({
    store: openStore(env),
    prefix: `screen-claim-${env.RUN_ATTEMPT}-`,
    groups: variants.map((_, index) => `${index}-`),
    blocks,
    runner,
    dir: path.join(work, 'claim'),
    settle: env.SETTLE_MS,
    // The blocks are in order of size: the last free one is the smallest.
    choose: (free) => (stint > 0 ? free[free.length - 1] : nextBlock(free, blocks, rank)),
  });
  const bot = (name) => ['--bot', `${name}=${path.join(work, 'bin', name)}`];
  fs.mkdirSync(results, { recursive: true });

  let failure = null;
  let pairs = 0;
  const claim = async (variant) => {
    if (Date.now() >= deadline) return null;
    try {
      const block = await claims.claim(variant);
      if (block === null) return null;
      pairs += blocks[block][1];
      return blocks[block];
    } catch (error) {
      failure = new Error(`no more claims: ${error.message}`);
      console.log(`Runner ${runner}: ${failure.message}`);
      return null;
    }
  };

  // Plays blocks of one variant until none is free, starting with `first`.
  const play = async (variant, first) => {
    const name = variants[variant];
    const out = path.join(results, `${name}-${runner}.jsonl`);
    const report = path.join(results, `${name}-${runner}.txt`);
    let status;
    try {
      status = await playBlocks({
        arena: path.join(work, 'bin', 'arena'),
        args: ['match', ...options, ...bot(name), ...bot(env.BASELINE_NAME), '--pairs-from-stdin', '--out', `${out}.part`],
        out: `${out}.part`,
        report,
        first,
        next: () => claim(variant),
        poll: Number(env.POLL_MS ?? 200),
        hung: Number(env.HUNG_SECONDS ?? 900) * 1000,
      });
      // Status 1 is a failed check of the arena's; 2 or more could not play.
      if (status !== 0 && status !== 1) throw new Error(`the arena could not play ${name} (status ${status})`);
    } catch (error) {
      fs.rmSync(`${out}.part`, { force: true });
      fs.rmSync(report, { force: true });
      throw error;
    }
    fs.renameSync(`${out}.part`, out);
    process.stdout.write(fs.readFileSync(report, 'utf8'));
    console.log(`Runner ${runner}: played ${pairs} pairs of ${name}.`);
  };

  const pairsLeft = () => variants.map((_, index) => claims.pairsLeft(index));
  let variant = runner % variants.length;
  while (!failure && Date.now() < deadline) {
    pairs = 0;
    const block = await claim(variant);
    if (block) await play(variant, block);
    if (failure) break;
    const left = pairsLeft();
    variant = left.indexOf(Math.max(...left));
    if (left[variant] === 0) break;
  }
  if (failure) throw failure;
  if (stint > 0) {
    await claims.refresh();
    const free = pairsLeft().reduce((sum, pairs) => sum + pairs, 0);
    if (env.GITHUB_OUTPUT) fs.appendFileSync(env.GITHUB_OUTPUT, `left=${free}\n`);
    console.log(`Runner ${runner}: stops claiming, ${free} pairs are free.`);
  } else if (Date.now() >= deadline) {
    console.log(`Runner ${runner}: its time to claim is over.`);
  } else {
    console.log(`Runner ${runner}: every block is taken.`);
  }
}

module.exports = guarded(run);
module.exports.nextBlock = nextBlock;

if (require.main === module) main(module.exports);

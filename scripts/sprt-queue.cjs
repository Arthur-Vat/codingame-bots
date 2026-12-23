// An SPRT played over runners (ADR 0074; scripts/sprt-blocks.sh and
// .github/workflows/sprt-parallel.yml): `play` is one runner's part,
// `coordinate` the coordinator's. scripts/lib/pair-queue.cjs says how blocks
// are claimed and played.
//
// The pairs of the test are numbered from 0 and cut into blocks of BLOCK_PAIRS
// consecutive pairs. A runner claims one of the lowest free blocks when it is
// about to run out of games, and hands each block in as soon as its games are
// played. The coordinator counts only the unbroken run of blocks from block 0,
// in the order of their numbers: a block that is finished early waits for
// those before it, so neither a game's length nor its result decides whether
// the game counts. It checks the bounds after every CHECK_PAIRS pairs, and a
// verdict stops the runners.
//
// Artifacts, each named after the game and the run's attempt:
//   sprt-claim-GAME-ATTEMPT-BLOCK-RUNNER      a claim (1 day)
//   sprt-games-GAME-ATTEMPT-BLOCK-RUNNER-TRY  the games of a block, BLOCK.jsonl,
//                                             and calibration.txt (1 day)
//   sprt-verdict-GAME-ATTEMPT-TRY             the result (5 days)
// When two runners played a block, the copy of the one whose claim comes first
// counts. It is known before either of them has played, so no result is
// looked at.
//
// A runner fails when it can claim or hand in no more, or when its arena
// finishes no game for HUNG_SECONDS (900). A block that it claimed is then
// missing for good: the coordinator ends the test with an error, not a
// verdict, when the block it waits for has not come for STALL_SECONDS (900),
// or when no runner has claimed a block for START_SECONDS (3600: they may wait
// for a machine).
//
//   node scripts/sprt-queue.cjs play|coordinate
// Environment: GAME, RUN_ATTEMPT, BLOCKS (how many), BLOCK_PAIRS, SPRT_WORK
// (target/sprt-parallel, as sprt-blocks.sh lays it out) and ARTIFACT_LIB (or
// DRY_DIR). For `play`, RUNNER, CANDIDATE_NAME, BASELINE_NAME, and optionally
// RECORDS_DIR, RECORDS_SAMPLE (10), POLL_MS (200), SETTLE_MS (500) and
// LOOK_SECONDS (10, how often it looks for the verdict). For `coordinate`, CHECK_PAIRS, CANDIDATE,
// BASELINE, SPRT_RESULT (target/sprt-result) and optionally POLL_SECONDS (10).
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { openStore, FullList, Claims, before, playBlocks, withoutTokens, sleep, guarded, main } = require('./lib/pair-queue.cjs');

// A runner asks for one of this many lowest free blocks, at random: the lowest
// ones are waited for, but runners that all ask for the same get in each
// other's way.
const NEAR = 2;

const seconds = (value, fallback) => Number(value ?? fallback) * 1000;

function names(env) {
  const run = `${env.GAME}-${env.RUN_ATTEMPT}`;
  return { claim: `sprt-claim-${run}-`, games: `sprt-games-${run}-`, verdict: `sprt-verdict-${run}-` };
}

// Hands files in as an artifact, in 3 tries. Each has a name of its own, PREFIX
// and its number: an artifact that was created but not finished may refuse the
// same name again.
async function handIn(env, store, prefix, dir, files, days) {
  for (let attempt = 1; ; attempt++) {
    try {
      await store.put(`${prefix}${attempt}`, dir, files, days);
      return;
    } catch (error) {
      console.log(`${prefix}${attempt} could not be handed in (try ${attempt} of 3): ${error.message}`);
      if (attempt === 3) throw error;
      await sleep(seconds(env.RETRY_SECONDS, 5) * attempt);
    }
  }
}

async function play(env = process.env) {
  const work = path.resolve(env.SPRT_WORK || 'target/sprt-parallel');
  const runner = Number(env.RUNNER);
  const size = Number(env.BLOCK_PAIRS);
  const name = names(env);
  const store = openStore(env);
  const options = fs.readFileSync(path.join(work, 'options'), 'utf8').trim().split(/\s+/);

  let verdict = false;
  let looked = 0;
  let first = true;
  const claims = new Claims({
    store,
    prefix: name.claim,
    groups: [''],
    blocks: Array.from({ length: Number(env.BLOCKS) }, (_, block) => [block * size, size]),
    runner,
    dir: path.join(work, 'claim'),
    settle: env.SETTLE_MS,
    choose: (free) => {
      const choice = first ? Math.min(runner, free.length - 1) : Math.floor(Math.random() * Math.min(NEAR, free.length));
      first = false;
      return free[choice];
    },
    seen: (artifacts) => {
      looked = Date.now();
      verdict ||= artifacts.some((artifact) => artifact.name.startsWith(name.verdict));
    },
  });

  // No more claims: the runner finishes what it holds. A lost block: it stops.
  let failure = null;
  let lost = null;
  const claim = async () => {
    try {
      const block = await claims.claim(0);
      return block === null ? null : claims.blocks[block];
    } catch (error) {
      failure ??= new Error(`no more claims: ${error.message}`);
      console.log(`Runner ${runner}: ${failure.message}`);
      return null;
    }
  };

  const handInBlock = async (block, lines) => {
    const dir = path.join(work, 'handed-in', String(block));
    fs.mkdirSync(dir, { recursive: true });
    const files = [path.join(dir, `${block}.jsonl`), path.join(dir, 'calibration.txt')];
    fs.writeFileSync(files[0], `${lines.join('\n')}\n`);
    fs.copyFileSync(path.join(work, 'calibration.txt'), files[1]);
    await handIn(env, store, `${name.games}${block}-${runner}-`, dir, files, 1);
  };
  const playing = new Map();
  const uploads = [];
  let games = 0;
  const onGames = (lines) => {
    for (const line of lines) {
      const block = Math.floor(JSON.parse(line).pair / size);
      const played = playing.get(block) ?? [];
      played.push(line);
      playing.set(block, played);
      games++;
      if (played.length === 2 * size) {
        playing.delete(block);
        uploads.push(handInBlock(block, played).catch((error) => (lost ??= new Error(`block ${block} is lost: ${error.message}`))));
      }
    }
  };

  const bot = (label) => ['--bot', `${label}=${path.join(work, 'bin', label)}`];
  const records = env.RECORDS_DIR
    ? ['--records', path.join(env.RECORDS_DIR, `${env.CANDIDATE_NAME}-sprt`), '--records-sample', env.RECORDS_SAMPLE || '10']
    : [];
  const out = path.join(work, 'games.jsonl');
  const block = await claim();
  const look = seconds(env.LOOK_SECONDS, 10);
  const watch = setInterval(() => {
    if (Date.now() - looked < look) return;
    looked = Date.now();
    // No answer is no verdict: the next look tries again.
    claims.refresh().catch(() => {});
  }, Math.min(look, 1000));
  try {
    if (block && !verdict) {
      const status = await playBlocks({
        arena: path.join(work, 'bin', 'arena'),
        args: ['match', ...options, ...records, ...bot(env.CANDIDATE_NAME), ...bot(env.BASELINE_NAME), '--pairs-from-stdin', '--out', out],
        out,
        report: path.join(work, 'report.txt'),
        first: block,
        next: claim,
        onGames,
        stopped: () => verdict || lost !== null,
        poll: Number(env.POLL_MS ?? 200),
        hung: seconds(env.HUNG_SECONDS, 900),
      });
      if (status !== 0 && status !== null) throw new Error(`the arena could not play the test (status ${status})`);
      await Promise.all(uploads);
    }
  } finally {
    clearInterval(watch);
  }
  console.log(`Runner ${runner}: played ${games / 2} pairs${verdict ? ', and the verdict is in' : ''}.`);
  if (!verdict && (lost || failure)) throw lost || failure;
}

async function coordinate(env = process.env) {
  const work = path.resolve(env.SPRT_WORK || 'target/sprt-parallel');
  const result = path.resolve(env.SPRT_RESULT || 'target/sprt-result');
  const name = names(env);
  const store = openStore(env);
  // sprt-blocks.sh holds the test itself: `check` ends with status 0 when the
  // blocks give a verdict, which it has written, and 4 when they do not yet.
  const script = (mode, ...args) =>
    spawnSync(path.join(__dirname, 'sprt-blocks.sh'), [mode, env.GAME, env.CANDIDATE, env.BASELINE, ...args.map(String)], {
      env: withoutTokens(env),
      stdio: 'inherit',
    }).status;
  const written = () => fs.existsSync(path.join(result, 'status'));

  // A failed smoke test has written the result already.
  if (!written()) {
    let counted = 0;
    try {
      if (!fs.existsSync(path.join(work, 'smoke-status'))) throw new Error('the smoke test could not run');
      await count(env, store, name, work, (blocks) => {
        counted = blocks;
        const status = script('check', blocks);
        if (status !== 0 && status !== 4) throw new Error(`the check of ${blocks} blocks failed (status ${status})`);
        return status === 0;
      });
    } catch (error) {
      console.log(`error: ${error.message}`);
      script('fail', counted, error.message);
    }
  }
  if (!written()) throw new Error('no result could be written');
  const files = fs.readdirSync(result).map((file) => path.join(result, file));
  await handIn(env, store, name.verdict, result, files, 5);
}

// Downloads the blocks as they are handed in, into WORK/blocks/BLOCK.jsonl, and
// calls `check` with the length of their unbroken run each time it holds more
// whole rounds of CHECK_PAIRS pairs, until `check` says that the test is over.
async function count(env, store, name, work, check) {
  const round = Number(env.CHECK_PAIRS) / Number(env.BLOCK_PAIRS);
  const poll = seconds(env.POLL_SECONDS, 10);
  const blocks = path.join(work, 'blocks');
  const calibrations = path.join(work, 'calibrations');
  for (const dir of [blocks, calibrations]) fs.mkdirSync(dir, { recursive: true });
  const file = (block) => path.join(blocks, `${block}.jsonl`);

  const fetch = async (artifact, block, runner) => {
    const dir = path.join(work, 'fetched', artifact.name);
    fs.rmSync(dir, { recursive: true, force: true });
    await store.get(artifact, dir);
    fs.copyFileSync(path.join(dir, 'calibration.txt'), path.join(calibrations, `${runner}.txt`));
    fs.renameSync(path.join(dir, `${block}.jsonl`), file(block));
  };

  let run = 0;
  let checked = 0;
  let progress = Date.now();
  let claimed = false;
  for (;;) {
    try {
      const artifacts = await store.list();
      const first = new Map();
      for (const { name: label, at } of artifacts) {
        const numbers = label.startsWith(name.claim) && /^(\d+)-(\d+)$/.exec(label.slice(name.claim.length));
        if (!numbers) continue;
        const claim = { runner: Number(numbers[2]), at };
        const other = first.get(numbers[1]);
        if (!other || before(claim, other)) first.set(numbers[1], claim);
      }
      if (first.size > 0 && !claimed) {
        claimed = true;
        progress = Date.now();
      }
      const wanted = new Map();
      for (const artifact of artifacts) {
        const numbers = artifact.name.startsWith(name.games) && /^(\d+)-(\d+)-\d+$/.exec(artifact.name.slice(name.games.length));
        if (!numbers || fs.existsSync(file(numbers[1]))) continue;
        if (first.get(numbers[1])?.runner === Number(numbers[2])) wanted.set(numbers[1], [artifact, Number(numbers[2])]);
      }
      const fetched = await Promise.allSettled([...wanted].map(([block, [artifact, runner]]) => fetch(artifact, block, runner)));
      for (const { reason } of fetched) if (reason) console.log(`A block could not be downloaded, next try in ${poll / 1000} s: ${reason.message}`);
    } catch (error) {
      if (error instanceof FullList) throw error;
      console.log(`The artifacts could not be listed, next try in ${poll / 1000} s: ${error.message}`);
    }
    const last = run;
    while (fs.existsSync(file(run))) run++;
    if (run > last) progress = Date.now();
    const whole = run - (run % round);
    if (whole > checked) {
      checked = whole;
      if (check(whole)) return;
    }
    if (Date.now() - progress > (claimed ? seconds(env.STALL_SECONDS, 900) : seconds(env.START_SECONDS, 3600))) {
      throw new Error(claimed ? `block ${run} never came: the runner that claimed it failed` : 'no runner claimed a block');
    }
    await sleep(poll);
  }
}

module.exports = { play: guarded(play), coordinate: guarded(coordinate) };

if (require.main === module) {
  const mode = module.exports[process.argv[2]];
  main(async () => {
    if (!mode) throw new Error('usage: node scripts/sprt-queue.cjs play|coordinate');
    await mode();
  });
}

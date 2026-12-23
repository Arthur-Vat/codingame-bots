// One runner's part of a fixed-size run (ADR 0073; scripts/screen.sh and
// .github/workflows/screen.yml): claims blocks of pairs, one after the other,
// and has the arena play them, until every block of every variant is claimed.
//
// A block is claimed by creating the artifact
// screen-claim-ATTEMPT-VARIANT-BLOCK-RUNNER (1 day), then listing the claims:
// when another runner's claim on the block was created before, this runner
// leaves it and takes another. That order is the same for every runner, so
// somebody always keeps the block. A claim shows about half a second after it
// is created, so two runners can still both keep a block (3% of the pairs of
// run 51449609147, with 16 runners): both play it, and the summary counts one
// of them. (An artifact's name is no lock:
// GitHub took two of the same name in the same second, run 51446025330.)
//
// The arena takes the pairs from its standard input (`match
// --pairs-from-stdin`) and writes a line per game; when fewer than 3 games a
// CPU are left of what it was given, the next block is claimed, so that it
// never waits for work between two blocks. `nextBlock` says which block a
// runner asks for. A runner starts
// with variant RUNNER modulo the number of variants, so that they share the
// runners evenly, and then helps with the variant that has the most pairs
// left. The results are RESULTS/VARIANT-RUNNER.jsonl and .txt, kept only when
// the arena ended well: the summary reports the pairs that are missing.
//
// A claim that GitHub does not answer after the client's own retries ends this
// runner's claims: it finishes what it holds and then fails, while the others
// go on. So does an arena that finishes no game for HUNG_SECONDS (900).
//
// The artifact client (@actions/artifact, installed by the workflow from
// scripts/sprt-upload's lock file into SCREEN_ARTIFACT_LIB) reads tokens that
// the runner gives to actions only: that is why the workflow runs this file
// through actions/github-script. Tokens are never printed.
//
// For tests, SCREEN_DRY_DIR is a folder where files stand for the claims, each
// showing SCREEN_DRY_DELAY ms (0) after it is created:
//   node scripts/screen-queue.cjs
// Environment: VARIANTS and BLOCKS (the plan's JSON), BASELINE_NAME, RUNNER,
// RUN_ATTEMPT, SCREEN_WORK (target/screen, as screen.sh lays it out), and
// optionally POLL_MS (200).
'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// Where the claims are: `list` gives the name and the creation time of those
// that show already, `make` adds one.
function artifactClaims(env) {
  const { DefaultArtifactClient } = require(env.SCREEN_ARTIFACT_LIB);
  const client = new DefaultArtifactClient();
  const dir = path.join(env.SCREEN_WORK || 'target/screen', 'claim');
  const file = path.join(dir, 'runner');
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(file, `${env.RUNNER}\n`);
  return {
    async list() {
      const { artifacts } = await client.listArtifacts();
      return artifacts.map(({ name, createdAt }) => ({ name, at: createdAt ? createdAt.getTime() : 0 }));
    },
    async make(name) {
      await client.uploadArtifact(name, [file], dir, { retentionDays: 1 });
    },
  };
}

function dryClaims(dir, delay) {
  return {
    async list() {
      const mute = path.join(dir, 'mute');
      if (fs.existsSync(mute) && fs.readdirSync(dir).some((name) => name.startsWith('screen-claim-'))) {
        fs.rmSync(mute);
        throw new Error('no list, for the test');
      }
      return fs
        .readdirSync(dir)
        .filter((name) => name.startsWith('screen-claim-'))
        .map((name) => ({ name, at: Number(fs.readFileSync(path.join(dir, name), 'utf8')) }));
    },
    async make(name) {
      if (fs.existsSync(path.join(dir, 'broken'))) throw new Error('no answer, for the test');
      const hidden = path.join(dir, `hidden-${name}`);
      fs.writeFileSync(hidden, String(Date.now()));
      await sleep(delay);
      fs.renameSync(hidden, path.join(dir, name));
    },
  };
}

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

// The blocks not claimed yet, as far as this runner knows.
class Queue {
  constructor(claims, prefix, variants, blocks, runner) {
    this.claims = claims;
    this.prefix = prefix;
    this.runner = runner;
    this.blocks = blocks;
    this.free = variants.map(() => new Set(blocks.keys()));
    this.rank = Math.floor(runner / variants.length);
  }

  pairsLeft(variant) {
    return [...this.free[variant]].reduce((sum, block) => sum + this.blocks[block][1], 0);
  }

  // Reads the claims that show, and returns them.
  async refresh() {
    const claims = [];
    for (const { name, at } of await this.claims.list()) {
      if (!name.startsWith(this.prefix)) continue;
      const [variant, block, runner] = name.slice(this.prefix.length).split('-').map(Number);
      claims.push({ variant, block, runner, at });
      this.free[variant]?.delete(block);
    }
    return claims;
  }

  // Claims a block of `variant` and returns it, or null when none is free.
  async claim(variant) {
    const free = this.free[variant];
    await this.refresh();
    while (free.size > 0) {
      const block = nextBlock([...free].sort((a, b) => a - b), this.blocks, this.rank);
      free.delete(block);
      await this.claims.make(`${this.prefix}${variant}-${block}-${this.runner}`);
      let claims;
      try {
        claims = await this.refresh();
      } catch (error) {
        // The others see this claim, so nobody else may play the block.
        console.log(`Runner ${this.runner}: keeps its block without having read the claims: ${error.message}`);
        return this.blocks[block];
      }
      const same = claims.filter((claim) => claim.variant === variant && claim.block === block);
      const mine = same.find((claim) => claim.runner === this.runner);
      const before = (claim) => claim.at < mine.at || (claim.at === mine.at && claim.runner < mine.runner);
      if (!mine || !same.some(before)) return this.blocks[block];
    }
    return null;
  }
}

// The environment for the arena and the bots, which come from the dispatched
// refs: without the tokens that the runner gives to actions.
function withoutTokens(env) {
  return Object.fromEntries(Object.entries(env).filter(([name]) => !/^(ACTIONS_|INPUT_|GITHUB_TOKEN$|GH_TOKEN$)/i.test(name)));
}

// Counts the lines of a file that grows.
class LineCounter {
  constructor(file) {
    this.file = file;
    this.offset = 0;
    this.lines = 0;
  }

  count() {
    if (!fs.existsSync(this.file)) return this.lines;
    const handle = fs.openSync(this.file, 'r');
    const buffer = Buffer.alloc(1 << 16);
    try {
      let read;
      while ((read = fs.readSync(handle, buffer, 0, buffer.length, this.offset)) > 0) {
        this.offset += read;
        for (let i = 0; i < read; i++) if (buffer[i] === 10) this.lines++;
      }
    } finally {
      fs.closeSync(handle);
    }
    return this.lines;
  }
}

async function run(env = process.env) {
  const work = path.resolve(env.SCREEN_WORK || 'target/screen');
  const results = path.join(work, 'results');
  const variants = JSON.parse(env.VARIANTS).map((variant) => variant.variant);
  const blocks = JSON.parse(env.BLOCKS);
  const runner = Number(env.RUNNER);
  const poll = Number(env.POLL_MS ?? 200);
  const hung = Number(env.HUNG_SECONDS ?? 900) * 1000;
  const low = 3 * os.cpus().length;
  const options = fs.readFileSync(path.join(work, 'options'), 'utf8').trim().split(/\s+/);
  const claims = env.SCREEN_DRY_DIR ? dryClaims(env.SCREEN_DRY_DIR, Number(env.SCREEN_DRY_DELAY ?? 0)) : artifactClaims(env);
  const queue = new Queue(claims, `screen-claim-${env.RUN_ATTEMPT}-`, variants, blocks, runner);
  const bot = (name) => ['--bot', `${name}=${path.join(work, 'bin', name)}`];
  fs.mkdirSync(results, { recursive: true });

  let failure = null;
  const claim = async (variant) => {
    try {
      return await queue.claim(variant);
    } catch (error) {
      failure = new Error(`no more claims: ${error.message}`);
      console.log(`Runner ${runner}: ${failure.message}`);
      return null;
    }
  };

  // Plays blocks of one variant until none is free, starting with `block`.
  const play = async (variant, block) => {
    const name = variants[variant];
    const out = path.join(results, `${name}-${runner}.jsonl`);
    const report = path.join(results, `${name}-${runner}.txt`);
    const arena = spawn(
      path.join(work, 'bin', 'arena'),
      ['match', ...options, ...bot(name), ...bot(env.BASELINE_NAME), '--pairs-from-stdin', '--out', `${out}.part`],
      { env: withoutTokens(process.env), stdio: ['pipe', fs.openSync(report, 'w'), 'inherit'] },
    );
    let status = null;
    const exited = new Promise((resolve) => {
      arena.on('error', (error) => resolve(error.message));
      arena.on('exit', (code, signal) => resolve(code ?? signal));
    }).then((value) => (status = value));
    // An arena that is gone is seen by its status, not by the broken pipe.
    arena.stdin.on('error', () => {});
    const played = new LineCounter(`${out}.part`);
    let sent = 0;
    let pairs = 0;
    let progress = Date.now();
    let before = 0;
    while (status === null) {
      if (block) {
        arena.stdin.write(`${block[0]} ${block[1]}\n`);
        pairs += block[1];
        sent += 2 * block[1];
        block = undefined;
      }
      const games = played.count();
      if (games > before) {
        before = games;
        progress = Date.now();
      } else if (Date.now() - progress > hung) {
        arena.kill('SIGKILL');
        failure = new Error(`the arena finished no game of ${name} in ${hung / 60000} minutes: stopped`);
        break;
      }
      if (block === undefined && sent - games <= low) {
        block = await claim(variant);
        if (block === null) arena.stdin.end();
      } else {
        await Promise.race([sleep(poll), exited]);
      }
    }
    await exited;
    // Status 1 is a failed check of the arena's; 2 or more could not play.
    if (status !== 0 && status !== 1) {
      fs.rmSync(`${out}.part`, { force: true });
      fs.rmSync(report, { force: true });
      throw failure ?? new Error(`the arena could not play ${name} (status ${status})`);
    }
    fs.renameSync(`${out}.part`, out);
    process.stdout.write(fs.readFileSync(report, 'utf8'));
    console.log(`Runner ${runner}: played ${pairs} pairs of ${name}.`);
  };

  let variant = runner % variants.length;
  while (!failure) {
    const block = await claim(variant);
    if (block) await play(variant, block);
    if (failure) break;
    const left = variants.map((_, index) => queue.pairsLeft(index));
    variant = left.indexOf(Math.max(...left));
    if (left[variant] === 0) break;
  }
  if (failure) throw failure;
  console.log(`Runner ${runner}: every block is taken.`);
}

module.exports = run;
module.exports.nextBlock = nextBlock;

if (require.main === module) {
  run().catch((error) => {
    console.error(`error: ${error.message}`);
    process.exit(1);
  });
}

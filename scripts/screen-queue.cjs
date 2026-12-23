// One runner's part of a fixed-size run (ADR 0073; scripts/screen.sh and
// .github/workflows/screen.yml): claims blocks of pairs, one after the other,
// and has the arena play them, until every block of every variant is claimed.
//
// A block is claimed by creating the artifact
// screen-claim-ATTEMPT-VARIANT-BLOCK (both numbers from the plan, 1 day):
// GitHub refuses a second artifact of the same name in a workflow run, so two
// runners never play the same block. The arena takes the pairs from its
// standard input (`match --pairs-from-stdin`) and writes a line per game; when
// fewer than 3 games a CPU are left of what it was given, the next block is
// claimed, so that it never waits for work between two blocks. A runner starts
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
// For tests, SCREEN_DRY_DIR is a folder where files stand for the claims:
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

// Where the claims are: `names` lists those that exist (a late one may be
// missing), `take` makes one and says whether it is ours.
function artifactClaims(env) {
  const { DefaultArtifactClient } = require(env.SCREEN_ARTIFACT_LIB);
  const client = new DefaultArtifactClient();
  const dir = path.join(env.SCREEN_WORK || 'target/screen', 'claim');
  const file = path.join(dir, 'runner');
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(file, `${env.RUNNER}\n`);
  return {
    async names() {
      return (await client.listArtifacts()).artifacts.map((artifact) => artifact.name);
    },
    async take(name) {
      try {
        await client.uploadArtifact(name, [file], dir, { retentionDays: 1 });
      } catch (error) {
        const refused = /CreateArtifact/.test(error.message);
        if (refused && /\(409\)/.test(error.message)) return false;
        if (refused) throw error;
        // Created, so ours, even if its content did not follow.
        console.log(`The content of ${name} was not kept: ${error.message}`);
      }
      return true;
    },
  };
}

function dryClaims(dir) {
  return {
    async names() {
      return fs.readdirSync(dir);
    },
    async take(name) {
      if (fs.existsSync(path.join(dir, 'broken'))) throw new Error('no answer, for the test');
      try {
        fs.writeFileSync(path.join(dir, name), '', { flag: 'wx' });
        return true;
      } catch (error) {
        if (error.code === 'EEXIST') return false;
        throw error;
      }
    },
  };
}

// The blocks not claimed yet, as far as this runner knows.
class Queue {
  constructor(claims, prefix, variants, blocks, runner) {
    this.claims = claims;
    this.prefix = prefix;
    this.blocks = blocks;
    this.free = variants.map(() => new Set(blocks.keys()));
    this.rank = Math.floor(runner / variants.length);
  }

  pairsLeft(variant) {
    return [...this.free[variant]].reduce((sum, block) => sum + this.blocks[block][1], 0);
  }

  async refresh() {
    for (const name of await this.claims.names()) {
      if (!name.startsWith(this.prefix)) continue;
      const [variant, block] = name.slice(this.prefix.length).split('-').map(Number);
      this.free[variant]?.delete(block);
    }
  }

  // Claims a block of `variant` and returns it, or null when none is free.
  // The large blocks go first; a runner's first try is the block of its rank,
  // so that runners starting together do not all ask for the same one.
  async claim(variant) {
    const free = this.free[variant];
    for (;;) {
      await this.refresh();
      if (free.size === 0) return null;
      const sorted = [...free].sort((a, b) => a - b);
      const block = sorted[Math.min(this.rank, sorted.length - 1)];
      this.rank = 0;
      const ours = await this.claims.take(`${this.prefix}${variant}-${block}`);
      free.delete(block);
      if (ours) return this.blocks[block];
    }
  }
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
  const claims = env.SCREEN_DRY_DIR ? dryClaims(env.SCREEN_DRY_DIR) : artifactClaims(env);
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
      { stdio: ['pipe', fs.openSync(report, 'w'), 'inherit'] },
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

if (require.main === module) {
  run().catch((error) => {
    console.error(`error: ${error.message}`);
    process.exit(1);
  });
}

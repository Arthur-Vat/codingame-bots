// What the runners of one workflow run share to play numbered pairs together
// (ADR 0073, ADR 0074): the store of the run's artifacts, the claims of
// blocks, and an arena fed block by block. Used by scripts/screen-queue.cjs
// and scripts/sprt-queue.cjs.
//
// Claims. A block is claimed by creating the artifact PREFIX...BLOCK-RUNNER,
// then listing the claims: when another runner's claim on the block was
// created before, this runner leaves it and takes another. That order is the
// same for every runner, so somebody always keeps the block. Two things can
// hide another's claim, and both make two runners keep a block:
// - A claim shows 0.5 to 2 seconds after it is asked for, and its time is a
//   whole second. So a runner waits SETTLE_MS (500) before it lists the claims.
//   (Without that: 5 of the 88 blocks of runs 51456550172 and 51456553927.)
// - A list can be a second behind. One that lacks the runner's own claim is,
//   so it lists again, up to LOOKS times. (Without that: 2 of the 163 blocks
//   of run 51457786270.)
// It can still happen: both play the block, and one of them counts, by a rule
// that does not look at the results.
// (An artifact's name is no lock: GitHub took two of the same name in the
// same second, run 51446025330.)
//
// The artifact client (@actions/artifact, installed by the workflows from
// scripts/artifact-client's lock file into the folder ARTIFACT_LIB) reads
// tokens that the runner gives to actions only: that is why the workflows run
// these scripts through actions/github-script. Its requests are not the REST
// API's, whose limit is 1,000 an hour. Tokens are never printed.
//
// What the client does not say, so this file does:
// - When a connection drops in the middle of an answer, its promise never
//   settles, and Node, with nothing left to wait for, ends with status 0. The
//   coordinator of run 51460513574 ended so, green and without a verdict. So
//   every request has a time limit (REQUEST_SECONDS, 60), a list is asked for
//   again (it changes nothing), and `guarded` keeps the exit status at 1 until
//   the work is done.
// - It lists 1,000 artifacts of a run at most, without a word about the others:
//   in the same run, which made 1,800, 55 of the 480 blocks never showed. A
//   list that long is an error, and a runner deletes the claims it lost, so that
//   a block leaves two artifacts and not one more for each runner that asked.
//
// For tests, DRY_DIR is a folder where folders stand for the artifacts, each
// showing DRY_DELAY ms (0) after it is created. Files in it make requests fail:
// - `broken`: every `put` of a claim, or as many as the number it holds;
// - `unheard`: the next `put` of a claim, although the claim is made;
// - `refuse`: as many `put`s of games or of a verdict as the number it holds;
// - `mute`: as many `list`s, once there is a claim, as the number it holds;
// - `behind`: the next `list` shows no claim;
// - `silent`: the next `list` never answers.
// LISTED (1000) is the length of a list that is full.
'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');

const LOOKS = 5;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// The run's artifacts: `list` gives the name, the creation time and the id of
// those that show already, `put` makes one of files (all in the folder `dir`)
// for `days`, `get` writes the files of one into the folder `dir`, and `drop`
// deletes one. Each rejects when it has no answer in time.
function openStore(env) {
  const store = env.DRY_DIR ? dryStore(env.DRY_DIR, Number(env.DRY_DELAY ?? 0)) : artifactStore(env.ARTIFACT_LIB);
  const limit = Number(env.REQUEST_SECONDS ?? 60) * 1000;
  const full = Number(env.LISTED ?? 1000);
  const timed = (request) => (...args) => withLimit(request(...args), limit);
  return {
    async list() {
      for (let attempt = 1; ; attempt++) {
        let artifacts;
        try {
          artifacts = await timed(store.list)();
        } catch (error) {
          if (attempt === 3) throw error;
          console.log(`The artifacts could not be listed (try ${attempt} of 3): ${error.message}`);
          continue;
        }
        if (artifacts.length >= full) throw new FullList(full);
        return artifacts;
      }
    },
    put: timed(store.put),
    get: timed(store.get),
    drop: timed(store.drop),
  };
}

// The list of the run's artifacts may lack some: no block can be trusted to be
// free, or missing.
class FullList extends Error {
  constructor(full) {
    super(`this run has ${full} artifacts or more, and GitHub lists no more than that: start a new run, not a re-run`);
  }
}

// `promise`, or a rejection after `ms`. The timer also keeps Node running.
function withLimit(promise, ms) {
  let timer;
  const late = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`no answer in ${ms / 1000} seconds`)), ms);
  });
  return Promise.race([promise, late]).finally(() => clearTimeout(timer));
}

// `run`, for which ending before it is done is a failure: see above.
function guarded(run) {
  return async (env) => {
    process.exitCode = 1;
    await run(env);
    process.exitCode = 0;
  };
}

function artifactStore(lib) {
  const { DefaultArtifactClient } = require(lib);
  const client = new DefaultArtifactClient();
  return {
    async list() {
      const { artifacts } = await client.listArtifacts();
      return artifacts.map(({ name, id, createdAt }) => ({ name, id, at: createdAt ? createdAt.getTime() : 0 }));
    },
    async put(name, dir, files, days = 1) {
      await client.uploadArtifact(name, files, dir, { retentionDays: days });
    },
    async get(artifact, dir) {
      await client.downloadArtifact(artifact.id, { path: dir });
    },
    async drop(name) {
      await client.deleteArtifact(name);
    },
  };
}

function dryStore(root, delay) {
  const claims = () => fs.readdirSync(root).filter((name) => /^[a-z]+-claim-/.test(name));
  return {
    async list() {
      const silent = path.join(root, 'silent');
      if (fs.existsSync(silent)) {
        fs.rmSync(silent);
        return new Promise(() => {});
      }
      const mute = path.join(root, 'mute');
      if (fs.existsSync(mute) && claims().length > 0) {
        const left = Number(fs.readFileSync(mute, 'utf8')) - 1;
        if (left > 0) fs.writeFileSync(mute, String(left));
        else fs.rmSync(mute);
        throw new Error('no list, for the test');
      }
      const behind = path.join(root, 'behind');
      if (fs.existsSync(behind) && claims().length > 0) {
        fs.rmSync(behind);
        return [];
      }
      return fs
        .readdirSync(root)
        .filter((name) => !name.startsWith('hidden-'))
        .flatMap((name) => {
          try {
            return [{ name, id: name, at: Number(fs.readFileSync(path.join(root, name, '.at'), 'utf8')) }];
          } catch (error) {
            // Not an artifact, or one another process drops at this moment.
            if (error.code === 'ENOENT' || error.code === 'ENOTDIR') return [];
            throw error;
          }
        });
    },
    async put(name, dir, files) {
      const broken = path.join(root, 'broken');
      if (/-claim-/.test(name) && fs.existsSync(broken)) {
        const count = Number(fs.readFileSync(broken, 'utf8'));
        if (count === 1) fs.rmSync(broken);
        else if (count > 1) fs.writeFileSync(broken, String(count - 1));
        throw new Error('no answer, for the test');
      }
      const refuse = path.join(root, 'refuse');
      const left = /-(games|verdict)-/.test(name) && fs.existsSync(refuse) ? Number(fs.readFileSync(refuse, 'utf8')) : 0;
      if (left > 0) {
        fs.writeFileSync(refuse, String(left - 1));
        throw new Error('refused, for the test');
      }
      const hidden = path.join(root, `hidden-${name}`);
      fs.mkdirSync(hidden);
      for (const file of files) fs.copyFileSync(file, path.join(hidden, path.relative(dir, file)));
      fs.writeFileSync(path.join(hidden, '.at'), String(Date.now()));
      await sleep(delay);
      fs.renameSync(hidden, path.join(root, name));
      const unheard = path.join(root, 'unheard');
      if (/-claim-/.test(name) && fs.existsSync(unheard)) {
        fs.rmSync(unheard);
        throw new Error('answer lost, for the test');
      }
    },
    async get(artifact, dir) {
      fs.mkdirSync(dir, { recursive: true });
      for (const file of fs.readdirSync(path.join(root, artifact.name))) {
        if (file !== '.at') fs.copyFileSync(path.join(root, artifact.name, file), path.join(dir, file));
      }
    },
    async drop(name) {
      fs.rmSync(path.join(root, name), { recursive: true });
    },
  };
}

// Whether claim `a` comes before claim `b` of the same block.
const before = (a, b) => a.at < b.at || (a.at === b.at && a.runner < b.runner);

// The claims on the blocks of one or several groups (the variants of a
// screening), named PREFIX + GROUP + BLOCK-RUNNER, and the blocks still free
// as far as this runner knows. `choose` says which one it asks for among the
// numbers of the free ones, in order. `seen` gets every list of artifacts.
class Claims {
  constructor({ store, prefix, groups, blocks, runner, dir, choose, settle = 500, seen = () => {} }) {
    Object.assign(this, { store, prefix, groups, blocks, runner, dir, choose, settle: Number(settle), seen });
    this.free = groups.map(() => new Set(blocks.keys()));
    this.file = path.join(dir, 'runner');
    fs.mkdirSync(dir, { recursive: true });
    fs.writeFileSync(this.file, `${runner}\n`);
  }

  pairsLeft(group) {
    return [...this.free[group]].reduce((sum, block) => sum + this.blocks[block][1], 0);
  }

  // Reads the claims that show, and returns them.
  async refresh() {
    const artifacts = await this.store.list();
    this.seen(artifacts);
    const claims = [];
    for (const { name, at } of artifacts) {
      if (!name.startsWith(this.prefix)) continue;
      const rest = name.slice(this.prefix.length);
      const group = this.groups.findIndex((label) => rest.startsWith(label));
      if (group < 0) continue;
      const numbers = /^(\d+)-(\d+)$/.exec(rest.slice(this.groups[group].length));
      if (!numbers) continue;
      const [block, runner] = [Number(numbers[1]), Number(numbers[2])];
      claims.push({ group, block, runner, at });
      this.free[group].delete(block);
    }
    return claims;
  }

  // Claims a block of `group` and returns its number, or null when none is
  // free. A claim that fails may have been made all the same: it holds when it
  // shows, and else the block is free again. Three in a row are an error.
  async claim(group) {
    const free = this.free[group];
    let failures = 0;
    await this.refresh();
    while (free.size > 0) {
      const block = this.choose([...free].sort((a, b) => a - b));
      free.delete(block);
      const name = `${this.prefix}${this.groups[group]}${block}-${this.runner}`;
      let failure = null;
      await this.store.put(name, this.dir, [this.file]).catch((error) => (failure = error));
      let same;
      let mine;
      try {
        for (let look = 1; look <= LOOKS && !mine; look++) {
          await sleep(this.settle);
          same = (await this.refresh()).filter((claim) => claim.group === group && claim.block === block);
          mine = same.find((claim) => claim.runner === this.runner);
        }
      } catch (error) {
        if (error instanceof FullList) throw error;
        if (failure) throw failure;
        // The others see this claim, so nobody else may play the block.
        console.log(`Runner ${this.runner}: keeps its block without having read the claims: ${error.message}`);
        return block;
      }
      if (failure && !mine) {
        if (++failures === 3) throw failure;
        console.log(`Runner ${this.runner}: could not claim block ${block} (try ${failures} of 3): ${failure.message}`);
        if (same.length === 0) free.add(block);
        continue;
      }
      failures = 0;
      if (!mine || !same.some((claim) => before(claim, mine))) return block;
      // Another claim is before this one, which says nothing any more. If it
      // stays, it only takes room.
      this.store.drop(name).catch(() => {});
    }
    return null;
  }
}

// The environment for the arena and the bots, which come from the dispatched
// refs: without the tokens that the runner gives to actions.
function withoutTokens(env) {
  return Object.fromEntries(Object.entries(env).filter(([name]) => !/^(ACTIONS_|INPUT_|GITHUB_TOKEN$|GH_TOKEN$)/i.test(name)));
}

// Reads the whole lines added to a file that grows.
class LineReader {
  constructor(file) {
    this.file = file;
    this.offset = 0;
    this.rest = Buffer.alloc(0);
  }

  read() {
    if (!fs.existsSync(this.file)) return [];
    const handle = fs.openSync(this.file, 'r');
    const parts = [this.rest];
    const buffer = Buffer.alloc(1 << 16);
    try {
      let read;
      while ((read = fs.readSync(handle, buffer, 0, buffer.length, this.offset)) > 0) {
        this.offset += read;
        parts.push(Buffer.from(buffer.subarray(0, read)));
      }
    } finally {
      fs.closeSync(handle);
    }
    const text = Buffer.concat(parts);
    const end = text.lastIndexOf(10) + 1;
    this.rest = text.subarray(end);
    return end === 0 ? [] : text.subarray(0, end - 1).toString('utf8').split('\n');
  }
}

// Has the arena play blocks (`match --pairs-from-stdin`, a line per game to
// `out`) until there is no more or `stopped()` says so, and resolves to its
// exit status, or to null when it was stopped. `next()` resolves to the next
// block [FIRST, PAIRS], or null; it is asked when fewer than 3 games a CPU
// are left of what the arena was given, so that the arena never waits for
// work between two blocks. `onGames` gets the lines of the games just played.
// An arena that finishes no game for `hung` ms is killed and rejects. The
// arena leads a process group, so that its bots end with it.
async function playBlocks({ arena, args, out, report, first, next, onGames = () => {}, stopped = () => false, poll, hung }) {
  const low = 3 * os.cpus().length;
  const child = spawn(arena, args, {
    detached: true,
    env: withoutTokens(process.env),
    stdio: ['pipe', fs.openSync(report, 'w'), 'inherit'],
  });
  let status = null;
  const exited = new Promise((resolve) => {
    child.on('error', (error) => resolve(error.message));
    child.on('exit', (code, signal) => resolve(code ?? signal));
  }).then((value) => (status = value));
  // An arena that is gone is seen by its status, not by the broken pipe.
  child.stdin.on('error', () => {});
  const kill = async () => {
    try {
      process.kill(-child.pid, 'SIGKILL');
    } catch {
      // It is gone already.
    }
    await exited;
  };
  const reader = new LineReader(out);
  let games = 0;
  const look = async () => {
    const lines = reader.read();
    games += lines.length;
    if (lines.length > 0) await onGames(lines);
    return lines.length > 0;
  };
  let sent = 0;
  let progress = Date.now();
  let block = first;
  try {
    while (status === null) {
      if (stopped()) {
        await kill();
        return null;
      }
      if (block) {
        child.stdin.write(`${block[0]} ${block[1]}\n`);
        sent += 2 * block[1];
        block = undefined;
      }
      if (await look()) {
        progress = Date.now();
      } else if (Date.now() - progress > hung) {
        throw new Error(`the arena finished no game in ${hung / 60000} minutes: stopped`);
      }
      if (block === undefined && sent - games <= low) {
        block = await next();
        if (block === null) child.stdin.end();
      } else {
        await Promise.race([sleep(poll), exited]);
      }
    }
    await look();
    return status;
  } finally {
    if (status === null) await kill();
  }
}

// Runs an exported function of a script from the command line.
function main(run) {
  run().catch((error) => {
    console.error(`error: ${error.message}`);
    process.exit(1);
  });
}

module.exports = { openStore, FullList, Claims, before, playBlocks, withoutTokens, sleep, guarded, main };

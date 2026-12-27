import { expect, test, type Page } from '@playwright/test';
import { isolated, openRecord, view } from './iceAndFire';

// The replay of A Code of Ice and Fire, action by action, with its slider: a record's and a game's.

const slider = (page: Page) => page.getByRole('slider', { name: 'Position in the game' });
const caption = (page: Page) => page.locator('.timeline-caption');
const units = (page: Page) => view(page).locator('.unit');
const at = (page: Page) =>
  slider(page).evaluate((input) => Number((input as { value: string }).value));

/** Plays bronze against random to the end; the finished game stays on the Play page. */
async function finishedGame(page: Page): Promise<void> {
  await page.goto('/#/game/ice-and-fire');
  await expect.poll(() => isolated(page), { timeout: 30_000 }).toBe(true);
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog.getByRole('button', { name: 'Bot vs bot' }).click();
  await dialog.getByLabel(/^Red \(moves first\)/).selectOption('ice-and-fire-bronze');
  await dialog.getByLabel('Blue', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByTestId('playback')).toBeVisible({ timeout: 180_000 });
}

/** Nothing scrolls sideways, and the slider with its caption is whole, off the map and off the buttons. */
async function checkLayout(page: Page, name: string, oneScreen: boolean): Promise<void> {
  const size = page.viewportSize()!;
  const box = async (selector: string) =>
    (await page.locator(selector).filter({ visible: true }).first().boundingBox())!;
  const map = await box('.iaf-map');
  const line = await box('.timeline-caption');
  const range = await box('.timeline input');
  const play = await box('.playback .play');
  const phone = size.width <= 800 || (size.width <= 1000 && size.height <= 520);
  for (const [what, part] of Object.entries({ map, line, range, play })) {
    expect(part.x, `${name}, ${what}`).toBeGreaterThanOrEqual(0);
    expect(part.x + part.width, `${name}, ${what}`).toBeLessThanOrEqual(size.width);
    if (oneScreen) {
      expect(part.y + part.height, `${name}, ${what}`).toBeLessThanOrEqual(size.height + 0.5);
    }
  }
  const apart = (a: typeof map, b: typeof map) =>
    a.y + a.height <= b.y + 0.5 ||
    b.y + b.height <= a.y + 0.5 ||
    a.x + a.width <= b.x + 0.5 ||
    b.x + b.width <= a.x + 0.5;
  expect(apart(map, line), `${name}, map and caption`).toBe(true);
  expect(apart(map, range), `${name}, map and slider`).toBe(true);
  expect(apart(range, play), `${name}, slider and buttons`).toBe(true);
  expect(range.width, name).toBeGreaterThan(200);
  expect(range.height, name).toBeGreaterThanOrEqual(phone ? 40 : 24);
  expect(
    await page.evaluate<boolean>(
      'document.documentElement.scrollWidth > document.documentElement.clientWidth',
    ),
    `${name}, sideways scroll`,
  ).toBe(false);
}

const VIEWPORTS = [
  { width: 1366, height: 768 },
  { width: 1920, height: 1080 },
  { width: 1024, height: 768 },
  { width: 768, height: 1024 },
  { width: 412, height: 915 },
  { width: 390, height: 844 },
  { width: 360, height: 640 },
  { width: 320, height: 568 },
  { width: 844, height: 390 },
];

test('the slider goes through the actions by mouse and by keys, one position at a time', async ({
  page,
}) => {
  await openRecord(page);
  await expect(slider(page)).toHaveAttribute('min', '0');
  const last = Number(await slider(page).getAttribute('max'));
  // 21 turns, and more actions.
  expect(last).toBeGreaterThan(21);
  await expect(caption(page)).toHaveText('Start');

  // One press moves one position, with the slider focused as without it.
  await slider(page).focus();
  for (const [key, to] of [
    ['ArrowRight', 1],
    ['ArrowRight', 2],
    ['ArrowLeft', 1],
    ['ArrowUp', 2],
    ['End', last],
    ['ArrowLeft', last - 1],
    ['Home', 0],
    ['ArrowRight', 1],
  ] as const) {
    await page.keyboard.press(key);
    expect(await at(page), key).toBe(to);
  }
  await expect(caption(page)).toHaveText('Turn 1 · Red · 1 of 2 · Train level 1 at (1, 0)');
  await expect(slider(page)).toHaveAttribute(
    'aria-valuetext',
    'Turn 1 · Red · 1 of 2 · Train level 1 at (1, 0)',
  );
  await expect(units(page)).toHaveCount(1);
  // The turn is marked in the move list from its first action on.
  const current = page.locator('.moves [aria-current="true"]').filter({ visible: true });
  await expect(current).toHaveAttribute('title', 'TRAIN 1 1 0;TRAIN 1 2 0');

  // The track is drawn, filled up to the thumb.
  expect(
    await page.evaluate<string>(
      `getComputedStyle(document.querySelector('.timeline input')).getPropertyValue('--track')`,
    ),
  ).toContain('gradient');

  // Space plays and pauses.
  await page.keyboard.press('Space');
  await expect(page.getByRole('button', { name: 'Pause' })).toBeVisible();
  await page.keyboard.press('Space');
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeVisible();

  // Taking hold of the slider pauses, and dragging it moves the board live, before the button is
  // released.
  await page.keyboard.press('Space');
  await expect(page.getByRole('button', { name: 'Pause' })).toBeVisible();
  const box = (await slider(page).boundingBox())!;
  const y = box.y + box.height / 2;
  await page.mouse.move(box.x + 12, y);
  await page.mouse.down();
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeVisible();
  await page.mouse.move(box.x + box.width / 2, y, { steps: 5 });
  const middle = await at(page);
  expect(Math.abs(middle - last / 2)).toBeLessThanOrEqual(2);
  await expect(caption(page)).toHaveText(/^Turn \d+ · (Red|Blue) · \d+ of \d+ · /);
  await page.mouse.move(box.x + box.width + 30, y, { steps: 5 });
  await expect(view(page).locator('.iaf-turn .to-move')).toHaveText('Game over');
  await page.mouse.up();
  await expect(page.getByRole('button', { name: 'Next action' })).toBeDisabled();

  // A click on a turn of the move list shows its last action.
  await page.getByTitle('MOVE 2 2 1;MOVE 1 1 1').click();
  await expect(caption(page)).toHaveText('Turn 2 · Red · 2 of 2 · Level 1: (1, 0) → (1, 1)');
});

test('inside a turn the earlier marks fade, and the last position shows the whole turn', async ({
  page,
}) => {
  await openRecord(page);
  await page.getByTitle('MOVE 2 3 3;MOVE 1 2 3;BUILD MINE 1 0').click();
  const marks = view(page).locator('.last:not(.earlier)');
  const earlier = view(page).locator('.last.earlier');
  await expect(marks.locator('.built')).toHaveCount(1);
  const streaks = view(page).locator('.trails .move');
  await expect(streaks).toHaveCount(2);
  await expect(streaks.and(page.locator('.earlier'))).toHaveCount(2);
  await expect(streaks.first()).toHaveCSS('opacity', '0.55');
  await page.getByRole('button', { name: 'Previous action' }).click();
  await expect(streaks.and(page.locator('.earlier'))).toHaveCount(1);
  await expect(streaks.and(page.locator(':not(.earlier)'))).toHaveCount(1);
  await expect(earlier).toHaveCount(0);
  await expect(view(page).locator('.building.mine')).toHaveCount(0);
});

test('the replay of a record keeps the slider off the map at every size', async ({ page }) => {
  await openRecord(page);
  await slider(page).focus();
  await page.keyboard.press('ArrowRight');
  for (const viewport of VIEWPORTS) {
    await page.setViewportSize(viewport);
    await checkLayout(page, `${viewport.width}x${viewport.height}`, false);
  }
});

test('a finished game is stepped through action by action, at every size', async ({ page }) => {
  test.setTimeout(240_000);
  await finishedGame(page);
  // The turn counter is the caption's turn, all along the first two turns.
  for (let i = 0; i < 7; i++) {
    await page.keyboard.press('ArrowRight');
    const turn = /^Turn (\d+)/.exec(await caption(page).innerText())?.[1];
    await expect(page.locator('.turn-line')).toHaveText(`Turn ${turn} of 100`);
  }
  await page.keyboard.press('Home');
  await expect(caption(page)).toHaveText('Start');
  await page.getByRole('button', { name: 'Next action' }).click();
  await expect(caption(page)).toHaveText(/^Turn 1 · Red · 1 of \d+ · Train level 1 at/);
  await expect(units(page)).toHaveCount(1);
  await page.keyboard.press('ArrowRight');
  expect(await at(page)).toBe(2);
  await slider(page).focus();
  await page.keyboard.press('ArrowRight');
  expect(await at(page)).toBe(3);

  for (const viewport of [...VIEWPORTS, { width: 667, height: 375 }]) {
    const name = `${viewport.width}x${viewport.height}`;
    await page.setViewportSize(viewport);
    await checkLayout(page, name, true);
    // Nothing of the page is under the playback.
    const bar = (await page.getByTestId('playback').boundingBox())!;
    const top = Math.min(bar.y, (await page.locator('.timeline').boundingBox())!.y);
    const actions = (await page.getByTestId('end-block').boundingBox())!;
    expect(actions.y + actions.height, name).toBeLessThanOrEqual(top + 0.5);
  }

  // The lowest screen drops the caption, and keeps the slider and both strips in view.
  await page.setViewportSize({ width: 568, height: 320 });
  const timeline = (await page.locator('.timeline').boundingBox())!;
  const strip = (await page.getByTestId('player-0').boundingBox())!;
  const result = (await page.getByTestId('end-block').boundingBox())!;
  expect(result.y + result.height).toBeLessThanOrEqual(strip.y);
  expect(strip.y + strip.height).toBeLessThanOrEqual(timeline.y);
  await expect(slider(page)).toBeVisible();

  // The map keeps a phone's width; a caption of any length moves nothing.
  await page.setViewportSize({ width: 390, height: 844 });
  const map = (await view(page).locator('.iaf-map').boundingBox())!;
  expect(map.width).toBeGreaterThanOrEqual(390 - 24);
  const before = (await slider(page).boundingBox())!;
  await caption(page).evaluate((element) => (element.textContent = 'Turn 12 · '.repeat(20)));
  expect(await slider(page).boundingBox()).toEqual(before);
});

test.describe('the drawings', () => {
  // The page's service worker, which isolates it on GitHub Pages, would hide the requests from the
  // routes below: it is blocked, and the document gets its headers here.
  test.use({ serviceWorkers: 'block' });

  /** Serves every drawing once `until` is done, but those `broken`, which fail. */
  async function lateDrawings(page: Page, until: Promise<unknown>, broken = /^$/) {
    await page.route('**/*', async (route) => {
      const url = route.request().url();
      if (route.request().resourceType() === 'document') {
        const response = await route.fetch();
        await route.fulfill({
          response,
          headers: {
            ...response.headers(),
            'cross-origin-opener-policy': 'same-origin',
            'cross-origin-embedder-policy': 'require-corp',
          },
        });
        return;
      }
      if (!url.endsWith('.svg')) return route.continue();
      if (broken.test(url)) return route.abort();
      await until;
      await route.continue();
    });
  }

  test('a cell never changes before the unit that takes it is drawn', async ({ page }) => {
    let send = () => {};
    await lateDrawings(page, new Promise<void>((resolve) => (send = resolve)));
    // The board's limit (DRAWING_LIMIT_MS) is another test's: here a slow machine must not reach it.
    await page.addInitScript(`(() => {
      const wait = window.setTimeout;
      window.setTimeout = (run, ms, ...rest) => wait(run, ms === 1000 ? 60000 : ms, ...rest);
    })()`);
    await openRecord(page);
    await expect(caption(page)).toHaveText('Start');
    // Every frame painted from here on: the ground of the cell (1, 0), and its unit's drawing.
    await page.evaluate(`(() => {
      const board = [...document.querySelectorAll('.iaf')].find((b) => b.offsetParent !== null);
      const loaded = (url) =>
        performance.getEntriesByName(new URL(url, location.href).href).some((e) => e.responseEnd > 0);
      window.seen = [];
      const look = () => {
        const ground = board.querySelector('.tile[x="1"][y="0"]').getAttribute('href');
        const unit = board.querySelector('.unit image');
        window.seen.push([ground.includes('ground-fire'), unit !== null && loaded(unit.getAttribute('href'))]);
        requestAnimationFrame(look);
      };
      look();
    })()`);
    // The drawings are still on their way, and come once the key has been pressed and frames painted.
    await page.keyboard.press('ArrowRight');
    const painted = await page.evaluate<number>('window.seen.length');
    await page.waitForFunction(`window.seen.length > ${painted + 5}`);
    send();
    await expect(caption(page)).toHaveText(/Train level 1 at \(1, 0\)$/);
    await expect(units(page)).toHaveCount(1);
    const seen = await page.evaluate<[boolean, boolean][]>('window.seen');
    expect(seen.some(([taken]) => !taken)).toBe(true);
    expect(seen.some(([taken]) => taken)).toBe(true);
    expect(seen.filter(([taken, drawn]) => taken !== drawn)).toEqual([]);
  });

  test('a drawing that fails, or never comes, does not hold the board', async ({ page }) => {
    await lateDrawings(page, new Promise(() => {}), /unit-fire-1/);
    await openRecord(page);
    await expect(caption(page)).toHaveText('Start');
    await page.keyboard.press('ArrowRight');
    await expect(units(page)).toHaveCount(1, { timeout: 3000 });
  });
});

// Apart from the tests above: a route turns the browser's cache off, and then some versions of
// Chromium (141) ask for a drawing again when the board first uses it.
test('every drawing is asked for once, however far the game goes', async ({ page }) => {
  const asked: string[] = [];
  page.on('request', (request) => {
    if (request.url().includes('/assets/') && request.url().endsWith('.svg'))
      asked.push(request.url());
  });
  await openRecord(page);
  await expect(caption(page)).toHaveText('Start');
  await page.keyboard.press('ArrowRight');
  await expect(caption(page)).not.toHaveText('Start');
  // The theme's grounds and pieces have all been asked for: the rest of the game asks for none.
  const count = asked.length;
  expect(count).toBeGreaterThan(12);
  for (let i = 0; i < 20; i++) await page.keyboard.press('ArrowRight');
  await page.keyboard.press('End');
  await expect(view(page).locator('.iaf-turn .to-move')).toHaveText('Game over');
  for (let i = 0; i < 20; i++) await page.keyboard.press('ArrowLeft');
  expect(asked.slice(count)).toEqual([]);
  expect(asked.filter((url, i) => asked.indexOf(url) < i)).toEqual([]);
});

test('a streak grows once, when its unit moves, and not again as other units do', async ({
  page,
}) => {
  await openRecord(page);
  await expect(caption(page)).toHaveText('Start');
  // The streaks that start to grow though the position before had them.
  await page.evaluate(`{
    const titles = () => [...document.querySelectorAll('.move title')].map((t) => t.textContent);
    window.streaks = { had: [], grown: 0, again: [], keep: () => (window.streaks.had = titles()) };
    document.addEventListener('animationstart', (event) => {
      if (event.animationName !== 'iaf-trail') return;
      const title = event.target.closest('.move').querySelector('title').textContent;
      window.streaks.grown += 1;
      if (window.streaks.had.includes(title)) window.streaks.again.push(title);
    });
  }`);
  const step = async (key: string) => {
    await page.evaluate('window.streaks.keep()');
    await page.keyboard.press(key);
    // An animation starts in the frame after the change.
    await page.evaluate(
      'new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done, 30))))',
    );
  };
  const last = Number(await slider(page).getAttribute('max'));
  for (let i = 0; i < last; i++) await step('ArrowRight');
  for (let i = 0; i < 15; i++) await step('ArrowLeft');
  // A jump shows its streaks at once, and the step after it leaves them alone.
  for (const share of [0.3, 0.8, 0.5, 0.9]) {
    await slider(page).fill(String(Math.round(last * share)));
    await step('ArrowRight');
    await step('ArrowRight');
  }
  expect(await page.evaluate('window.streaks.again')).toEqual([]);
  expect(await page.evaluate<number>('window.streaks.grown')).toBeGreaterThan(5);
});

test('nothing on the board is animated through a layer of its own', async ({ page }) => {
  await openRecord(page);
  await expect(caption(page)).toHaveText('Start');
  // A browser puts an element whose transform or opacity is animated on its own layer: the pieces
  // that stay in place, drawn over it, then look blurred until the movement ends (board.css).
  await page.evaluate(`{
    window.animated = new Set();
    for (const type of ['transitionrun', 'animationstart'])
      document.addEventListener(type, () => {
        for (const { effect, animationName } of document.getAnimations()) {
          if (effect.target.closest('.iaf-svg') === null) continue;
          if (animationName !== undefined) window.animated.add(animationName);
          for (const frame of effect.getKeyframes())
            for (const name of Object.keys(frame)) window.animated.add(name);
        }
      });
  }`);
  const last = Number(await slider(page).getAttribute('max'));
  for (let i = 0; i < Math.min(last, 60); i++) {
    await page.keyboard.press('ArrowRight');
    await page.waitForTimeout(40);
  }
  const animated = await page.evaluate<string[]>('[...window.animated]');
  // Units glide, streaks grow, and what comes and goes fades.
  expect(animated).toEqual(expect.arrayContaining(['--at-x', '--at-y', 'iaf-trail', 'iaf-come']));
  for (const name of ['transform', 'translate', 'scale', 'rotate', 'opacity', 'filter'])
    expect(animated).not.toContain(name);
});

test('the first move of a replay scrolls its list to the start', async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await openRecord(page);
  const list = page.getByLabel('Moves', { exact: true }).filter({ visible: true });
  const top = () =>
    list.evaluate((element) => Math.max(element.scrollTop, element.parentElement!.scrollTop));
  // The keys work once the replay is there.
  await expect(caption(page)).toHaveText('Start');
  await page.keyboard.press('End');
  await expect.poll(top).toBeGreaterThan(0);
  await page.getByRole('button', { name: 'First move' }).click();
  await expect.poll(top).toBe(0);
});

test('on a phone one button goes through the speeds', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await openRecord(page);
  const speed = page.getByRole('button', { name: /^Speed/ }).filter({ visible: true });
  await expect(speed).toHaveCount(1);
  for (const now of ['1×', '2×', '4×', '0.25×', '0.5×', '1×']) {
    await expect(speed).toHaveAccessibleName(`Speed ${now}`);
    await speed.click();
  }
});

test('a headquarters never lies over the name of its card', async ({ page }) => {
  await openRecord(page);
  for (const size of [
    { width: 1280, height: 720 },
    { width: 1366, height: 768 },
    { width: 1440, height: 900 },
    { width: 1920, height: 1080 },
  ]) {
    await page.setViewportSize(size);
    for (const seat of [0, 1]) {
      const card = page.getByTestId(`player-${seat}`).filter({ visible: true });
      const name = card.locator('.id b');
      await name.evaluate((element) => (element.textContent = 'ice-and-fire-v100'));
      const said = `${size.width}x${size.height}, seat ${seat}`;
      expect(await name.evaluate((b) => b.scrollWidth <= b.clientWidth), said).toBe(true);
      // What the name's letters cover must be the card's ground, never the picture.
      const over = await page.evaluate<number>(`(() => {
        const element = document.querySelector('[data-testid="player-${seat}"]');
        const text = document.createRange();
        text.selectNodeContents(element.querySelector('.id b'));
        const a = text.getBoundingClientRect();
        const b = element.querySelector('.banner img').getBoundingClientRect();
        return Math.min(a.right, b.right) > Math.max(a.left, b.left)
          ? Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top)
          : 0;
      })()`);
      expect(over, said).toBeLessThanOrEqual(0);
    }
  }
});

test('the line of the replay is whole at every position, however wide the panel is', async ({
  page,
}) => {
  await openRecord(page);
  const last = Number(await slider(page).getAttribute('max'));
  for (const size of [
    { width: 1280, height: 720 },
    { width: 1440, height: 900 },
    { width: 1536, height: 864 },
    { width: 1680, height: 1050 },
    { width: 1920, height: 1080 },
  ]) {
    await page.setViewportSize(size);
    await page.keyboard.press('Home');
    for (let at = 0; at <= Math.min(last, 40); at++) {
      const cut = await caption(page).evaluate((line) =>
        line.scrollWidth > line.clientWidth || line.scrollHeight > line.clientHeight
          ? line.textContent
          : null,
      );
      expect(cut, `${size.width}x${size.height}`).toBeNull();
      await page.keyboard.press('ArrowRight');
    }
  }
});

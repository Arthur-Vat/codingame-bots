import { expect, test, type Locator, type Page } from '@playwright/test';
import { setTimeLimit, chooseMode, setupMenu, type SetupMode } from './fixtures';

// What is kept across a reload and on the way out of a game, with the real browser engine.

async function open(page: Page, hash: string): Promise<void> {
  await page.goto(hash);
  await isolated(page);
}

async function isolated(page: Page): Promise<void> {
  await expect
    .poll(
      async () => {
        try {
          return await page.evaluate<boolean>('crossOriginIsolated');
        } catch {
          return false; // reloading
        }
      },
      { timeout: 30_000 },
    )
    .toBe(true);
}

const moves = (page: Page): Locator => page.getByLabel('Moves', { exact: true }).locator('button');
const cells = (page: Page): Locator => page.getByRole('button', { name: /^play row/ });
const clocks = (page: Page): Locator => page.locator('.clock');

async function startGame(page: Page, mode: SetupMode, adjust?: (menu: Locator) => Promise<void>) {
  const menu = await chooseMode(setupMenu(page), mode);
  await adjust?.(menu);
  await menu.getByRole('button', { name: 'Start' }).click();
  await expect(menu).toBeHidden();
}

const fastBot = async (menu: Locator) => {
  await menu.getByLabel('Release', { exact: true }).selectOption('uttt-v001');
};

async function playTwo(page: Page) {
  await page.getByRole('button', { name: 'play row 4 column 4' }).click();
  await expect(moves(page)).toHaveCount(1);
  await page.getByRole('button', { name: 'play row 4 column 5' }).click();
  await expect(moves(page)).toHaveCount(2);
}

const seconds = async (clock: Locator) => {
  const [m, s] = (await clock.innerText()).split(':').map(Number);
  return (m ?? 0) * 60 + (s ?? 0);
};

test('a game between two people survives a reload, with its clocks, and at its end', async ({
  page,
}) => {
  await open(page, '/#/game/uttt');
  await startGame(page, 'Human vs human', setTimeLimit);
  await playTwo(page);
  await expect.poll(() => seconds(clocks(page).last())).toBeLessThan(599);
  const before = await seconds(clocks(page).last());
  await page.reload();
  await expect(moves(page)).toHaveCount(2);
  expect(await seconds(clocks(page).last())).toBeLessThanOrEqual(before);
  await expect(cells(page).first()).toBeVisible();

  await page.getByRole('button', { name: 'Resign', exact: true }).click();
  await page.getByRole('button', { name: 'Confirm resign' }).click();
  await expect(page.getByTestId('result')).toBeVisible();
  const result = await page.getByTestId('result').innerText();
  await page.reload();
  await expect(page.getByTestId('result')).toHaveText(result, { useInnerText: true });
});

test('a game against a bot survives a reload, and two bots play theirs after one', async ({
  page,
}) => {
  test.setTimeout(180_000);
  await open(page, '/#/game/uttt');
  await startGame(page, 'Human vs bot', fastBot);
  await page.getByRole('button', { name: 'play row 4 column 4' }).click({ timeout: 120_000 });
  await expect(moves(page)).toHaveCount(2, { timeout: 60_000 });
  const before = await moves(page).allTextContents();
  await page.reload();
  await expect(moves(page)).toHaveCount(2, { timeout: 60_000 });
  expect(await moves(page).allTextContents()).toEqual(before);
  await cells(page).first().click({ timeout: 60_000 });
  await expect(moves(page)).toHaveCount(4, { timeout: 60_000 });

  // A bot game, reloaded while it is played.
  await page.goto('/#/game/uttt');
  await page.getByRole('group', { name: 'Game in progress' }).getByRole('button').click();
  await startGame(page, 'Bot vs bot');
  await expect(page.getByTestId('playing')).toBeVisible({ timeout: 60_000 });
  await page.reload();
  await expect(page.getByTestId('result')).toBeVisible({ timeout: 120_000 });
  await page.reload();
  await expect(page.getByTestId('result')).toBeVisible();
});

test('a game left by Games or Back is found again, and its clock has not restarted', async ({
  page,
}) => {
  await open(page, '/#/game/uttt');
  await startGame(page, 'Human vs human', setTimeLimit);
  await playTwo(page);
  await expect.poll(() => seconds(clocks(page).last())).toBeLessThan(599);
  const before = await seconds(clocks(page).last());
  const url = page.url();

  await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Games' }).click();
  const card = page.getByRole('link', { name: /Ultimate Tic-Tac-Toe/ });
  await expect(card).toContainText('Game in progress');
  await expect(card).toContainText('Player 1 against Player 2');
  await card.click();
  await expect(page).toHaveURL(url);
  await expect(moves(page)).toHaveCount(2);
  expect(await seconds(clocks(page).last())).toBeLessThanOrEqual(before);

  // The bare Play page offers it, without the setup menu over it.
  await page.goto('/#/game/uttt');
  const panel = page.getByRole('group', { name: 'Game in progress' });
  await expect(panel).toContainText('Player 1 against Player 2, move 3');
  await expect(setupMenu(page)).toHaveCount(0);
  await panel.getByRole('link', { name: 'Continue' }).click();
  await expect(moves(page)).toHaveCount(2);

  // Back shows the panel; its menu does not cover the game when Forward returns.
  await page.goBack();
  await panel.getByRole('button', { name: 'New game' }).click();
  await expect(setupMenu(page)).toContainText('ends the one in progress');
  await page.goForward();
  await expect(setupMenu(page)).toHaveCount(0);
  await expect(moves(page)).toHaveCount(2);
});

test('an unfinished turn of A Code of Ice and Fire survives a reload', async ({ page }) => {
  await open(page, '/#/game/ice-and-fire');
  await startGame(page, 'Human vs human');
  const actions = page.getByRole('list', { name: 'Actions of this turn' }).getByRole('listitem');
  const map = page.getByRole('application', { name: /^Turn editor map/ });
  await map.focus();
  await map.press('ArrowRight');
  await map.press('Enter');
  await page.keyboard.press('1');
  await expect(actions).toHaveCount(1);
  // The next player's turn: the first turn's draft has the key a page with no game has.
  await page.getByRole('button', { name: 'End turn' }).first().click();
  await expect(page.locator('.turn-panel h3', { hasText: 'Your turn as Blue' })).toBeAttached();
  await expect(actions).toHaveCount(0);
  await map.focus();
  await map.press('ArrowLeft');
  await map.press('Enter');
  await page.keyboard.press('1');
  await expect(actions).toHaveCount(1);
  const text = await actions.first().innerText();
  await page.reload();
  await expect(actions).toHaveCount(1);
  await expect(actions.first()).toHaveText(text, { useInnerText: true });
  await expect(page.getByRole('button', { name: 'End turn' }).first()).toBeEnabled();
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 390, height: 664 }, hasTouch: true });

  test('the menu closed by a move takes no Back gesture', async ({ page }) => {
    // Counts the watchers for the Back gesture that are waiting.
    await page.addInitScript(`{
      const Watcher = window.CloseWatcher;
      window.watching = new Set();
      window.CloseWatcher = class extends Watcher {
        constructor() {
          super();
          window.watching.add(this);
          this.addEventListener('close', () => window.watching.delete(this));
        }
        destroy() {
          window.watching.delete(this);
          super.destroy();
        }
      };
    }`);
    await open(page, '/#/game/uttt');
    // A first game measures the bot's speed. Said to be 20 times faster, the bot then takes about
    // two seconds a move: time to open the menu.
    await startGame(page, 'Human vs bot');
    await expect(cells(page).first()).toBeVisible({ timeout: 120_000 });
    await page.evaluate(`{
      const speeds = JSON.parse(localStorage.getItem('studio.speed.v1'));
      for (const release in speeds) speeds[release] *= 20;
      localStorage.setItem('studio.speed.v1', JSON.stringify(speeds));
    }`);
    await page.goto('/#/game/uttt');
    await page.getByRole('group', { name: 'Game in progress' }).getByRole('button').click();
    await startGame(page, 'Human vs bot');
    await expect(cells(page).first()).toBeVisible({ timeout: 60_000 });
    const waiting = () => page.evaluate<number>('window.watching.size');
    const options = page.getByRole('button', { name: 'Options' });
    await cells(page).first().click();
    await options.click();
    await expect(options).toHaveAttribute('aria-expanded', 'true');
    await expect.poll(waiting).toBe(1);
    // The bot moves: the menu closes, and Back is the page's again.
    await expect(options).toHaveAttribute('aria-expanded', 'false', { timeout: 30_000 });
    await expect.poll(waiting).toBe(0);
  });

  test('the menu of a game left with it open is closed on the way back', async ({ page }) => {
    await open(page, '/#/game/uttt');
    await startGame(page, 'Human vs human');
    const options = page.getByRole('button', { name: 'Options' });
    await options.click();
    await expect(options).toHaveAttribute('aria-expanded', 'true');
    await page.goto('/#/game/uttt');
    await expect(page.getByRole('group', { name: 'Game in progress' })).toBeVisible();
    await page.goBack();
    await expect(cells(page).first()).toBeVisible();
    await expect(options).toHaveAttribute('aria-expanded', 'false');
  });
});

test('the address of a game this browser does not have says so', async ({ page }) => {
  await open(page, '/#/game/uttt/deadbeef');
  await expect(page.getByRole('alert')).toHaveText('This game is no longer in this browser.');
  await expect(page.getByRole('link', { name: 'History' }).last()).toBeVisible();
  await page.getByRole('link', { name: 'New game' }).click();
  await expect(setupMenu(page)).toBeVisible();
});

test('a game that could not be kept makes the page ask before it is left', async ({ page }) => {
  await open(page, '/#/game/uttt');
  await page.evaluate(`{
    const set = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, value) {
      if (key.startsWith('studio.session.')) throw new Error('full');
      set.call(this, key, value);
    };
  }`);
  await startGame(page, 'Human vs human');
  await playTwo(page);
  const asked = await page.evaluate<boolean>(`{
    const event = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(event);
    event.defaultPrevented;
  }`);
  expect(asked).toBe(true);
});

/** Refuses the page's requests for `name`, until `allow`: the service worker hides them from routes. */
async function refuse(page: Page, name: string): Promise<void> {
  await page.addInitScript(`{
    const original = window.fetch.bind(window);
    window.fetch = (input, init) => {
      const url = input instanceof Request ? input.url : String(input);
      const allowed = sessionStorage.getItem('test.allow') === 'yes';
      return !allowed && url.endsWith(${JSON.stringify(name)})
        ? Promise.reject(new TypeError('Failed to fetch'))
        : original(input, init);
    };
  }`);
}

const allow = (page: Page) => page.evaluate("sessionStorage.setItem('test.allow', 'yes')");

test('rules that do not load are said on both pages, and tried again', async ({ page }) => {
  await refuse(page, '/wasm/rules.wasm');
  await open(page, '/#/');
  await expect(page.getByRole('alert')).toContainText('The games could not be loaded');
  await expect(page.getByRole('alert')).not.toContainText('build-studio-wasm');
  await page.goto('/#/game/uttt');
  await expect(page.getByRole('alert')).toContainText('The game could not be loaded');
  await allow(page);
  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(setupMenu(page)).toBeVisible();
});

test('a bot that does not load can be tried again', async ({ page }) => {
  test.setTimeout(180_000);
  await refuse(page, '/uttt-v001.wasm');
  await open(page, '/#/game/uttt');
  await startGame(page, 'Human vs bot', fastBot);
  await expect(page.getByRole('alert')).toContainText('cannot load uttt-v001');
  await expect(page.getByRole('button', { name: 'New game' }).first()).toBeVisible();
  await allow(page);
  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(cells(page).first()).toBeVisible({ timeout: 120_000 });
});

test('the setup menu: the last choices, no sideways scroll, Start in view and Tab inside', async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 568 });
  await open(page, '/#/game/uttt');
  const menu = setupMenu(page);
  const start = menu.getByRole('button', { name: 'Start' });
  for (const mode of ['Human vs bot', 'Bot vs bot'] as const) {
    await chooseMode(menu, mode);
    await expect(menu).toContainText('Older releases play weaker.');
    for (const size of [
      { width: 320, height: 568 },
      { width: 844, height: 390 },
    ]) {
      await page.setViewportSize(size);
      const wide = await menu
        .locator('.body')
        .evaluate((body) => body.scrollWidth - body.clientWidth);
      expect(wide).toBeLessThanOrEqual(0);
      await expect(start).toBeInViewport({ ratio: 1 });
    }
  }
  // Tab goes round the menu.
  await start.focus();
  await page.keyboard.press('Tab');
  await expect(menu.getByRole('button', { name: 'Close' })).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(start).toBeFocused();

  await menu.getByLabel('X (moves first)').selectOption('uttt-v002');
  await start.click();
  await expect(page.getByTestId('result')).toBeVisible({ timeout: 120_000 });
  await page.reload();
  await page.getByRole('button', { name: 'Options' }).click();
  await page.getByRole('button', { name: 'New game' }).filter({ visible: true }).first().click();
  await expect(menu.getByRole('button', { name: 'Bot vs bot' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await expect(menu.getByLabel('X (moves first)')).toHaveValue('uttt-v002');
});

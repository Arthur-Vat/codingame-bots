import { expect, test, type Page } from '@playwright/test';
import { open } from './iceAndFire';

// Playing a turn of A Code of Ice and Fire: what can be done, the upkeep and the danger of debt,
// Take back, the list of actions, the keyboard and a theme that cannot be loaded.

const PHONE = { viewport: { width: 390, height: 664 }, hasTouch: true };

async function twoHumans(page: Page) {
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog.getByRole('button', { name: 'Human vs human' }).click();
  await dialog.getByRole('button', { name: 'Start' }).click();
  const panel = page.getByRole('region', { name: 'Your turn' });
  await expect(panel).toBeVisible({ timeout: 60_000 });
  return panel;
}

const map = (page: Page) => page.getByRole('application', { name: /^Turn editor map/ });
const cell = (page: Page, x: number, y: number) => map(page).locator(`[data-cell="${x},${y}"]`);
const choices = (page: Page, x: number, y: number) =>
  page.getByRole('group', { name: `Actions at ${x}, ${y}` }).filter({ visible: true });
const actions = (page: Page) =>
  page.getByRole('list', { name: 'Actions of this turn' }).getByRole('listitem');

async function train(page: Page, level: number, x: number, y: number) {
  await cell(page, x, y).click();
  await choices(page, x, y)
    .getByRole('button', { name: new RegExp(`^Level ${level} at`) })
    .click();
}

/** Answers the question of an empty turn, not so soon that it would be a double click. */
async function passTurn(page: Page) {
  const sure = page.getByRole('button', { name: 'End turn with no action?' });
  await expect(sure).toBeVisible();
  await page.waitForTimeout(260);
  await sure.click();
}

/** Ends a turn: one with no action to send asks for a second press. */
async function endTurn(page: Page) {
  const end = page.getByRole('button', { name: 'End turn' });
  await expect(end).toBeEnabled();
  const sent = await page.locator('.turn-list .accepted').count();
  await end.click();
  if (sent === 0) await passTurn(page);
}

/** Ends the turn, and the opponent's with no action. */
async function endBoth(page: Page, mine = 'Red', other = 'Blue') {
  // A phone does not show the heading.
  const heading = (side: string) =>
    page.locator('.turn-panel h3', { hasText: `Your turn as ${side}` });
  await endTurn(page);
  await expect(heading(other)).toBeAttached();
  await endTurn(page);
  await expect(heading(mine)).toBeAttached();
}

/** The mouse, or a finger, from cell to cell. */
async function pointerOf(page: Page, finger: boolean) {
  const middle = async (x: number, y: number) => {
    const box = (await cell(page, x, y).boundingBox())!;
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };
  if (!finger) {
    return {
      down: async (x: number, y: number) => {
        const at = await middle(x, y);
        await page.mouse.move(at.x, at.y);
        await page.mouse.down();
      },
      move: async (x: number, y: number) => {
        const at = await middle(x, y);
        await page.mouse.move(at.x, at.y, { steps: 5 });
      },
      up: () => page.mouse.up(),
    };
  }
  const cdp = await page.context().newCDPSession(page);
  const touch = (
    type: 'touchStart' | 'touchMove' | 'touchEnd',
    ...touchPoints: { x: number; y: number; id: number }[]
  ) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints });
  let from = { x: 0, y: 0, id: 0 };
  return {
    /** A second finger touches a cell, then leaves it, while the first stays at `held`. */
    second: async (held: readonly [number, number], x: number, y: number) => {
      const other = { ...(await middle(x, y)), id: 1 };
      await touch('touchStart', { ...(await middle(...held)), id: 0 }, other);
      await touch('touchEnd', other);
    },
    down: async (x: number, y: number) => {
      from = { ...(await middle(x, y)), id: 0 };
      await touch('touchStart', from);
    },
    move: async (x: number, y: number) => {
      const to = await middle(x, y);
      for (const part of [0.3, 0.6, 1]) {
        await touch('touchMove', {
          x: from.x + (to.x - from.x) * part,
          y: from.y + (to.y - from.y) * part,
          id: 0,
        });
      }
    },
    up: async () => {
      await touch('touchEnd');
    },
  };
}

for (const [name, use] of [
  ['a computer', { viewport: { width: 1366, height: 768 } }],
  ['a phone', PHONE],
] as const) {
  test.describe(`on ${name}`, () => {
    test.use(use);

    test('what can be done is marked, and what cannot says why', async ({ page }) => {
      test.setTimeout(120_000);
      const panel = await twoHumans(page);
      // A cell far from our land opens no choice. The map is random, and about one in a hundred has
      // no land in its middle: take the land nearest to it.
      const [x, y] = (await map(page)
        .locator('image.tile[href*="ground-neutral"]')
        .evaluateAll((tiles) => {
          const at = tiles.map((t) => [Number(t.getAttribute('x')), Number(t.getAttribute('y'))]);
          const away = ([x, y]: number[]) => Math.abs(x! - 5.5) + Math.abs(y! - 5.5);
          return at.sort((a, b) => away(a) - away(b))[0]!;
        })) as [number, number];
      await cell(page, x, y).click();
      await expect(panel.locator('.guide').first()).toHaveText(
        `Nothing to do at (${x}, ${y}): train on land joined to your HQ, or next to it.`,
      );
      await expect(choices(page, x, y)).toHaveCount(0);

      await train(page, 1, 1, 0);
      // A unit just trained does not move before the next turn.
      await cell(page, 1, 0).click();
      await expect(panel.locator('.guide').first()).toHaveText(
        'Nothing to do at (1, 0): this unit has no move left this turn.',
      );
      await train(page, 1, 0, 1);
      // The gold is gone: said, with no choice to press.
      await cell(page, 1, 1).click();
      await expect(panel.locator('.guide').first()).toHaveText(
        'Not enough gold to train or build at (1, 1).',
      );
      await endBoth(page);

      // The selected unit's cells are marked, and none without a selection.
      const targets = map(page).locator('.target');
      await expect(targets).toHaveCount(0);
      await cell(page, 1, 0).click();
      await expect(targets.first()).toBeVisible();
      await cell(page, 1, 0).click();
      await expect(targets).toHaveCount(0);

      // A void cell keeps the selection; a farther one is a step towards it.
      await cell(page, 1, 0).click();
      // One map in 2,000 or so is all land.
      const hollow = await map(page)
        .locator('image.tile[href*="ground-void"]')
        .evaluateAll((tiles) =>
          tiles.map((tile) => `${tile.getAttribute('x')},${tile.getAttribute('y')}`).at(0),
        );
      if (hollow) await map(page).locator(`[data-cell="${hollow}"]`).click();
      await expect(targets.first()).toBeVisible();
      await expect(actions(page)).toHaveCount(0);
      await cell(page, 11, 11).click();
      await expect(actions(page)).toHaveCount(1);
    });

    test('a unit is dragged to a cell it can reach, and goes back from another', async ({
      page,
    }) => {
      test.setTimeout(120_000);
      const panel = await twoHumans(page);
      await train(page, 1, 1, 0);
      await endBoth(page);
      const pointer = await pointerOf(page, name === 'a phone');
      const targets = map(page).locator('.target');
      const lifted = map(page).locator('.lifted-unit');
      const unit = map(page).locator('.unit');
      const home = await unit.getAttribute('style');

      // Held over the map: the cells it can reach are framed, and nothing is played yet.
      await pointer.down(1, 0);
      await pointer.move(5, 5);
      await expect(lifted).toBeVisible();
      await expect(targets.first()).toBeVisible();
      await pointer.up();
      await expect(lifted).toHaveCount(0);
      await expect(panel.locator('.guide').first()).toHaveText(
        'This unit cannot go to (5, 5): drop it on a bright cell.',
      );
      await expect(actions(page)).toHaveCount(0);
      expect(await unit.getAttribute('style')).toBe(home);

      // It stays selected; let go on one of its cells, it moves there.
      const [x, y] = await targets
        .first()
        .locator('.line')
        .evaluate((line) => [
          Math.floor(Number(line.getAttribute('x'))),
          Math.floor(Number(line.getAttribute('y'))),
        ]);
      await pointer.down(1, 0);
      await pointer.move(x!, y!);
      await expect(map(page).locator('.target.on')).toHaveCount(1);
      await pointer.up();
      await expect(actions(page)).toHaveCount(1);
      await expect(actions(page).first()).toContainText(`(${x}, ${y})`);
      await expect(targets).toHaveCount(0);
      await expect(unit).toHaveAttribute('style', `--at-x: ${x}px; --at-y: ${y}px;`);

      // A press without a move is still a click.
      await page.getByRole('button', { name: 'Undo the last action' }).click();
      await expect(unit).toHaveAttribute('style', home!);
      await cell(page, 1, 0).click();
      await expect(targets.first()).toBeVisible();
    });

    test('Take back undoes an action, asks before a played turn, and Undo follows Clear', async ({
      page,
    }) => {
      test.setTimeout(120_000);
      await twoHumans(page);
      const phone = name === 'a phone';
      const undo = page.getByRole('button', { name: 'Undo the last action' });
      const takeback = page.getByRole('button', {
        name: phone ? 'Take back the last turn' : 'Takeback',
        exact: true,
      });
      await train(page, 1, 1, 0);
      await train(page, 1, 0, 1);
      await undo.click();
      await expect(actions(page)).toHaveCount(1);

      await page.getByRole('button', { name: 'Clear' }).click();
      await expect(actions(page)).toHaveCount(0);
      await page.getByRole('button', { name: 'Bring back the actions cleared' }).click();
      await expect(actions(page)).toHaveCount(1);
      await undo.click();
      await expect(actions(page)).toHaveCount(0);
      await train(page, 1, 1, 0);
      await endBoth(page);

      // Behind an older position the turn's actions are out of sight: Take back leaves them alone.
      await cell(page, 1, 0).click();
      await cell(page, 11, 11).click();
      await expect(actions(page)).toHaveCount(1);
      await expect(undo).toBeEnabled();
      // The page's arrows, not the map's.
      await page.evaluate('document.activeElement?.blur()');
      if (phone) await page.getByRole('button', { name: 'Step back', exact: true }).click();
      else await page.keyboard.press('ArrowLeft');
      await expect(page.locator('.turn-panel')).toHaveCount(0);
      await expect(takeback).toBeDisabled();
      if (phone) await page.getByRole('button', { name: 'Step forward', exact: true }).click();
      else await page.keyboard.press('ArrowRight');
      await expect(actions(page)).toHaveCount(1);
      await undo.click();
      await expect(actions(page)).toHaveCount(0);

      const before = await takeback.boundingBox();
      const others = page.getByRole('button', { name: phone ? 'Step back' : 'Save', exact: true });
      const place = await others.boundingBox();
      await takeback.click();
      const sure = page.getByRole('button', { name: 'Take back turn?' });
      await expect(sure).toBeVisible();
      expect((await sure.boundingBox())!.width).toBe(before!.width);
      expect(await others.boundingBox()).toEqual(place);
      await expect(page.locator('.turn-panel h3', { hasText: 'Your turn as Red' })).toBeAttached();
      await sure.click();
      await expect(page.locator('.turn-panel h3', { hasText: 'Your turn as Blue' })).toBeAttached();
    });

    test('the levels show their upkeep, and debt is warned of and then said', async ({ page }) => {
      test.setTimeout(180_000);
      const panel = await twoHumans(page);
      await train(page, 1, 1, 0);
      await endBoth(page);
      await endBoth(page);
      // Turns of waiting fill the purse for a level 3, whose upkeep the land cannot pay.
      for (let i = 0; i < 30; i++) {
        await cell(page, 0, 1).click();
        const third = choices(page, 0, 1).getByRole('button', { name: /^Level 3/ });
        if ((await third.count()) > 0 && (await third.isEnabled())) break;
        await endBoth(page);
      }
      const third = choices(page, 0, 1).getByRole('button', { name: /^Level 3 at 0, 1: 30 gold/ });
      await expect(third).toContainText(name === 'a phone' ? '−20/turn' : 'upkeep 20');
      if (name === 'a phone') await expect(third).toContainText('L3');
      await third.click();
      const warning = panel.locator('.debt');
      await expect(warning).toContainText('all your units die next turn');
      const end = await page.getByRole('button', { name: 'End turn' }).boundingBox();
      const box = await map(page).boundingBox();
      const said = await warning.boundingBox();
      const height = page.viewportSize()!.height;
      expect(box!.y + box!.height).toBeLessThanOrEqual(height);
      expect(end!.y + end!.height).toBeLessThanOrEqual(height);
      expect(said!.y + said!.height).toBeLessThanOrEqual(height);
      // Several turns may pass before the purse is empty.
      for (let i = 0; i < 8; i++) {
        await endBoth(page);
        if (await panel.getByText('Your gold ran out: all your units died.').isVisible()) break;
      }
      await expect(panel.getByText('Your gold ran out: all your units died.')).toBeVisible();
      // With no army left there is nothing more to warn of.
      await expect(panel.getByText('all your units die next turn')).toHaveCount(0);
    });
  });
}

test.describe('with two fingers on a phone', () => {
  test.use(PHONE);
  test('the second finger does not touch the unit the first one drags', async ({ page }) => {
    test.setTimeout(120_000);
    await twoHumans(page);
    await train(page, 1, 1, 0);
    await endBoth(page);
    const { down, move, second, up } = await pointerOf(page, true);
    await down(1, 0);
    await move(1, 1);
    await expect(map(page).locator('.lifted-unit')).toBeVisible();
    await second!([1, 1], 6, 6);
    await expect(map(page).locator('.lifted-unit')).toBeVisible();
    await up();
    await expect(map(page).locator('.lifted-unit')).toHaveCount(0);
    await expect(actions(page)).toHaveCount(1);
  });
});

test('Escape gives up a drag, with the button still down', async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await twoHumans(page);
  await train(page, 1, 1, 0);
  await endBoth(page);
  const pointer = await pointerOf(page, false);
  await pointer.down(1, 0);
  await pointer.move(1, 1);
  await expect(map(page).locator('.lifted-unit')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(map(page).locator('.lifted-unit')).toHaveCount(0);
  await pointer.move(2, 2);
  await expect(map(page).locator('.lifted-unit')).toHaveCount(0);
  await pointer.up();
  await expect(map(page).locator('.target')).toHaveCount(0);
  await expect(actions(page)).toHaveCount(0);
  await expect(choices(page, 2, 2)).toHaveCount(0);
});

test('the actions of a turn stay on the board as it ends', async ({ page }) => {
  test.setTimeout(120_000);
  await twoHumans(page);
  const turn = (side: string) =>
    page.locator('.turn-panel h3', { hasText: `Your turn as ${side}` });
  // From the second turn on, the board also has the actions of the turn before.
  for (const [side, x, y, next] of [
    ['Red', 1, 0, 'Blue'],
    ['Blue', 10, 11, 'Red'],
    ['Red', 0, 1, 'Blue'],
    ['Blue', 11, 10, 'Red'],
  ] as const) {
    await train(page, 1, x, y);
    await expect(actions(page)).toHaveCount(1);
    // The training's own fade is over.
    await page.waitForTimeout(400);
    await page.evaluate(`{
      const map = document.querySelector('.iaf-svg');
      const count = () => map.querySelectorAll('.units .unit').length;
      const ended = { units: count(), fewest: count(), faded: 0 };
      window.ended = ended;
      const seen = new MutationObserver(() => { ended.fewest = Math.min(ended.fewest, count()); });
      seen.observe(map, { childList: true, subtree: true });
      map.addEventListener('animationstart', (event) => {
        if (event.target.closest('.units .unit') !== null) ended.faded += 1;
      });
    }`);
    await page.getByRole('button', { name: 'End turn' }).click();
    await expect(turn(next), `${side}'s turn has ended`).toBeAttached();
    await page.waitForTimeout(300);
    const ended = await page.evaluate<{ units: number; fewest: number; faded: number }>(
      'window.ended',
    );
    expect(ended.units, side).toBeGreaterThan(0);
    expect(ended, side).toEqual({ units: ended.units, fewest: ended.units, faded: 0 });
  }
});

test('End turn stays where it is as actions come', async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await twoHumans(page);
  const end = page.getByRole('button', { name: 'End turn' });
  const place = await end.boundingBox();
  // A refusal, or a line of help, above or below, does not move it.
  await cell(page, 0, 0).click();
  expect(await end.boundingBox()).toEqual(place);
  await train(page, 1, 1, 0);
  await train(page, 1, 0, 1);
  expect(await end.boundingBox()).toEqual(place);
  // The page fits the screen: nothing scrolls it.
  expect(await page.locator('html').evaluate((html) => html.scrollHeight)).toBe(768);
});

test('on every phone the choices of a cell stay whole under the warning of debt', async ({
  page,
}) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const panel = await twoHumans(page);
  const gold = async () =>
    Number(/Gold (\d+)/.exec((await panel.locator('.money').textContent())!)![1]);
  // Enough for a level 3, and then for a level 1.
  while ((await gold()) < 43) await endBoth(page);
  await train(page, 3, 1, 0);
  await cell(page, 0, 1).click();
  await expect(panel.locator('.debt')).toBeVisible();
  // The last two with wide letters, as some phones' fonts have: the warning takes a third line.
  for (const [width, height, wide] of [
    [320, 568],
    [360, 640],
    [390, 664],
    [667, 375],
    [740, 310],
    [844, 390],
    [320, 568, true],
    [740, 310, true],
  ] as const) {
    await page.setViewportSize({ width, height });
    if (wide) await page.addStyleTag({ content: '.turn-panel { letter-spacing: 1.5px; }' });
    await expect(choices(page, 0, 1).locator('.btn').first()).toBeVisible();
    const box = async (selector: string) =>
      (await page.locator(selector).filter({ visible: true }).all()).map(
        async (element) => (await element.boundingBox())!,
      );
    const room = async () => {
      const [row] = await Promise.all(await box('.picker-row'));
      const [debt] = await Promise.all(await box('.turn-panel .debt'));
      const others = await Promise.all(await box('.phone-bar, .player, .iaf-map'));
      const over = others.filter(
        (other) =>
          other.x < row!.x + row!.width - 1 &&
          other.x + other.width > row!.x + 1 &&
          other.y < row!.y + row!.height - 1 &&
          other.y + other.height > row!.y + 1,
      );
      return { over: over.length, warned: debt!.y + debt!.height <= row!.y + 1 };
    };
    await expect
      .poll(room, { message: `${width}x${height}${wide ? ', wide letters' : ''}` })
      .toEqual({ over: 0, warned: true });
  }
});

test.describe('on a phone, a long turn', () => {
  test.use(PHONE);

  test('keeps the newest action in view', async ({ page }) => {
    test.setTimeout(180_000);
    await twoHumans(page);
    await train(page, 1, 1, 0);
    await train(page, 1, 0, 1);
    await endBoth(page);
    // Seven refused moves of two units, each replacing that unit's last, then other actions.
    for (let i = 0; i < 3; i++) {
      for (const from of ['1,0', '0,1']) {
        await map(page).locator(`[data-cell="${from}"]`).click();
        await cell(page, 0, 0).click();
      }
    }
    await expect(actions(page)).toHaveCount(2);
    for (let i = 0; i < 60; i++) await endBoth(page);
    for (const [x, y] of [
      [2, 0],
      [1, 1],
      [0, 2],
      [3, 0],
      [2, 1],
      [1, 2],
      [0, 3],
    ] as const) {
      await cell(page, x, y).click();
      const first = choices(page, x, y).getByRole('button', { name: /^Level 1/ });
      if ((await first.count()) > 0 && (await first.isEnabled())) await first.click();
    }
    const count = await actions(page).count();
    expect(count).toBeGreaterThanOrEqual(5);
    // They are one row, which slides sideways.
    const tops = await actions(page).evaluateAll((items) =>
      items.map((item) => Math.round(item.getBoundingClientRect().top)),
    );
    expect(new Set(tops).size).toBe(1);
    const inView = () =>
      actions(page)
        .last()
        .evaluate((item) => {
          const own = item.getBoundingClientRect();
          const list = item.parentElement!.getBoundingClientRect();
          return (
            own.top >= list.top - 1 &&
            own.bottom <= list.bottom + 1 &&
            own.left >= list.left - 1 &&
            own.right <= list.right + 1
          );
        });
    await expect.poll(inView).toBe(true);
    // And while a cell's choices take part of the room.
    await cell(page, 0, 1).click();
    await expect.poll(inView).toBe(true);
  });
});

test('a whole turn with the keyboard alone', async ({ page }) => {
  test.setTimeout(120_000);
  await twoHumans(page);
  const news = page.getByTestId('picker-news');
  await map(page).focus();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Enter');
  await expect(news).toHaveText('Actions at 1, 0: Level 1, Level 2.');
  const focused = page.locator(':focus');
  await expect(focused).toHaveAccessibleName(/^Level 1 at 1, 0/);
  await page.keyboard.press('ArrowDown');
  await expect(focused).toHaveAccessibleName(/^Level 2 at 1, 0/);
  await page.keyboard.press('Escape');
  await expect(map(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(focused).toHaveAccessibleName(/^Level 1 at 1, 0/);
  await page.keyboard.press('Enter');
  await expect(actions(page)).toHaveCount(1);
  await expect(map(page)).toBeFocused();
  const end = page.getByRole('button', { name: 'End turn' });
  // Disabled while the action's preview is computed: it cannot take the focus yet.
  await expect(end).toBeEnabled();
  await end.focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('.turn-panel h3', { hasText: 'Your turn as Blue' })).toBeAttached();
  await expect(map(page)).toBeFocused();
  await expect(page.getByTestId('turn-news')).toHaveText('Red: 1 action. Turn 1, your turn.');

  // The focus comes back to the map from a closed picker, by its button or by an undo.
  await page.keyboard.press('ArrowLeft');
  await expect(map(page)).toBeFocused();
  await train(page, 1, 10, 11);
  await cell(page, 11, 10).click();
  const row = choices(page, 11, 10);
  await row.getByRole('button', { name: 'Close the actions' }).focus();
  await page.keyboard.press('Enter');
  await expect(row).toHaveCount(0);
  await expect(map(page)).toBeFocused();
  await cell(page, 11, 10).click();
  await row.getByRole('button', { name: 'Close the actions' }).focus();
  await page.keyboard.press('Backspace');
  await expect(actions(page)).toHaveCount(0);
  await expect(map(page)).toBeFocused();

  // And after a turn taken back, and on the board once the game is over.
  const takeback = page.getByRole('button', { name: 'Takeback', exact: true });
  await takeback.focus();
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await expect(page.locator('.turn-panel h3', { hasText: 'Your turn as Red' })).toBeAttached();
  await expect(map(page)).toBeFocused();
  await page.getByRole('button', { name: 'Resign' }).focus();
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('board-slot').filter({ visible: true })).toBeFocused();
});

test.describe('offline', () => {
  test.use({ serviceWorkers: 'block' });

  /** Without the service worker, so that the drawings can be kept from the page; the headers it
      adds are then added here. */
  const without = (page: Page, lost: (url: string) => boolean) =>
    page.route('**/*', async (route) => {
      if (route.request().resourceType() !== 'document') {
        return lost(route.request().url()) ? route.abort() : route.continue();
      }
      const response = await route.fetch();
      await route.fulfill({
        response,
        headers: {
          ...response.headers(),
          'cross-origin-opener-policy': 'same-origin',
          'cross-origin-embedder-policy': 'require-corp',
        },
      });
    });

  test('a drawing that cannot be loaded at first is said, with no old theme', async ({ page }) => {
    test.setTimeout(120_000);
    let lost = true;
    await without(page, (url) => lost && url.includes('unit-ice-3'));
    await twoHumans(page);
    const said = page.locator('.iaf-theme-lost').filter({ visible: true });
    await expect(said).toHaveText('Some drawings could not be loaded. They are asked for again.');
    lost = false;
    await expect(said).toHaveCount(0, { timeout: 15_000 });
  });

  test('a theme that cannot be loaded leaves the old one on the board', async ({ page }) => {
    test.setTimeout(120_000);
    let lost = false;
    await without(page, (url) => lost && url.endsWith('.svg'));
    await twoHumans(page);
    const board = page.locator('.iaf').filter({ visible: true });
    await expect(board).toHaveAttribute('data-pieces', 'lava');
    await page.getByRole('button', { name: 'Theme', exact: true }).click();
    const gallery = page.getByRole('dialog', { name: 'Theme' });
    await expect(gallery.locator('img').first()).toBeVisible();
    // The drawings stop coming, as when the network is lost.
    lost = true;
    await gallery
      .getByRole('group', { name: 'Pieces' })
      .getByRole('button', { name: 'Bauhaus' })
      .click();
    await expect(page.locator('.iaf-theme-lost').filter({ visible: true })).toHaveText(
      'This theme could not be loaded. The old one stays until it loads.',
    );
    await expect(board).toHaveAttribute('data-pieces', 'lava');
    lost = false;
    await expect(board).toHaveAttribute('data-pieces', 'bauhaus', { timeout: 15_000 });
    await expect(page.locator('.iaf-theme-lost')).toHaveCount(0);
  });
});

test('a turn without any action takes a second press of End turn, never a window of the browser', async ({
  page,
}) => {
  test.setTimeout(120_000);
  page.on('dialog', () => {
    throw new Error('a window of the browser was opened');
  });
  await twoHumans(page);
  // Start leaves the keyboard on the map.
  await expect(map(page)).toBeFocused();
  const end = page.getByRole('button', { name: 'End turn' });
  const guide = page.locator('.turn-panel .guide').first();
  const blue = page.locator('.turn-panel h3', { hasText: 'Your turn as Blue' });
  await end.click();
  await expect(end).toHaveAccessibleName('End turn with no action?');
  await expect(guide).toHaveText('Nothing is played: press End turn again to pass.');
  // Escape, an action or a few seconds take the question back.
  await page.keyboard.press('Escape');
  await expect(end).toHaveAccessibleName('End turn');
  await end.click();
  await expect(end).toHaveAccessibleName('End turn with no action?');
  await cell(page, 1, 0).click();
  await expect(end).toHaveAccessibleName('End turn');
  await page.keyboard.press('Escape');
  await end.click();
  await expect(end).toHaveAccessibleName('End turn with no action?');
  await expect(end).toHaveAccessibleName('End turn', { timeout: 6000 });
  await expect(blue).toHaveCount(0);

  // Neither a double click nor Enter kept down answers it.
  await end.dblclick();
  await expect(end).toHaveAccessibleName('End turn with no action?');
  await page.keyboard.press('Escape');
  await end.focus();
  for (let i = 0; i < 12; i++) {
    await page.keyboard.down('Enter');
    await page.waitForTimeout(40);
  }
  await page.keyboard.up('Enter');
  await expect(end).toHaveAccessibleName('End turn with no action?');
  await expect(blue).toHaveCount(0);

  await passTurn(page);
  await expect(blue).toBeAttached();
});

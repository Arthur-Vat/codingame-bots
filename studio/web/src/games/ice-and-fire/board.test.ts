import { createElement, Fragment } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { renderers, resultDetails } from '../registry';
import type { RendererProps } from '../registry';
import Board, { type BoardProps, type EditProps } from './Board';
import { trainOptions } from './turn';
import { forgetChosenThemes, setGameTheme } from '../../gameThemes';
import { sample } from './sample';
import { turnPositions } from './steps';
import { game } from './stepsSample';
import { boardThemeOf, groundUrl, pieceUrl, spotUrl, trailColours } from './themes';
import { emptyFrame } from './view';

const props = (extra: Partial<BoardProps> = {}): BoardProps => ({
  frame: sample(),
  interactive: false,
  showCoordinates: true,
  ...extra,
});

const render = (extra: Partial<BoardProps> = {}): string =>
  renderToStaticMarkup(createElement(Board, props(extra)));
const count = (html: string, pattern: RegExp): number => (html.match(pattern) ?? []).length;
/** How many ground images of a board theme's tile. */
const tiles = (html: string, theme: string, name: string): number =>
  count(html, new RegExp(`<image class="tile" href="${groundUrl(theme, name)}"`, 'g'));

describe('Board markup', () => {
  it('describes the board, with the turn and the gold, for a screen reader', () => {
    const html = render();
    expect(html).toContain('role="group"');
    expect(html).toContain(
      'aria-label="A Code of Ice and Fire board, turn 4 / 100, Blue to move, gold 12 red, 7 blue',
    );
  });

  it('draws a ground image for every cell, a void cell included, from the default board', () => {
    const html = render();
    expect(html).toContain('data-board="scandinavian"');
    expect(count(html, /<image class="tile"/g)).toBe(144);
    expect(tiles(html, 'scandinavian', 'ground-void')).toBe(1);
    expect(tiles(html, 'scandinavian', 'ground-neutral')).toBe(144 - 1 - 4 - 2);
    expect(tiles(html, 'scandinavian', 'ground-mine-spot')).toBe(2);
    expect(tiles(html, 'scandinavian', 'ground-fire')).toBe(2);
    expect(tiles(html, 'scandinavian', 'ground-fire-cut-off')).toBe(1);
    expect(tiles(html, 'scandinavian', 'ground-ice')).toBe(1);
    expect(tiles(html, 'scandinavian', 'ground-ice-cut-off')).toBe(0);
    expect(count(html, /preserveAspectRatio="none"/g)).toBe(144);
  });

  it('draws a bare map of 144 neutral tiles for the empty frame, and nothing on it', () => {
    const html = render({ frame: emptyFrame() });
    expect(tiles(html, 'scandinavian', 'ground-neutral')).toBe(144);
    expect(count(html, /class="unit /g)).toBe(0);
    expect(count(html, /class="building /g)).toBe(0);
    expect(html).toContain('turn 1 / 100');
    expect(html).not.toContain('class="last"');
    expect(html).not.toContain('NaN');
  });

  it('mirrors the tiles of a board theme that asks for it on some cells, and no other', () => {
    try {
      setGameTheme('ice-and-fire', 'board', 'japanese');
      const mirrors = count(render(), /transform="matrix\(-1 0 0 1 /g);
      expect(mirrors).toBeGreaterThan(40);
      expect(mirrors).toBeLessThan(104);
      setGameTheme('ice-and-fire', 'board', 'bauhaus');
      expect(count(render(), /matrix\(-1/g)).toBe(0);
    } finally {
      forgetChosenThemes();
    }
  });

  it('draws mine spots that hold no mine, with a title', () => {
    const frame = sample();
    frame.buildings.push({ owner: 0, kind: 'mine', x: 3, y: 3 });
    const html = render({ frame });
    expect(html).toContain('Mine spot at 8,8');
    expect(html).not.toContain('Mine spot at 3,3');
  });

  it('keeps a small mark on an owned mine spot without a mine, and none on a neutral one', () => {
    const frame = sample();
    expect(count(render({ frame }), /class="spot"/g)).toBe(0);
    frame.owner[3]![3] = 0;
    frame.active[3]![3] = true;
    const html = render({ frame });
    expect(count(html, /class="spot"/g)).toBe(1);
    expect(html).toContain('Mine spot at 3,3');
    frame.buildings.push({ owner: 0, kind: 'mine', x: 3, y: 3 });
    expect(count(render({ frame }), /class="spot"/g)).toBe(0);
  });

  it('draws an HQ, a mine and a tower as the chosen theme’s pieces, by owner', () => {
    const frame = sample();
    frame.buildings.push(
      { owner: 0, kind: 'mine', x: 3, y: 3 },
      { owner: 1, kind: 'tower', x: 10, y: 10 },
    );
    const html = render({ frame });
    expect(html).toContain('data-pieces="lava"');
    expect(html).toContain('Red HQ at 0,0');
    expect(html).toContain('Blue HQ at 11,11');
    expect(html).toContain('Red mine at 3,3');
    expect(html).toContain('Blue tower at 10,10');
    for (const name of ['hq-fire', 'hq-ice', 'mine-fire', 'tower-ice']) {
      expect(count(html, new RegExp(`<image href="${pieceUrl('lava', name)}"`, 'g')), name).toBe(1);
    }
    expect(count(html, /class="building /g)).toBe(4);
  });

  it('draws a unit as the piece of its owner and level', () => {
    const html = render();
    expect(count(html, /class="unit /g)).toBe(2);
    expect(html).toContain('Red unit level 1 at 1,0');
    expect(html).toContain('Blue unit level 3 at 11,10');
    expect(html).toContain(`<image href="${pieceUrl('lava', 'unit-fire-1')}"`);
    expect(html).toContain(`<image href="${pieceUrl('lava', 'unit-ice-3')}"`);
  });

  it('fades a unit on a cut-off cell of its owner, and says when it dies', () => {
    expect(render()).not.toContain('doomed');
    const frame = sample();
    frame.units.push({ id: 7, owner: 0, level: 2, x: 0, y: 2 }); // (0, 2) is red's, cut off
    const html = render({ frame });
    expect(count(html, /class="unit r doomed"/g)).toBe(1);
    expect(html).toContain(
      'Red unit level 2 at 0,2, cut off, dies at the start of Red&#x27;s turn',
    );
  });

  it('draws the chosen themes, and the default for a stored id it does not know', () => {
    try {
      setGameTheme('ice-and-fire', 'pieces', 'storybook');
      setGameTheme('ice-and-fire', 'board', 'japanese');
      const html = render();
      expect(html).toContain('data-pieces="storybook"');
      expect(html).toContain('data-board="japanese"');
      expect(html).toContain(pieceUrl('storybook', 'unit-ice-3'));
      expect(html).not.toContain(pieceUrl('lava', 'unit-ice-3'));
      expect(tiles(html, 'japanese', 'ground-void')).toBe(1);
      // An id outside the lists is refused, never used to build a URL.
      setGameTheme('ice-and-fire', 'pieces', '../../x');
      expect(render()).toContain('data-pieces="storybook"');
    } finally {
      forgetChosenThemes();
    }
    expect(render()).toContain('data-pieces="lava"');
  });

  it('draws up to a unit on every cell', () => {
    const frame = sample();
    frame.units = Array.from({ length: 144 }, (_, id) => ({
      id,
      owner: (id % 2) as 0 | 1,
      level: (1 + (id % 3)) as 1 | 2 | 3,
      x: id % 12,
      y: Math.floor(id / 12),
    }));
    expect(count(render({ frame }), /class="unit /g)).toBe(144);
  });

  it('shows the last turn: a streak per move, a tinted cell per training and building, a faded piece per removal', () => {
    const html = render();
    expect(count(html, /class="move"/g)).toBe(1);
    expect(html).toContain('Moved from 0,0 to 1,0');
    expect(count(html, /class="trained"/g)).toBe(1);
    expect(html).toContain('Trained level 1 unit at 0,1');
    expect(count(html, /class="built"/g)).toBe(1);
    expect(html).toContain('Built mine at 3,3');
    expect(count(html, /class="removed b"/g)).toBe(1);
    expect(html).toContain('Blue unit level 2 removed at 5,5');
    expect(count(html, /class="emptied"/g)).toBe(1);
  });

  it('draws what a side trained and built in its own tint, by the board', () => {
    const tint = (seat: 0 | 1) => {
      const frame = sample();
      frame.last!.seat = seat;
      const html = render({ frame });
      const paints = [
        ...html.matchAll(/class="(?:trained|built|outline)"[^>]* (?:fill|stroke)="([^"]+)"/g),
      ].map((m) => m[1]);
      expect(paints).toHaveLength(4);
      return new Set(paints);
    };
    const { r, b } = trailColours(boardThemeOf('scandinavian'));
    expect(tint(0)).toEqual(new Set([r]));
    expect(tint(1)).toEqual(new Set([b]));
  });

  it('shows no last turn marks in frame 0', () => {
    const html = render({ frame: { ...sample(), last: null } });
    expect(count(html, /class="(move|trained|built|emptied|removed )/g)).toBe(0);
  });

  it('draws no streak for a move that stays in its cell', () => {
    const frame = sample();
    frame.last!.moved = [{ id: 1, from: [2, 2], to: [2, 2] }];
    expect(count(render({ frame }), /class="move"/g)).toBe(0);
  });

  it("draws the streak from the cell left, in the colour of the unit's side for the board", () => {
    const frame = sample(); // Red's unit 1 went from (0, 0) to (1, 0).
    frame.last!.moved.push({ id: 2, from: [11, 11], to: [11, 10] });
    const html = render({ frame });
    const fills = [...html.matchAll(/<rect[^>]* fill="url\(#(\w+)([rb])\)"/g)].map((m) => m[2]);
    expect(fills).toEqual(['r', 'b']);
    expect(html).toContain('translate(0.5 0.8) rotate(0)');
    expect(html).toContain('translate(11.5 11.8) rotate(-90)');
    // Two boards on a page do not share a gradient: a hidden one paints nothing.
    const two = renderToStaticMarkup(
      createElement(Fragment, null, createElement(Board, props()), createElement(Board, props())),
    );
    const ids = [...two.matchAll(/<linearGradient id="(\w+)"/g)].map((m) => m[1]);
    expect(new Set(ids).size).toBe(4);
  });

  it("marks an owned mine spot with the board's own drawing where it has one", () => {
    const frame = sample();
    frame.owner[8]![8] = 0; // (8, 8) is a mine spot.
    frame.active[8]![8] = true;
    expect(render({ frame })).toMatch(/class="spot"[^>]*><title>[^<]*<\/title><path /);
    try {
      setGameTheme('ice-and-fire', 'board', 'klimt');
      expect(render({ frame })).toMatch(
        new RegExp(`class="spot"[^>]*><title>[^<]*</title><image href="${spotUrl('klimt')}"`),
      );
    } finally {
      forgetChosenThemes();
    }
  });

  it('shows both seats: gold, a signed income and military power', () => {
    const html = render();
    expect(html).toContain('>12 gold<');
    expect(html).toContain('>+5<');
    expect(html).toContain('>-2<');
    expect(html).toContain('>power 1<');
    expect(html).toContain('>power 3<');
    expect(html).toContain('>turn 4 / 100<');
    expect(html).toContain('>Blue to move<');
  });

  it('shows the last answer, whole in the title', () => {
    const frame = sample();
    const long = 'MOVE 1 11 11;'.repeat(30);
    frame.last!.answer = long;
    const html = render({ frame });
    expect(html).toContain(`title="Red: ${long}"`);
    expect(html).toContain(`>Red: ${long}</div>`);
  });

  it('keeps a line for the answer in frame 0, without a title', () => {
    const html = render({ frame: { ...sample(), last: null } });
    expect(html).toContain('<div class="iaf-answer"></div>');
  });

  it('says the game is over when it is', () => {
    const over = { ...sample(), to_move: null, result: { winner: 0 as const, end: 'hq' as const } };
    const html = render({ frame: over });
    expect(html).toContain('>Game over<');
    expect(html).not.toContain('to move');
  });

  it('keeps the coordinates whether they are shown or not, x along the top and y down the side', () => {
    const shown = render({ showCoordinates: true });
    const hidden = render({ showCoordinates: false });
    for (const html of [shown, hidden]) {
      expect(count(html, /class="coord"/g)).toBe(24);
      expect(html).toContain('class="coord" x="11.5" y="-0.4">11<');
      expect(html).toContain('class="coord" x="-0.45" y="11.5">11<');
    }
    expect(shown).not.toContain('coords-off');
    expect(hidden).toContain('coords-off');
  });

  it('takes the shell props and ignores them: no buttons, no roles to click', () => {
    const html = render({
      interactive: true,
      onAction: () => undefined,
    });
    expect(count(html, /<button/g)).toBe(0);
    expect(html).toBe(render());
  });
});

/** The overlays of a markup, which no theme changes. */
const overlays = (html: string): string[] =>
  [...html.matchAll(/<g class="hatches">.*?<\/g>(?=<g class="outlines")/g)].map((m) => m[0]);

describe('the mark that does not depend on the theme', () => {
  it('hatches the owned cells cut off from their HQ, and no active or neutral one', () => {
    const html = render();
    expect(count(html, /class="hatch /g)).toBe(1);
    expect(html).toContain('class="hatch r"');
    const frame = sample();
    frame.active[2]![0] = true;
    expect(count(render({ frame }), /class="hatch /g)).toBe(0);
    frame.owner[5]![5] = 1;
    expect(count(render({ frame }), /class="hatch b"/g)).toBe(1);
    expect(count(render({ frame: emptyFrame() }), /class="hatch /g)).toBe(0);
  });

  it('draws the same hatch whatever the themes are', () => {
    const plain = overlays(render());
    expect(plain).toHaveLength(1);
    try {
      for (const [pieces, board] of [
        ['bauhaus', 'japanese'],
        ['storybook', 'deco'],
      ] as const) {
        setGameTheme('ice-and-fire', 'pieces', pieces);
        setGameTheme('ice-and-fire', 'board', board);
        const html = render();
        expect(html).toContain(`data-pieces="${pieces}"`);
        expect(overlays(html)).toEqual(plain);
      }
    } finally {
      forgetChosenThemes();
    }
  });
});

describe('registry', () => {
  it('renders the game through the generic props', () => {
    const Renderer = renderers['ice-and-fire']!;
    const rendered = (frame: unknown): string => {
      const shell: RendererProps = { frame, interactive: false, showCoordinates: false };
      return renderToStaticMarkup(createElement(Renderer, shell));
    };
    expect(rendered(sample())).toContain('class="iaf coords-off"');
    // A frame that is not one draws nothing, and never throws.
    for (const bad of [null, undefined, 4, 'x', {}, { ...sample(), turn: 0 }, { void: [] }]) {
      expect(rendered(bad), JSON.stringify(bad)).toBe('');
    }
  });

  it('words the end of a game from the frame, and nothing for a bad frame', () => {
    const detail = resultDetails['ice-and-fire']!;
    const over = { ...sample(), to_move: null, result: { winner: 1, end: 'hq' } };
    expect(detail(over)).toBe("Blue captured Red's HQ.");
    expect(detail(sample())).toBeNull();
    expect(detail({ nope: true })).toBeNull();
    expect(detail(null)).toBeNull();
  });
});

describe('A position inside a turn', () => {
  it('fades the marks of the earlier actions and names the action shown', () => {
    const [start, first] = game();
    const [one, two] = turnPositions(start!, first!).map((p) => render({ frame: p.frame }));
    expect(count(one!, /class="trained"/g)).toBe(1);
    expect(one).not.toContain('earlier');
    expect(count(two!, /class="trained( earlier)?"/g)).toBe(2);
    expect(two).toMatch(/class="trained earlier" x="1.05"/);
    expect(two).toMatch(/class="trained" x="2.05"/);
    expect(two).toContain('>Red: Train level 2 at (2, 0)</div>');
  });
});

describe('Board in the turn editor', () => {
  const edit = (extra: Partial<EditProps> = {}): EditProps => ({
    start: sample(),
    seat: 0,
    selected: null,
    movable: new Set([1]),
    cursor: [0, 0],
    hover: null,
    picker: null,
    reasons: new Map(),
    onCell: () => undefined,
    onHover: () => undefined,
    onCursor: () => undefined,
    onGrab: () => undefined,
    onDrop: () => undefined,
    onMiss: () => undefined,
    onPick: () => undefined,
    onClosePicker: () => undefined,
    ...extra,
  });

  it('has no input without an editor: no hit squares, not focusable', () => {
    const html = render();
    expect(html).not.toContain('class="hit"');
    expect(html).not.toContain('tabindex');
  });

  it('draws one square per cell, an outline on the units that can move, and is reachable by keyboard', () => {
    const html = render({ edit: edit() });
    expect(count(html, /class="hit"/g)).toBe(144);
    expect(count(html, /class="outline movable"/g)).toBe(1);
    expect(html).toContain('tabindex="0"');
    expect(html).toContain('role="application"');
    expect(html).toContain('Cell 0, 0, yours, HQ');
  });

  it('outlines the selected unit and marks the land the commands took', () => {
    const frame = sample();
    frame.owner[5]![5] = 0;
    const html = render({ frame, edit: edit({ selected: 1 }) });
    expect(count(html, /class="selected"/g)).toBe(1);
    expect(count(html, /class="taken"/g)).toBe(1);
  });

  it('shades the land the selected unit cannot reach, and frames the cells it can', () => {
    const targets: [number, number][] = [
      [2, 1],
      [1, 2],
    ];
    const frame = sample();
    frame.units.push({ id: 7, owner: 1, level: 1, x: 1, y: 2 });
    const { x, y } = frame.units.find((unit) => unit.id === 1)!;
    const html = render({ frame, edit: edit({ selected: 1, targets, hover: [2, 1] }) });
    const shade = /<path class="shade" d="([^"]*)"/.exec(html)![1]!;
    // All the land but the two cells and the unit's own: the sample has one void cell.
    expect(count(shade, /M/g)).toBe(144 - 1 - 3);
    for (const [cx, cy] of [...targets, [x, y]]) expect(shade).not.toContain(`M${cx} ${cy}h`);
    expect(count(html, /class="target on"/g)).toBe(1);
    // Where the unit takes a piece, the frame says so.
    expect(count(html, /class="target takes"/g)).toBe(1);
    expect(html).not.toContain('movable');
  });

  it('shades nothing for a unit with nowhere to go, nor without a selection', () => {
    expect(render({ edit: edit({ selected: 1, targets: [] }) })).not.toContain('shade');
    expect(render({ edit: edit({ targets: [[2, 1]] }) })).not.toMatch(/shade|target/);
  });

  it('marks the cells of the units that can be dragged', () => {
    const { x, y } = sample().units.find((unit) => unit.id === 1)!;
    const html = render({ edit: edit() });
    expect(count(html, /data-grab/g)).toBe(1);
    expect(html).toContain(`data-cell="${x},${y}" data-grab=""`);
  });

  it('shows the picker with named buttons, and the disabled ones', () => {
    const picker = { at: [5, 5] as [number, number], options: trainOptions([5, 5], 12) };
    const html = render({ edit: edit({ picker }) });
    expect(html).toContain('aria-label="Actions at 5, 5"');
    expect(html).toContain('aria-label="Level 1 at 5, 5: 10 gold, upkeep 1"');
    expect(html).toMatch(/<button[^>]*disabled=""[^>]*aria-label="Level 2 at 5, 5/);
  });

  it('gives a refused command as the title of its cell', () => {
    const html = render({ edit: edit({ reasons: new Map([['2,2', 'too far']]) }) });
    expect(html).toContain('Refused: too far');
  });
});

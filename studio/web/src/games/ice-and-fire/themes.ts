/* The artwork of A Code of Ice and Fire's board: our own SVG drawings in `themes/`, in two
   independent choices, the pieces (units and buildings) and the board (ground tiles). Fire is
   seat 0 (Red), ice is seat 1 (Blue). Each file is a 64 x 64 drawing; pieces carry their own
   margins and shadow, so a piece is drawn at the full cell. */

import type { Seat } from './view';

export interface PieceTheme {
  id: string;
  label: string;
}

/**
 * The colours of a player's card: the main colour of the side's ground, a text to read on it, and
 * the end (black or white) away from the text, towards which the figures' part of the card goes.
 */
export interface CardColours {
  ground: string;
  ink: string;
  away: string;
}

export interface BoardTheme {
  id: string;
  label: string;
  /** The players' cards on this board. */
  card: Record<'fire' | 'ice', CardColours>;
  /** The tiles are mirrored left-right on about half the cells, so the texture does not repeat. */
  mirror: boolean;
}

export const PIECE_THEMES: readonly PieceTheme[] = [
  { id: 'lava', label: 'Lava and glacier' },
  { id: 'storybook', label: 'Storybook' },
  { id: 'ink', label: 'Ink and watercolour' },
  { id: 'japanese', label: 'Japanese print' },
  { id: 'bauhaus', label: 'Bauhaus' },
  { id: 'scandinavian', label: 'Scandinavian minimal' },
  { id: 'deco', label: 'Art deco' },
  { id: 'slate', label: 'Slate' },
  { id: 'chess', label: 'Chess club' },
  { id: 'staff', label: 'Staff map' },
  { id: 'origami', label: 'Origami' },
  { id: 'greek', label: 'Greek vase' },
  { id: 'glass', label: 'Stained glass' },
  { id: 'kupka', label: 'Kupka' },
  { id: 'klimt', label: 'Klimt' },
  { id: 'azulejo', label: 'Azulejos' },
  { id: 'pixel', label: 'Pixels' },
  { id: 'metro', label: 'Art nouveau' },
];

export const BOARD_THEMES: readonly BoardTheme[] = [
  {
    id: 'scandinavian',
    label: 'Scandinavian',
    card: {
      fire: { ground: '#d9a690', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#a9bccd', ink: '#12273a', away: '#ffffff' },
    },
    mirror: false,
  },
  {
    id: 'storybook',
    label: 'Storybook',
    card: {
      fire: { ground: '#cf6c45', ink: '#190802', away: '#ffffff' },
      ice: { ground: '#8fbeea', ink: '#0b2540', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'lava',
    label: 'Lava and glacier',
    card: {
      fire: { ground: '#401810', ink: '#ffe9dc', away: '#000000' },
      ice: { ground: '#255082', ink: '#eef6ff', away: '#000000' },
    },
    mirror: true,
  },
  {
    id: 'watercolour',
    label: 'Watercolour paper',
    card: {
      fire: { ground: '#e59d88', ink: '#33150d', away: '#ffffff' },
      ice: { ground: '#9fb8d1', ink: '#14263a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'japanese',
    label: 'Japanese',
    card: {
      fire: { ground: '#c8412b', ink: '#fffaf0', away: '#000000' },
      ice: { ground: '#2c4f86', ink: '#fff6e6', away: '#000000' },
    },
    mirror: true,
  },
  {
    id: 'bauhaus',
    label: 'Bauhaus',
    card: {
      fire: { ground: '#f2bfae', ink: '#1c1a17', away: '#ffffff' },
      ice: { ground: '#b9cde8', ink: '#1c1a17', away: '#ffffff' },
    },
    mirror: false,
  },
  {
    id: 'deco',
    label: 'Art deco',
    card: {
      fire: { ground: '#6b1a12', ink: '#f6e2a8', away: '#000000' },
      ice: { ground: '#13305c', ink: '#f6e2a8', away: '#000000' },
    },
    mirror: false,
  },
  {
    id: 'slate',
    label: 'Slate',
    card: {
      fire: { ground: '#a54a3a', ink: '#fff3ea', away: '#000000' },
      ice: { ground: '#3570ab', ink: '#f1f7ff', away: '#000000' },
    },
    mirror: false,
  },
  {
    id: 'chess',
    label: 'Chess club',
    card: {
      fire: { ground: '#e2ae92', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#a9c4d8', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'staff',
    label: 'Staff map',
    card: {
      fire: { ground: '#eba596', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#a3c2e2', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'origami',
    label: 'Origami',
    card: {
      fire: { ground: '#f5b69c', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#b0cfec', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'greek',
    label: 'Greek vase',
    card: {
      fire: { ground: '#d67c49', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#7fa8c6', ink: '#12273a', away: '#ffffff' },
    },
    mirror: false,
  },
  {
    id: 'glass',
    label: 'Stained glass',
    card: {
      fire: { ground: '#e6b3a3', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#b2cbdf', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'kupka',
    label: 'Kupka',
    card: {
      fire: { ground: '#e7ab94', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#a6c2e0', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'klimt',
    label: 'Klimt',
    card: {
      fire: { ground: '#a85746', ink: '#fff3dc', away: '#000000' },
      ice: { ground: '#49758d', ink: '#fff3dc', away: '#000000' },
    },
    mirror: true,
  },
  {
    id: 'azulejo',
    label: 'Azulejos',
    card: {
      fire: { ground: '#f3c6b3', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#bdd4ee', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'pixel',
    label: 'Pixels',
    card: {
      fire: { ground: '#d78962', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#a6cfe8', ink: '#12273a', away: '#ffffff' },
    },
    mirror: true,
  },
  {
    id: 'metro',
    label: 'Art nouveau',
    card: {
      fire: { ground: '#e6b49d', ink: '#33170d', away: '#ffffff' },
      ice: { ground: '#b3cadb', ink: '#12273a', away: '#ffffff' },
    },
    mirror: false,
  },
];

export const DEFAULT_PIECES = 'lava';
export const DEFAULT_BOARD = 'scandinavian';

/** The colours of the streaks behind the units that moved, dark on light cells and light on dark ones. */
export const trailColours = ({ card }: BoardTheme): Record<'r' | 'b', string> =>
  card.fire.away === '#000000' ? { r: '#fff0dc', b: '#e6f4ff' } : { r: '#7d1204', b: '#0a3079' };

/** The theme of the list with this id, or the list's first (the default) for anything else. */
export function pieceThemeOf(id: string): PieceTheme {
  return PIECE_THEMES.find((t) => t.id === id) ?? PIECE_THEMES[0]!;
}

export function boardThemeOf(id: string): BoardTheme {
  return BOARD_THEMES.find((t) => t.id === id) ?? BOARD_THEMES[0]!;
}

/* The URLs of the drawings, as the bundler gives them, keyed by the path of the file. */
const ASSETS = import.meta.glob<string>('./themes/**/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
});

/** The URL of a piece drawing (`unit-fire-1`, `hq-ice`, ...), or '' when there is none. */
export function pieceUrl(theme: string, name: string): string {
  return ASSETS[`./themes/pieces/${theme}/${name}.svg`] ?? '';
}

/** The URL of a ground tile (`ground-neutral`, ...), or '' when there is none. */
export function groundUrl(theme: string, name: string): string {
  return ASSETS[`./themes/boards/${theme}/${name}.svg`] ?? '';
}

/** The URL of a board's own mark of a mine spot on an owned cell, or '' when it has the usual one. */
export const spotUrl = (theme: string): string => groundUrl(theme, 'spot');

/** Every drawing a board with these themes may use. */
export function drawingsOf(pieces: string, board: string): string[] {
  const folders = [`./themes/pieces/${pieces}/`, `./themes/boards/${board}/`];
  return Object.entries(ASSETS)
    .filter(([path]) => folders.some((folder) => path.startsWith(folder)))
    .map(([, url]) => url);
}

/** The drawings that show a pieces' theme in the gallery: an HQ and a unit, one of each side. */
export const piecesPreview = (theme: string): string[] => [
  pieceUrl(theme, 'hq-fire'),
  pieceUrl(theme, 'unit-ice-2'),
];

/** The drawings that show a board's theme in the gallery: a corner of a map, four cells by three. */
export const boardPreview = (theme: string): string[] => {
  const ground: Record<string, string> = {
    f: 'ground-fire',
    i: 'ground-ice',
    n: 'ground-neutral',
    m: 'ground-mine-spot',
    v: 'ground-void',
  };
  return [...'ffnvfnmivnii'].map((cell) => groundUrl(theme, ground[cell] ?? 'ground-neutral'));
};

/** The file name of a side's piece, from its name without the side (`unit-2`, `mine`). */
export const pieceName = (piece: string, side: 0 | 1): string =>
  piece.startsWith('unit-')
    ? `unit-${sideName(side)}-${piece.slice(5)}`
    : `${piece}-${sideName(side)}`;

/** What decides a cell's ground. */
export interface GroundCell {
  void: boolean;
  owner: Seat | null;
  /** Connected to its owner's HQ. */
  active: boolean;
  /** A mine can be built here (whether or not one is). */
  mineSpot: boolean;
}

/** The name of the ground tile of a cell. */
export function groundName(cell: GroundCell): string {
  if (cell.void) return 'ground-void';
  if (cell.owner === null) return cell.mineSpot ? 'ground-mine-spot' : 'ground-neutral';
  const side = sideName(cell.owner);
  return cell.active ? `ground-${side}` : `ground-${side}-cut-off`;
}

/** How the files call a seat: fire is Red, ice is Blue. */
export const sideName = (seat: Seat): 'fire' | 'ice' => (seat === 0 ? 'fire' : 'ice');

/** Whether a cell's tile is mirrored: a fixed mix of x and y that is true on about half. */
export function mirrored(x: number, y: number): boolean {
  let h = Math.imul(x + 1, 0x9e3779b1) ^ Math.imul(y + 1, 0x85ebca6b);
  h ^= h >>> 15;
  h = Math.imul(h, 0x2c1b3c6d);
  h ^= h >>> 12;
  return (h & 1) === 1;
}

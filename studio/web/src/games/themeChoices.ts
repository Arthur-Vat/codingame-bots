import {
  BOARD_THEMES,
  boardPreview,
  DEFAULT_BOARD,
  DEFAULT_PIECES,
  groundUrl,
  PIECE_THEMES,
  piecesPreview,
} from './ice-and-fire/themes';

/* The theme choices a game offers for its pieces and its board, shown in the theme gallery
   (`ThemePicker.tsx`) and remembered in the browser (`gameThemes.ts`). They live apart from the registry, which
   re-exports them, so that a renderer can read its choice without importing the registry that
   imports the renderer. */

/** One theme: its id, its name, and the drawings that show it in the gallery. */
export interface ThemeOption {
  id: string;
  label: string;
  preview: string[];
  /** A board's plain ground: the pieces are shown on the chosen board's. */
  ground?: string;
}

/** The options of one choice and the id used until the user picks one. */
export interface ThemeChoice {
  options: ThemeOption[];
  default: string;
}

/** What a game offers: its pieces and its board. */
export interface GameThemes {
  pieces: ThemeChoice;
  board: ThemeChoice;
}

/** A game's choices, by its id (a map without prototype, as the registry's). */
export const themes: Record<string, GameThemes> = Object.assign(
  Object.create(null) as Record<string, GameThemes>,
  {
    'ice-and-fire': {
      pieces: {
        options: PIECE_THEMES.map(({ id, label }) => ({ id, label, preview: piecesPreview(id) })),
        default: DEFAULT_PIECES,
      },
      board: {
        options: BOARD_THEMES.map(({ id, label }) => ({
          id,
          label,
          preview: boardPreview(id),
          ground: groundUrl(id, 'ground-neutral'),
        })),
        default: DEFAULT_BOARD,
      },
    },
  } satisfies Record<string, GameThemes>,
);

/** The theme choices of a game, or undefined for a game without any. */
export function themesFor(gameId: string): GameThemes | undefined {
  return Object.hasOwn(themes, gameId) ? themes[gameId] : undefined;
}

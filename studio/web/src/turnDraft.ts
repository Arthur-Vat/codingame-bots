/* A turn being written, for a game with free turns: what Take back undoes before it takes back a
   played turn. A game without a draft provides none. */

import { createContext } from 'react';

export interface TurnDraft {
  canUndo: boolean;
  /** There is a draft, out of sight behind an older position: Take back waits. */
  held: boolean;
  /** What `undo` does, as Take back's name says it. */
  name: string;
  undo: () => void;
}

export const TurnDraftContext = createContext<TurnDraft | null>(null);

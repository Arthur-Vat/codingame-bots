/* The app's icons: line drawings on a 24 x 24 grid, in the text's colour. They are decoration: the
   button that holds one has its own name. */

import type { ReactNode } from 'react';

function Line({ children }: { children: ReactNode }) {
  return (
    <svg
      className="ico"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      {children}
    </svg>
  );
}

function Solid({ d }: { d: string }) {
  return (
    <svg className="ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
      <path
        d={d}
        fill="currentColor"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** The options: three sliders. */
export const OptionsIcon = () => (
  <Line>
    <path d="M4 6h9M19 6h1M4 12h1M11 12h9M4 18h7M17 18h3" />
    <circle cx="16" cy="6" r="2.4" />
    <circle cx="8" cy="12" r="2.4" />
    <circle cx="14" cy="18" r="2.4" />
  </Line>
);

export const BackIcon = () => (
  <Line>
    <path d="m15 5-7 7 7 7" />
  </Line>
);

export const ForwardIcon = () => (
  <Line>
    <path d="m9 5 7 7-7 7" />
  </Line>
);

export const FirstIcon = () => (
  <Line>
    <path d="m18 5-7 7 7 7M6 5v14" />
  </Line>
);

export const LastIcon = () => (
  <Line>
    <path d="m6 5 7 7-7 7M18 5v14" />
  </Line>
);

export const PlayIcon = () => <Solid d="M8 5.5v13l10.5-6.5z" />;

export const PauseIcon = () => <Solid d="M7.5 5.5h2.6v13H7.5zM13.9 5.5h2.6v13h-2.6z" />;

/** Take back: an arrow that turns round. */
export const TakebackIcon = () => (
  <Line>
    <path d="M9 14 4 9l5-5" />
    <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
  </Line>
);

export const FlagIcon = () => (
  <Line>
    <path d="M5 21V4M5 4.5c5-3 9 3 14 0v9c-5 3-9-3-14 0" />
  </Line>
);

export const SaveIcon = () => (
  <Line>
    <path d="M6.5 4h11v16L12 16l-5.5 4z" />
  </Line>
);

export const ExportIcon = () => (
  <Line>
    <path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M5 20h14" />
  </Line>
);

/** The games: four squares. */
export const BoardIcon = () => (
  <Line>
    <path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z" />
  </Line>
);

/** The history: a clock turned back. */
export const HistoryIcon = () => (
  <Line>
    <path d="M12 7.5V12l3 2M3.5 12A8.5 8.5 0 1 0 6.5 5.5L4 8M4 4v4h4" />
  </Line>
);

export const PaletteIcon = () => (
  <Line>
    <path d="M12 3a9 9 0 1 0 0 18c1.4 0 2-.9 2-1.9 0-1.5-1-1.8-1-3 0-.9.8-1.6 1.8-1.6H17a4 4 0 0 0 4-4C21 6.3 17 3 12 3z" />
    <circle cx="7.6" cy="11.4" r=".6" fill="currentColor" />
    <circle cx="10.4" cy="7.6" r=".6" fill="currentColor" />
    <circle cx="15" cy="7.8" r=".6" fill="currentColor" />
  </Line>
);

export const CloseIcon = () => (
  <Line>
    <path d="M6 6l12 12M18 6 6 18" />
  </Line>
);

export const CheckIcon = () => (
  <Line>
    <path d="m5 12.5 4.5 4.5L19 7.5" />
  </Line>
);

export const TrashIcon = () => (
  <Line>
    <path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5" />
  </Line>
);

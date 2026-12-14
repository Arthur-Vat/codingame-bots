/* The icons of the game's figures, drawn in the text's colour. */

/** A coin: two rings, drawn in the text's colour. */
export function CoinIcon() {
  return (
    <svg className="icon" viewBox="0 0 16 16" aria-hidden="true">
      <circle cx="8" cy="8" r="6.6" fill="none" stroke="currentColor" strokeWidth="1.6" />
      <circle cx="8" cy="8" r="3.2" fill="none" stroke="currentColor" strokeWidth="1.4" />
    </svg>
  );
}

/** Income: an arrow up when it is zero or more, down when it is less. */
export function TrendIcon({ down }: { down: boolean }) {
  return (
    <svg className="icon trend" viewBox="0 0 12 12" aria-hidden="true">
      <path d={down ? 'M6 11 1 5h3V1h4v4h3Z' : 'M6 1 1 7h3v4h4V7h3Z'} fill="currentColor" />
    </svg>
  );
}

/** Military power: a bolt. */
export function BoltIcon() {
  return (
    <svg className="icon" viewBox="0 0 16 16" aria-hidden="true">
      <path d="M9.5 1 3 9h4.5L6.5 15 13 6.5H8.5Z" fill="currentColor" />
    </svg>
  );
}

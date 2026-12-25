import type { CSSProperties } from 'react';
import type { SeatCardProps } from '../registry';
import { useEditProps } from './Editor';
import { useShownTheme } from './shownTheme';
import { boardThemeOf, groundUrl, pieceName, pieceUrl, sideName } from './themes';
import { upkeepOf } from './turn';
import { asIceAndFireFrame, seatName, signed, type IceAndFireFrame, type Seat } from './view';

/** The pieces a card counts, in the order it shows them, with their names. */
const COUNTED = [
  { piece: 'unit-1', label: 'Level 1 units' },
  { piece: 'unit-2', label: 'Level 2 units' },
  { piece: 'unit-3', label: 'Level 3 units' },
  { piece: 'tower', label: 'Towers' },
  { piece: 'mine', label: 'Mines' },
] as const;

/** How many of a piece a seat has on the map. */
export function countOf(
  frame: IceAndFireFrame,
  seat: Seat,
  piece: (typeof COUNTED)[number]['piece'],
): number {
  return piece === 'tower' || piece === 'mine'
    ? frame.buildings.filter((b) => b.owner === seat && b.kind === piece).length
    : frame.units.filter((u) => u.owner === seat && `unit-${u.level}` === piece).length;
}

/**
 * A player's card beside the board, on a wide screen: the seat's ground and headquarters as a
 * banner behind the name, then its figures and its pieces, all in the chosen themes. On a narrower
 * screen the card is the player's strip: the banner, the figures and the pieces are not drawn
 * (app.css), and `SeatStats` gives the figures.
 */
export function SeatCard({ seat, frame, interactive, className, children }: SeatCardProps) {
  const { pieces, board } = useShownTheme();
  const editing = useEditProps();
  const side: Seat = seat === 0 ? 0 : 1;
  const { ground, ink, away } = boardThemeOf(board).card[sideName(side)];
  const checked = interactive && editing !== null ? editing.frame : asIceAndFireFrame(frame);
  const tile = `url("${groundUrl(board, `ground-${sideName(side)}`)}")`;
  return (
    <div
      className={`${className} seat-card`}
      data-testid={`player-${seat}`}
      style={{ '--ground': ground, '--ink': ink, '--away': away } as CSSProperties}
    >
      <span className="banner" aria-hidden="true" style={{ '--tile': tile } as CSSProperties}>
        <img src={pieceUrl(pieces, `hq-${sideName(side)}`)} alt="" draggable={false} />
      </span>
      {children}
      {checked !== null && (
        <>
          <dl className="figures" aria-label={`${seatName(side)}'s figures`}>
            <Figure name="Gold" value={String(checked.gold[side])} />
            <Figure
              name="Income"
              value={signed(checked.income[side])}
              title="Gold gained each turn, the upkeep paid"
            />
            <Figure
              name="Upkeep"
              value={String(upkeepOf(checked, side))}
              title="Gold the units cost each turn"
            />
            <Figure
              name="Power"
              value={String(checked.military[side])}
              title="Gold, plus what the units on the map cost to train: the higher wins after 100 turns"
            />
          </dl>
          <ul className="army" aria-label={`${seatName(side)}'s pieces`}>
            {COUNTED.map(({ piece, label }) => {
              const count = countOf(checked, side, piece);
              return (
                <li key={piece} className={count === 0 ? 'none' : undefined} title={label}>
                  <span className="piece" aria-hidden="true" style={{ backgroundImage: tile }}>
                    <img src={pieceUrl(pieces, pieceName(piece, side))} alt="" draggable={false} />
                  </span>
                  <span className="visually-hidden">{label}: </span>
                  {count}
                </li>
              );
            })}
          </ul>
        </>
      )}
    </div>
  );
}

function Figure({ name, value, title }: { name: string; value: string; title?: string }) {
  return (
    <div title={title}>
      <dt>{name}</dt>
      <dd>{value}</dd>
    </div>
  );
}

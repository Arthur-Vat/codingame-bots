import { useEffect, useState, type RefObject } from 'react';
import { cellOf, isSame, pointAt } from './drag';
import { cellNote } from './turn';
import { SIZE, type IceAndFireFrame, type Point } from './view';

/** How long the mouse rests on a cell before its note, while a turn is played: a click comes first. */
const REST_MS = 500;
/** The same while the board is only looked at, for the first cell: the next ones follow at once. */
const FIRST_MS = 120;

/**
 * The cell under the mouse: its coordinates, and what it holds. Only for a mouse: a finger hides
 * the cell, and a tap plays. The state is here, so that the board is not drawn again with each
 * cell.
 */
export function CellNote({
  frame,
  map,
  gutter,
  playing,
  hidden,
}: {
  frame: IceAndFireFrame;
  map: RefObject<HTMLElement | null>;
  gutter: number;
  /** A turn is being played on the board. */
  playing: boolean;
  /** Something else is over the board: a unit held, a list of actions. */
  hidden: boolean;
}) {
  const [cell, setCell] = useState<Point | null>(null);
  useEffect(() => {
    const element = map.current;
    if (element === null) return;
    let shown: Point | null = null;
    let waiting: Point | null = null;
    let timer = 0;
    const show = (at: Point | null) => {
      shown = at;
      setCell(at);
    };
    const go = (at: Point | null) => {
      if (isSame(at, waiting)) return;
      window.clearTimeout(timer);
      waiting = at;
      if (at === null) show(null);
      else if (shown !== null && !playing) show(at);
      else {
        show(null);
        timer = window.setTimeout(() => show(at), playing ? REST_MS : FIRST_MS);
      }
    };
    const move = (event: PointerEvent) => {
      if (event.pointerType !== 'mouse') return;
      const box = element.getBoundingClientRect();
      go(cellOf(pointAt(event.clientX, event.clientY, box, gutter)));
    };
    const leave = () => go(null);
    // A click plays: its cell is not explained over what the click opens.
    const press = () => {
      window.clearTimeout(timer);
      show(null);
    };
    element.addEventListener('pointermove', move);
    element.addEventListener('pointerleave', leave);
    element.addEventListener('pointerdown', press);
    return () => {
      window.clearTimeout(timer);
      element.removeEventListener('pointermove', move);
      element.removeEventListener('pointerleave', leave);
      element.removeEventListener('pointerdown', press);
    };
  }, [map, gutter, playing]);

  if (cell === null || hidden) return null;
  const [x, y] = cell;
  const what = cellNote(frame, cell);
  const percent = (cells: number) => `${((cells + gutter) / (SIZE + gutter)) * 100}%`;
  const size = `${100 / (SIZE + gutter)}%`;
  return (
    <div className="iaf-cell-note" aria-hidden="true" data-testid="cell-note">
      <i style={{ left: percent(x), top: percent(y), width: size, height: size }} />
      <span
        className={`${y < 1 ? 'under' : 'over'}${x < 2 ? ' from-left' : x > SIZE - 3 ? ' from-right' : ''}`}
        style={{ left: percent(x + 0.5), top: percent(y < 1 ? y + 1 : y) }}
      >
        <b>
          {x}, {y}
        </b>
        {what}
      </span>
    </div>
  );
}

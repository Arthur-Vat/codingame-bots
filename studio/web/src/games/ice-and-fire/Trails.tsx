import { useId } from 'react';
import { side } from './Pieces';
import { splitMarks } from './steps';
import type { IceAndFireFrame, Marks } from './view';

const keyOf = ({ id, from }: Marks['moved'][number]): string => `${id} ${from[0]},${from[1]}`;

/** The streaks of a position, in an order that does not depend on which move is the newest. */
function trailsOf(frame: IceAndFireFrame) {
  const { now, earlier } = splitMarks(frame);
  return [
    ...earlier.moved.map((move) => ({ ...move, name: 'move earlier' })),
    ...now.moved.map((move) => ({ ...move, name: 'move' })),
  ]
    .filter(({ from, to }) => from[0] !== to[0] || from[1] !== to[1])
    .sort((a, b) => a.id - b.id);
}

/**
 * The last turn's moves: at the foot of each unit that moved, a streak from the cell it left. The
 * moves before the action shown are fainter. A streak that the position before did not have grows
 * behind its unit as it glides (board.css). The others stay as they are: an animation starts over
 * when its element changes place among the others or its rule applies again, so neither may happen.
 */
export function Trails({
  frame,
  before,
  still,
  colours,
}: {
  frame: IceAndFireFrame;
  /** The position that `frame` follows on the board. */
  before: IceAndFireFrame;
  /** The two do not follow each other in the game: nothing grows. */
  still: boolean;
  colours: Record<'r' | 'b', string>;
}) {
  // Not two boards of a page with one id: a gradient of a hidden board paints nothing.
  const id = useId().replace(/\W/g, '');
  const seatOf = new Map(frame.units.map((unit) => [unit.id, unit.owner]));
  const trails = trailsOf(frame);
  if (trails.length === 0) return null;
  const had = new Set(trailsOf(before).map(keyOf));
  return (
    <g className="trails">
      <defs>
        {(['r', 'b'] as const).map((s) => (
          <linearGradient key={s} id={`${id}${s}`}>
            <stop offset="0" stopColor={colours[s]} stopOpacity="0" />
            <stop offset="1" stopColor={colours[s]} stopOpacity="0.85" />
          </linearGradient>
        ))}
      </defs>
      {trails.map((move) => {
        const { id: unit, from, to, name } = move;
        const [x, y] = from;
        const angle = (Math.atan2(to[1] - y, to[0] - x) * 180) / Math.PI;
        const seat = seatOf.get(unit) ?? frame.owner[to[1]]?.[to[0]] ?? 0;
        return (
          <g
            key={keyOf(move)}
            className={still || had.has(keyOf(move)) ? name : `${name} new`}
            transform={`translate(${x + 0.5} ${y + 0.8}) rotate(${angle})`}
          >
            <title>{`Moved from ${x},${y} to ${to[0]},${to[1]}`}</title>
            <rect
              x={-0.2}
              y={-0.17}
              width={1.2}
              height={0.34}
              rx={0.17}
              fill={`url(#${id}${side(seat)})`}
            />
          </g>
        );
      })}
    </g>
  );
}

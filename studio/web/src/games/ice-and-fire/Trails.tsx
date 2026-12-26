import { useId, useState } from 'react';
import { side } from './Pieces';
import { splitMarks } from './steps';
import type { IceAndFireFrame, Marks } from './view';

/** A streak, in the frame of its unit's move: from the cell left, to the right. */
function Trail({
  move: { from, to },
  name,
  grows,
  fill,
}: {
  move: Marks['moved'][number];
  name: string;
  grows: boolean;
  fill: string;
}) {
  // Said once, as the streak comes: an animation taken away before its end would jump there, and
  // one given back would start over.
  const [grew] = useState(grows);
  const [x, y] = from;
  const angle = (Math.atan2(to[1] - y, to[0] - x) * 180) / Math.PI;
  return (
    <g
      className={grew ? `${name} new` : name}
      transform={`translate(${x + 0.5} ${y + 0.8}) rotate(${angle})`}
    >
      <title>{`Moved from ${x},${y} to ${to[0]},${to[1]}`}</title>
      <rect x={-0.2} y={-0.17} width={1.2} height={0.34} rx={0.17} fill={fill} />
    </g>
  );
}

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
 * moves before the action shown are fainter. A streak that comes with a change of position grows
 * behind its unit as it glides (board.css). The others stay as they are: an animation starts over
 * when its element changes place among the others, so their order may not depend on the action.
 */
export function Trails({
  frame,
  grows,
  colours,
}: {
  frame: IceAndFireFrame;
  /** The board changes to `frame` from the position before or after it, and not at once. */
  grows: boolean;
  colours: Record<'r' | 'b', string>;
}) {
  // Not two boards of a page with one id: a gradient of a hidden board paints nothing.
  const id = useId().replace(/\W/g, '');
  const seatOf = new Map(frame.units.map((unit) => [unit.id, unit.owner]));
  const trails = trailsOf(frame);
  if (trails.length === 0) return null;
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
      {trails.map(({ name, ...move }) => (
        <Trail
          key={`${move.id} ${move.from[0]},${move.from[1]}`}
          move={move}
          name={name}
          grows={grows}
          fill={`url(#${id}${side(seatOf.get(move.id) ?? frame.owner[move.to[1]]?.[move.to[0]] ?? 0)})`}
        />
      ))}
    </g>
  );
}

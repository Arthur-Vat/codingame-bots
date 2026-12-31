import { useState } from 'react';
import { side } from './Pieces';
import { splitMarks } from './steps';
import { SIZE, type IceAndFireFrame, type Marks, type Seat } from './view';

/* The marks of the last turn and of the units that can still move, all in one look: a soft shape in
   the tint of its side (`trailColours`: dark on a light board, light on a dark one), under the
   pieces. A unit that moved has a streak behind it, what was trained or built fills its cell with
   the tint, a unit removed leaves a ring at its foot, and one that can still move has its cell
   outlined. The outlines, which the cells filled have too, are over the pieces: some drawings hide
   all of their cell. */

type Colours = Record<'r' | 'b', string>;

const SIDES = ['r', 'b'] as const;

/** The corners of the cells filled or outlined, as round as a streak. */
const ROUND = 0.17;

/** What the marks of a board are painted with. */
export interface Tints {
  /** The board's own: not two boards of a page with one id, a gradient of a hidden board paints nothing. */
  id: string;
  colours: Colours;
}

const gradient = ({ id }: Tints, name: 'streak' | 'ring', seat: Seat): string =>
  `url(#${id}${name}${side(seat)})`;

/** The gradients of the streaks and of the rings, once a board. */
export function TintDefs({ tints: { id, colours } }: { tints: Tints }) {
  return (
    <defs>
      {SIDES.map((s) => (
        <linearGradient key={s} id={`${id}streak${s}`}>
          <stop offset="0" stopColor={colours[s]} stopOpacity="0" />
          <stop offset="1" stopColor={colours[s]} stopOpacity="0.85" />
        </linearGradient>
      ))}
      {SIDES.map((s) => (
        <radialGradient key={s} id={`${id}ring${s}`}>
          <stop offset="0.5" stopColor={colours[s]} stopOpacity="0" />
          <stop offset="0.78" stopColor={colours[s]} stopOpacity="0.8" />
          <stop offset="1" stopColor={colours[s]} stopOpacity="0" />
        </radialGradient>
      ))}
    </defs>
  );
}

interface MarksProps {
  frame: IceAndFireFrame;
  /** The board changes to `frame` from the position before or after it, and not at once. */
  grows: boolean;
  tints: Tints;
}

/** True for a mark that came with a change of position, which it then keeps saying. */
function useGrew(grows: boolean): boolean {
  // Said once, as the mark comes: an animation taken away before its end would jump there, and
  // one given back would start over.
  const [grew] = useState(grows);
  return grew;
}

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
  const grew = useGrew(grows);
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

/** A cell filled with the tint, or its outline. */
function Cell({
  at: { x, y },
  name,
  grows,
  title,
  ...paint
}: {
  at: { x: number; y: number };
  name: string;
  grows: boolean;
  title?: string;
  fill?: string;
  stroke?: string;
}) {
  const grew = useGrew(grows);
  return (
    <rect
      className={grew ? `${name} new` : name}
      x={x + 0.05}
      y={y + 0.05}
      width={0.9}
      height={0.9}
      rx={ROUND}
      {...paint}
    >
      {title !== undefined && <title>{title}</title>}
    </rect>
  );
}

/** The ring at the foot of a unit removed. */
function Ring({
  at: { x, y },
  name,
  grows,
  fill,
}: {
  at: { x: number; y: number };
  name: string;
  grows: boolean;
  fill: string;
}) {
  const grew = useGrew(grows);
  return (
    <ellipse
      className={grew ? `${name} new` : name}
      cx={x + 0.5}
      cy={y + 0.8}
      rx={0.5}
      ry={0.2}
      fill={fill}
    />
  );
}

/**
 * The marks of a kind, those of the actions before the one shown named `earlier`: fainter. They are
 * in an order that does not depend on which action is shown: an animation starts over when its
 * element changes place among the others.
 */
function ordered<K extends 'moved' | 'trained' | 'built' | 'removed'>(
  frame: IceAndFireFrame,
  kind: K,
  orderOf: (mark: Marks[K][number]) => number,
): { mark: Marks[K][number]; when: '' | ' earlier' }[] {
  const { now, earlier } = splitMarks(frame);
  const of = (marks: Marks, when: '' | ' earlier') =>
    (marks[kind] as readonly Marks[K][number][]).map((mark) => ({ mark, when }));
  return [...of(earlier, ' earlier'), ...of(now, '')].sort(
    (a, b) => orderOf(a.mark) - orderOf(b.mark),
  );
}

const seatIn = (frame: IceAndFireFrame, x: number, y: number): Seat => frame.owner[y]?.[x] ?? 0;

interface Arrival {
  key: string;
  at: { x: number; y: number };
  kind: 'trained' | 'built';
  when: '' | ' earlier';
  title: string;
}

/** The units trained and the buildings built in the last turn. */
function arrivalsOf(frame: IceAndFireFrame): Arrival[] {
  return [
    ...ordered(frame, 'trained', ({ id }) => id).map(({ mark: { id, level, x, y }, when }) => ({
      key: `t${id}`,
      at: { x, y },
      kind: 'trained' as const,
      when,
      title: `Trained level ${level} unit at ${x},${y}`,
    })),
    ...ordered(frame, 'built', ({ x, y }) => SIZE * y + x).map(
      ({ mark: { kind, x, y }, when }) => ({
        key: `b${x},${y}`,
        at: { x, y },
        kind: 'built' as const,
        when,
        title: `Built ${kind} at ${x},${y}`,
      }),
    ),
  ];
}

/** What the last turn trained, built and removed: under all the pieces. */
export function CellMarks({ frame, grows, tints }: MarksProps) {
  const arrivals = arrivalsOf(frame);
  const removed = ordered(frame, 'removed', ({ id }) => id);
  if (arrivals.length + removed.length === 0) return null;
  return (
    <g className="cell-marks">
      {arrivals.map(({ key, at, kind, when, title }) => (
        <Cell
          key={key}
          at={at}
          name={`${kind}${when}`}
          grows={grows}
          title={title}
          fill={tints.colours[side(frame.last?.seat ?? seatIn(frame, at.x, at.y))]}
        />
      ))}
      {removed.map(({ mark, when }) => (
        <Ring
          key={mark.id}
          at={mark}
          name={`emptied${when}`}
          grows={grows}
          fill={gradient(tints, 'ring', mark.owner)}
        />
      ))}
    </g>
  );
}

/** The outlines of the cells filled, and of those of the units that can still move: over the pieces. */
export function CellOutlines({
  frame,
  grows,
  tints,
  movable,
}: MarksProps & {
  /** In the turn editor, unless the board shows where a unit can go. */
  movable: ReadonlySet<number> | undefined;
}) {
  return (
    <g className="outlines">
      {arrivalsOf(frame).map(({ key, at, when }) => (
        <Cell
          key={key}
          at={at}
          name={`outline${when}`}
          grows={grows}
          stroke={tints.colours[side(frame.last?.seat ?? seatIn(frame, at.x, at.y))]}
        />
      ))}
      {frame.units
        .filter(({ id }) => movable?.has(id) === true)
        .map((unit) => (
          <Cell
            key={unit.id}
            at={unit}
            name="outline movable"
            grows={false}
            stroke={tints.colours[side(unit.owner)]}
          />
        ))}
    </g>
  );
}

/**
 * The last turn's moves: at the foot of each unit that moved, a streak from the cell it left. A
 * streak that comes with a change of position grows behind its unit as it glides (board.css).
 */
export function Trails({ frame, grows, tints }: MarksProps) {
  const seatOf = new Map(frame.units.map((unit) => [unit.id, unit.owner]));
  const trails = ordered(frame, 'moved', ({ id }) => id).filter(
    ({ mark: { from, to } }) => from[0] !== to[0] || from[1] !== to[1],
  );
  if (trails.length === 0) return null;
  return (
    <g className="trails">
      {trails.map(({ mark, when }) => (
        <Trail
          key={`${mark.id} ${mark.from[0]},${mark.from[1]}`}
          move={mark}
          name={`move${when}`}
          grows={grows}
          fill={gradient(tints, 'streak', seatOf.get(mark.id) ?? seatIn(frame, ...mark.to))}
        />
      ))}
    </g>
  );
}

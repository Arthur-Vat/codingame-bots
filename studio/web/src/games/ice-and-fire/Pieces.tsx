import type { CSSProperties } from 'react';
import { doomNote, kindName, seatName, type Building, type Marks, type Point } from './view';
import { pieceUrl, sideName } from './themes';
import type { Level, Seat, Unit } from './view';

export const side = (seat: Seat): 'r' | 'b' => (seat === 0 ? 'r' : 'b');

const CROSS_PATH = 'M.3 .3L.7 .7M.7 .3L.3 .7';

/** A piece, drawn at the full cell: its drawing carries its own margins and shadow. */
export function Piece({ href }: { href: string }) {
  return <image href={href} x={0} y={0} width={1} height={1} />;
}

/** Where a unit stands, or is held: board.css places it there, and may glide it. */
export const standingAt = ([x, y]: Point): CSSProperties =>
  ({ '--at-x': `${x}px`, '--at-y': `${y}px` }) as CSSProperties;

export const unitUrl = (theme: string, { owner, level }: Pick<Unit, 'owner' | 'level'>): string =>
  pieceUrl(theme, `unit-${sideName(owner)}-${level}`);

export const buildingUrl = (
  theme: string,
  { owner, kind }: Pick<Building, 'owner' | 'kind'>,
): string => pieceUrl(theme, `${kind}-${sideName(owner)}`);

/** A building; a `fresh` one was not there in the position before, and fades in (board.css). */
export function BuildingMark({
  building,
  theme,
  fresh = false,
}: {
  building: Building;
  theme: string;
  fresh?: boolean;
}) {
  const { owner, kind, x, y } = building;
  const name = `${seatName(owner)} ${kindName(kind)} at ${x},${y}`;
  return (
    <g
      className={`building ${kind} ${side(owner)}${fresh ? ' fresh' : ''}`}
      transform={`translate(${x} ${y})`}
    >
      <title>{name}</title>
      <Piece href={buildingUrl(theme, building)} />
    </g>
  );
}

/**
 * A unit; one on a cut-off cell is drawn faded, since it dies at its owner's next turn. It stands
 * at `at`, its cell but for one just dropped, and glides there (board.css).
 */
export function UnitMark({
  unit,
  at = [unit.x, unit.y],
  doomed,
  theme,
  state,
}: {
  unit: Unit;
  at?: Point | undefined;
  doomed: boolean;
  theme: string;
  /** For board.css: `fresh`, `lifted` (its place while it is dragged) or `dropped`. */
  state: string;
}) {
  const { owner, level, x, y } = unit;
  return (
    <g
      className={`unit ${side(owner)}${doomed ? ' doomed' : ''}${state === '' ? '' : ` ${state}`}`}
      style={standingAt(at)}
    >
      <title>{`${seatName(owner)} unit level ${level} at ${x},${y}${doomed ? `, ${doomNote(unit)}` : ''}`}</title>
      <Piece href={unitUrl(theme, unit)} />
    </g>
  );
}

interface RemovedProps {
  owner: Seat;
  level: Level;
  x: number;
  y: number;
  theme: string;
}

/** A unit the turn removed: its piece, faded, under a cross. */
function RemovedMark({ owner, level, x, y, theme }: RemovedProps) {
  return (
    <g className={`removed ${side(owner)}`} transform={`translate(${x} ${y})`}>
      <title>{`${seatName(owner)} unit level ${level} removed at ${x},${y}`}</title>
      <g className="faded">
        <Piece href={unitUrl(theme, { owner, level })} />
      </g>
      <path className="cross casing" d={CROSS_PATH} />
      <path className="cross" d={CROSS_PATH} />
    </g>
  );
}

/** The crosses of the units removed. */
export function RemovedUnits({
  marks,
  earlier,
  theme,
}: {
  marks: Marks;
  earlier: boolean;
  theme: string;
}) {
  if (marks.removed.length === 0) return null;
  return (
    <g className={earlier ? 'removed-units earlier' : 'removed-units'}>
      {marks.removed.map(({ id, owner, level, x, y }) => (
        <RemovedMark key={id} owner={owner} level={level} x={x} y={y} theme={theme} />
      ))}
    </g>
  );
}

import { Piece, unitUrl } from './Pieces';
import type { IceAndFireFrame, Marks } from './view';

const style = () => localStorage.getItem('studio.moves') ?? 'trail';

export function MoveMarks({
  marks,
  frame,
  theme,
  earlier,
}: {
  marks: Marks;
  frame: IceAndFireFrame;
  theme: string;
  earlier: boolean;
}) {
  const how = style();
  if (marks.moved.length === 0 || how === 'arrow') return null;
  const busy = new Set(frame.units.map((u) => `${u.x},${u.y}`));
  return (
    <g className={`moves ${how}${earlier ? ' earlier-moves' : ''}`}>
      <defs>
        {(['r', 'b'] as const).map((s) => (
          <linearGradient key={s} id={`iaf-trail-${s}`}>
            <stop offset="0" stopColor={s === 'r' ? '#c8321c' : '#1f5fd0'} stopOpacity="0" />
            <stop offset="1" stopColor={s === 'r' ? '#c8321c' : '#1f5fd0'} stopOpacity="0.62" />
          </linearGradient>
        ))}
        <linearGradient id="iaf-trail">
          <stop offset="0" stopColor="#fff" stopOpacity="0" />
          <stop offset="0.35" stopColor="#fff" stopOpacity="0.35" />
          <stop offset="1" stopColor="#fff" stopOpacity="0.95" />
        </linearGradient>
      </defs>
      {marks.moved.map(({ id, from, to }) => {
        const unit = frame.units.find((u) => u.id === id);
        const angle = (Math.atan2(to[1] - from[1], to[0] - from[0]) * 180) / Math.PI;
        const place = `translate(${from[0] + 0.5} ${from[1] + 0.5}) rotate(${angle})`;
        if (how.startsWith('trail'))
          return (
            <g key={id} transform={place}>
              <path className="trail-edge" d="M-.18 0L1 -.3A.3 .3 0 0 1 1 .3Z" />
              <path
                d="M-.18 0L1 -.3A.3 .3 0 0 1 1 .3Z"
                fill={
                  style() === 'trail'
                    ? `url(#iaf-trail-${unit?.owner === 1 ? 'b' : 'r'})`
                    : 'url(#iaf-trail)'
                }
              />
            </g>
          );
        if (how === 'dots')
          return (
            <g key={id} transform={place}>
              {[
                [0, 0.075],
                [0.25, 0.09],
                [0.5, 0.105],
              ].map(([x, r]) => (
                <circle key={x} className="dot" cx={x} cy={0} r={r} />
              ))}
            </g>
          );
        if (how === 'frame')
          return (
            <g key={id} className={unit?.owner === 1 ? 'by-blue' : 'by-red'}>
              <rect
                className="frame-from"
                x={from[0] + 0.07}
                y={from[1] + 0.07}
                width={0.86}
                height={0.86}
                rx={0.12}
              />
              <rect
                className="frame-to"
                x={to[0] + 0.045}
                y={to[1] + 0.045}
                width={0.91}
                height={0.91}
                rx={0.12}
              />
            </g>
          );
        if (how === 'cells')
          return (
            <g key={id}>
              <rect className="cell-from" x={from[0]} y={from[1]} width={1} height={1} />
              <rect className="cell-to" x={to[0]} y={to[1]} width={1} height={1} />
            </g>
          );
        return unit === undefined || busy.has(from.join()) ? null : (
          <g key={id} className="ghost" transform={`translate(${from[0]} ${from[1]})`}>
            <Piece href={unitUrl(theme, unit)} />
          </g>
        );
      })}
    </g>
  );
}

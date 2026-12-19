import { useGameTheme } from '../../gameThemes';
import { useEditProps } from './Editor';
import { BoltIcon, CoinIcon, TrendIcon } from './icons';
import { pieceThemeOf, pieceUrl, sideName } from './themes';
import { asIceAndFireFrame, TURNS } from './view';

/** A seat's headquarters, in the chosen pieces, on a square tinted with the seat's side. */
export function SeatAvatar({ seat }: { seat: number }) {
  const pieces = pieceThemeOf(useGameTheme('ice-and-fire').pieces).id;
  const side = seat === 0 ? 0 : 1;
  return (
    <span className={`avatar seat-${side}`} aria-hidden="true">
      <img src={pieceUrl(pieces, `hq-${sideName(side)}`)} alt="" />
    </span>
  );
}

/**
 * A seat's gold, income and military power as chips with icons, for the player's strip. On the
 * human's turn, the seat that plays shows them after the actions listed so far.
 */
export function SeatStats({
  frame,
  seat,
  interactive,
}: {
  frame: unknown;
  seat: number;
  interactive: boolean;
}) {
  const editing = useEditProps();
  const checked = interactive && editing !== null ? editing.frame : asIceAndFireFrame(frame);
  if (checked === null || (seat !== 0 && seat !== 1)) return null;
  const gold = checked.gold[seat];
  const income = checked.income[seat];
  const power = checked.military[seat];
  // The seat that plays hears its gold change as it lists actions.
  const playing = interactive && editing !== null && editing.edit.seat === seat;
  return (
    <span className="stats" aria-live={playing ? 'polite' : undefined}>
      <span
        className="stat"
        role="img"
        aria-label={`${gold} gold, income ${income >= 0 ? '+' : ''}${income}`}
        title="Gold and income"
      >
        <CoinIcon />
        {gold}
        <small>
          <TrendIcon down={income < 0} />
          {Math.abs(income)}
        </small>
      </span>
      <span className="stat" role="img" aria-label={`military power ${power}`} title="Power">
        <BoltIcon />
        {power}
      </span>
    </span>
  );
}

/** The game turn out of the game's turns, as "4/100". */
export function turnCounter(frame: unknown): string | null {
  const checked = asIceAndFireFrame(frame);
  return checked === null ? null : `${checked.turn}/${TURNS}`;
}

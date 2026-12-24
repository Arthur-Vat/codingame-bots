import { splitName } from './labels';

/** A player's name in a strip: when the room is short, its end stays. */
export function PlayerName({ name }: { name: string }) {
  const [head, tail] = splitName(name);
  return (
    <b className="pname" title={name}>
      <span className="head">{head}</span>
      {tail !== '' && <span className="tail">{tail}</span>}
    </b>
  );
}

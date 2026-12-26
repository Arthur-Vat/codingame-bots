import picture from './thumb.webp';

/** The game's picture on the home page's card: a game in progress, as the board draws it with the Kupka theme. */
export function IceAndFireThumb() {
  return <img src={picture} width={640} height={640} alt="A game in progress: fire against ice" />;
}

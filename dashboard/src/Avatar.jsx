import { lookOf, pictureOf } from './friends/look.js';

/**
 * A person as their animal, on a disc in their planet's colour. `listening` puts the headphones on
 * and lets it nod along.
 */
export default function Avatar({ username, size = 32, listening = false, className = '' }) {
  const look = lookOf(username);
  return (
    <span
      className={`avatar ${listening ? 'is-listening' : ''} ${className}`}
      style={{ width: size, height: size, background: look.planet.page }}
    >
      <img src={pictureOf(look, listening ? 'listen' : 'face')} alt="" draggable="false" />
    </span>
  );
}

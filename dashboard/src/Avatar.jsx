import { pictureOf } from './friends/look.js';
import { usePerson } from './friends/people.js';

/**
 * A person as their animal, on a disc in their planet's colour. `listening` puts the headphones on
 * and lets it nod along. The disc stays empty until it is known who they are.
 */
export default function Avatar({ username, size = 32, listening = false, className = '' }) {
  const { look } = usePerson(username);
  return (
    <span
      className={`avatar ${listening ? 'is-listening' : ''} ${className}`}
      style={{ width: size, height: size, background: look?.planet.page }}
    >
      {look && <img src={pictureOf(look, listening ? 'listen' : 'face')} alt="" draggable="false" referrerPolicy="no-referrer" />}
    </span>
  );
}

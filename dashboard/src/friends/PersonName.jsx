import { usePerson } from './people.js';

/** What a person is called. `at` marks a bare username as one: a kolbxyz name needs no mark. */
export default function PersonName({ username, at = false }) {
  const { name, account } = usePerson(username);
  return <>{at && name && !account ? `@${name}` : name}</>;
}

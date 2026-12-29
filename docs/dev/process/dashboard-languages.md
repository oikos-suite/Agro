# The Dashboard's Languages

The dashboard speaks English and French. Whose language it is, and how it follows the kolbxyz
account, is in [Signing in with kolbxyz](../architecture/kolbxyz-sign-in.md#the-language).

## Writing a text

It is written in English, where it is shown, and its English words are its key:

| Call | For |
| --- | --- |
| `tr('Renamed to “{0}”.', name)` | A text. `{0}`, `{1}`… take what follows it. |
| `many(n, '{0} play', '{0} plays')` | A text that goes with a number. `{0}` is the number, written as the language does. |
| `rich('Shown <b>once</b>.', { a: (inside) => <a …>{inside}</a> })` | A sentence with an element in it. `<b>` and `<code>` need nothing more. |
| `said('This week')` | A word of a table, read before the language is known. Whoever shows it passes it to `tr`. |
| `number`, `day`, `moment` | Numbers and dates. |

- **Never call `tr` outside a component or a function**: a constant is read once, and would stay in
  the language the page opened in.
- Never put a sentence together from pieces. The order of words is not the same everywhere.
- What the server says is in English and goes through `tr` as well: its sentences are in `told.js`.

Then give it its French, in the file of its subject under `dashboard/src/language/french/`. French
says "vous", as Wanda does. `npm test` fails on a text that has no French, on French that no text uses,
and on a page that shows words of the other language.

## Adding a language

A folder beside `french/` with the same keys, a line in `LANGUAGES` and one in `BOOKS`
(`dashboard/src/language/tr.js`). The kolbxyz account has to know it too, or it refuses it.

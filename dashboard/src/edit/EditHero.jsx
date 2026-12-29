import { ImageIcon } from 'lucide-react';
import { tr } from '../language/tr.js';

/** One field of the hero, typed in place. Empty with a "Several" hint when the tracks disagree. */
function Field({ label, value, several, hint, onChange, className = '', width }) {
  return (
    <input className={`ed-field ${className}`} aria-label={label} value={value}
      placeholder={several ? tr('Several') : hint || label} style={width ? { width } : undefined}
      onChange={(e) => onChange(e.target.value)} />
  );
}

/**
 * The album hero in edit mode: the cover (pressing it opens the cover picker), and the album fields
 * as inputs where the text was.
 */
export default function EditHero({ draft, several, artistHint, coverSrc, coverLabel, onField, onCover, meta }) {
  const set = (field) => (value) => onField(field, value);
  return (
    <section className="detail-hero ed-hero">
      <div className="detail-cover ed-hero-cover">
        <button type="button" className="ed-cover-press" onClick={onCover} aria-label={tr('Change the cover')}>
          {coverSrc ? <img src={coverSrc} alt="" /> : <ImageIcon size={56} />}
          <span className="ed-cover-tag"><ImageIcon size={15} /> {coverLabel}</span>
        </button>
      </div>
      <div className="detail-meta ed-hero-meta">
        <div className="detail-kind">{tr('Album · editing')}</div>
        <h2 className="detail-title">
          <Field label={tr('Album title')} value={draft.album.album} several={several.album} onChange={set('album')} />
        </h2>
        <div className="detail-byline ed-byline">
          <strong>
            <Field label={tr('Album artist')} value={draft.album.albumArtist} several={several.albumArtist} hint={artistHint}
              onChange={set('albumArtist')} width={190} />
          </strong>
          <span>·</span>
          <Field label={tr('Year')} value={draft.album.year} several={several.year} onChange={set('year')} width={84} />
          <span>·</span>
          <Field label={tr('Genre')} value={draft.album.genre} several={several.genre} onChange={set('genre')} width={140} />
          <span>· {meta}</span>
        </div>
      </div>
    </section>
  );
}

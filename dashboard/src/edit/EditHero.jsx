import { ImageIcon } from 'lucide-react';
import { shapeMask } from '../expressive/shapes.js';
import Shape from './Shape.jsx';

/** One field of the hero, typed in place. Empty with a "Several" hint when the tracks disagree. */
function Field({ label, value, several, hint, onChange, className = '', width }) {
  return (
    <input className={`ed-field ${className}`} aria-label={label} value={value}
      placeholder={several ? 'Several' : hint || label} style={width ? { width } : undefined}
      onChange={(e) => onChange(e.target.value)} />
  );
}

/**
 * The album hero in edit mode: the cover cut to a slowly turning cookie (pressing it opens the
 * cover picker), and the album fields as inputs where the text was.
 */
export default function EditHero({ draft, several, artistHint, coverSrc, coverLabel, onField, onCover, meta }) {
  const set = (field) => (value) => onField(field, value);
  return (
    <section className="detail-hero hero-tint ed-hero">
      <div className="detail-cover ed-hero-cover">
        <button type="button" className="ed-cover-press" onClick={onCover} aria-label="Change the cover">
          {coverSrc ? (
            <img src={coverSrc} alt="" className="ed-cover-cut" style={{ mask: shapeMask('cookie'), WebkitMask: shapeMask('cookie') }} />
          ) : (
            <Shape shape="cookie" size={220} spin><ImageIcon size={56} /></Shape>
          )}
          <span className="ed-cover-tag"><ImageIcon size={13} /> {coverLabel}</span>
        </button>
      </div>
      <div className="detail-meta ed-hero-meta">
        <div className="detail-kind">Album · editing</div>
        <h2 className="detail-title">
          <Field label="Album title" value={draft.album.album} several={several.album} onChange={set('album')} />
        </h2>
        <div className="detail-byline ed-byline">
          <strong>
            <Field label="Album artist" value={draft.album.albumArtist} several={several.albumArtist} hint={artistHint}
              onChange={set('albumArtist')} width={170} />
          </strong>
          <span>·</span>
          <Field label="Year" value={draft.album.year} several={several.year} onChange={set('year')} width={64} />
          <span>·</span>
          <Field label="Genre" value={draft.album.genre} several={several.genre} onChange={set('genre')} width={120} />
          <span>· {meta}</span>
        </div>
      </div>
    </section>
  );
}

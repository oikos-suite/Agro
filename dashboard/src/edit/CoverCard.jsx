import { useRef } from 'react';
import { ImageIcon, Upload } from 'lucide-react';
import { formatBytes } from '../api.js';
import { tr } from '../language/tr.js';

/**
 * Where the new cover comes from: the one already in the files, or an image of your own (browse,
 * drop it anywhere on the page, or paste it). The chosen one sits on amber.
 */
export default function CoverCard({ currentSrc, picked, onPick, onKeep }) {
  const input = useRef(null);
  const options = [
    {
      key: 'files',
      label: tr('In the files'),
      meta: currentSrc ? tr('What the album shows now') : tr('No cover yet'),
      src: currentSrc,
      on: !picked,
      act: onKeep,
    },
    {
      key: 'mine',
      label: picked ? picked.name : tr('Your image'),
      meta: picked ? `${formatBytes(picked.size)} · ${picked.type === 'image/png' ? 'PNG' : 'JPEG'}` : tr('Drop, paste or browse'),
      src: picked?.url,
      on: Boolean(picked),
      act: () => input.current?.click(),
    },
  ];
  return (
    <div className="card ed-pop ed-cover-card">
      <div className="card-header">
        <div>
          <div className="card-title"><ImageIcon size={18} /> {tr('Cover')}</div>
          <div className="card-subtitle">{tr('Pick one, or drop a JPEG or PNG anywhere on the page.')}</div>
        </div>
      </div>
      <div className="ed-covers">
        {options.map((o) => (
          <button key={o.key} type="button" className={o.on ? 'ed-cover-opt on' : 'ed-cover-opt'} onClick={o.act}>
            <span className="ed-cover-thumb">
              {o.src ? <img src={o.src} alt="" /> : o.key === 'mine' ? <Upload size={30} /> : <ImageIcon size={30} />}
            </span>
            <b>{o.label}</b>
            <small>{o.meta}</small>
          </button>
        ))}
      </div>
      <input ref={input} type="file" accept="image/jpeg,image/png" hidden
        onChange={(e) => e.target.files?.[0] && onPick(e.target.files[0])} />
    </div>
  );
}

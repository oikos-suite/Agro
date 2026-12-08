import { useRef } from 'react';
import { ImageIcon, Upload } from 'lucide-react';
import { shapeMask } from '../expressive/shapes.js';
import Shape from './Shape.jsx';

/**
 * Where the new cover comes from: the one already in the files, or an image of your own (browse,
 * drop it anywhere on the page, or paste it). The chosen one wears the cookie; the others keep
 * their own shapes, and morph when picked.
 */
export default function CoverCard({ currentSrc, picked, onPick, onKeep }) {
  const input = useRef(null);
  const options = [
    {
      key: 'files',
      label: 'In the files',
      meta: currentSrc ? 'What the album shows now' : 'No cover yet',
      shape: 'circle',
      src: currentSrc,
      on: !picked,
      act: onKeep,
    },
    {
      key: 'mine',
      label: picked ? picked.name : 'Your image',
      meta: picked ? `${Math.round(picked.size / 1024)} KB · ${picked.type === 'image/png' ? 'PNG' : 'JPEG'}` : 'Drop, paste or browse',
      shape: 'flower',
      src: picked?.url,
      on: Boolean(picked),
      act: () => input.current?.click(),
    },
  ];
  return (
    <div className="card ed-pop ed-cover-card">
      <div className="card-header">
        <div>
          <div className="card-title"><ImageIcon size={18} /> Cover</div>
          <div className="card-subtitle">Pick one, or drop a JPEG or PNG anywhere on the page.</div>
        </div>
      </div>
      <div className="ed-covers">
        {options.map((o) => (
          <button key={o.key} type="button" className={o.on ? 'ed-cover-opt on' : 'ed-cover-opt'} onClick={o.act}>
            {o.src ? (
              <img src={o.src} alt="" className="ed-cover-thumb"
                style={{ mask: shapeMask(o.on ? 'cookie' : o.shape), WebkitMask: shapeMask(o.on ? 'cookie' : o.shape) }} />
            ) : (
              <Shape shape={o.on ? 'cookie' : o.shape} size={116} className="ed-cover-empty">
                {o.key === 'mine' ? <Upload size={30} /> : <ImageIcon size={30} />}
              </Shape>
            )}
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

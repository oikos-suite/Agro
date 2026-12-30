import { tr } from '../language/tr.js';

/** A tab's sub-pages as one line of names: `pages` is `[{ id, label }]`. */
export default function SubTabs({ pages, active, onOpen, children }) {
  return (
    <div className="subtabs-row">
      <div className="segmented" role="tablist">
        {pages.map(({ id, label }) => (
          <button
            key={id}
            role="tab"
            aria-selected={active === id}
            className={`segmented-btn ${active === id ? 'active' : ''}`}
            onClick={() => onOpen(id)}
          >
            {tr(label)}
          </button>
        ))}
      </div>
      {children}
    </div>
  );
}

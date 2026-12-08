import { PATHS } from '../expressive/shapes.js';

/**
 * A Material 3 Expressive shape that morphs. Every outline in shapes.js has the same number of
 * points, so changing `shape` animates the path from one to the other through the CSS `d`
 * transition in edit.css, rather than swapping it.
 */
export default function Shape({ shape = 'cookie', size, fill, spin = false, className = '', children }) {
  return (
    <span className={`shape-box ${className}`} style={size ? { width: size, height: size } : undefined}>
      <svg className={spin ? 'xs spin' : 'xs'} viewBox="0 0 100 100" aria-hidden="true">
        <path style={{ d: `path("${PATHS[shape]}")`, fill }} />
      </svg>
      {children}
    </span>
  );
}

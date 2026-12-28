/** A drawing on a soft round disc: what a tile or a line is about, at a glance. */
export default function Disc({ size, className = '', children }) {
  return <span className={`disc ${className}`} style={{ width: size, height: size }}>{children}</span>;
}

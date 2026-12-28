import React from 'react';

/** The horse. The name is always written beside it, so it is not read out a second time. */
export default function AgroLogo({ size = 32, className = '' }) {
  return (
    <img
      src="/agro-logo.png"
      alt=""
      width={size}
      height={size}
      className={className}
      style={{
        display: 'inline-block',
        verticalAlign: 'middle',
        flexShrink: 0,
        borderRadius: `${size * 0.28}px`,
        objectFit: 'contain',
      }}
    />
  );
}

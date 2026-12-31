import React from 'react';

export type IconName =
  | 'home'
  | 'radio'
  | 'spectrum'
  | 'lookup'
  | 'transmit'
  | 'library'
  | 'map'
  | 'engineering'
  | 'learn'
  | 'alerts'
  | 'settings';

export function SvgIcon({
  name,
  size = 18,
}: {
  name: IconName;
  size?: number;
}): React.ReactElement {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {name === 'home' ? (
        <path d="M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1z" />
      ) : null}
      {name === 'radio' ? (
        <>
          <rect x="3" y="8" width="18" height="12" rx="2" />
          <path d="M7 8l10-5" />
          <circle cx="9" cy="14" r="2" />
          <path d="M14 12h4M14 16h4" />
        </>
      ) : null}
      {name === 'spectrum' ? (
        <path d="M3 18l4-6 3 3 4-10 3 7 4-4" />
      ) : null}
      {name === 'lookup' ? (
        <>
          <circle cx="11" cy="11" r="7" />
          <path d="M20 20l-4-4" />
        </>
      ) : null}
      {name === 'transmit' ? (
        <>
          <path d="M12 12v9M8 15a5 5 0 0 1 8 0M5 12a9 9 0 0 1 14 0" />
          <circle cx="12" cy="12" r="1.5" />
        </>
      ) : null}
      {name === 'library' ? (
        <path d="M4 5h4v14H4zM10 5h4v14h-4zM16 5l4 1-2 13-4-1z" />
      ) : null}
      {name === 'map' ? (
        <>
          <circle cx="12" cy="12" r="9" />
          <circle cx="12" cy="12" r="4" />
          <path d="M12 3v18M3 12h18" />
        </>
      ) : null}
      {name === 'engineering' ? (
        <path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L4 17l3 3 5.3-5.3a4 4 0 0 0 5.4-5.4l-2.5 2.5-2-2z" />
      ) : null}
      {name === 'learn' ? (
        <>
          <path d="M2 9l10-5 10 5-10 5z" />
          <path d="M6 11.5V16c0 1.7 2.7 3 6 3s6-1.3 6-3v-4.5" />
        </>
      ) : null}
      {name === 'alerts' ? (
        <>
          <path d="M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
          <path d="M10.5 21h3" />
        </>
      ) : null}
      {name === 'settings' ? (
        <>
          <circle cx="12" cy="12" r="3" />
          <path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1L7 17M17 7l2.1-2.1" />
        </>
      ) : null}
    </svg>
  );
}

export function LogoMark({ className }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 512 512"
      className={className}
      aria-hidden="true"
      fill="none"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <rect x="144" y="64" width="224" height="384" rx="56" strokeWidth="36" />
      <path d="M 316 168 C 329 206, 300 238, 275 253" strokeWidth="22" />
      <path d="M 316 168 L 321 193 M 316 168 L 292 173" strokeWidth="20" />
      <g fill="currentColor" stroke="none">
        <rect x="218" y="100" width="76" height="22" rx="11" />
        <path
          fillRule="evenodd"
          d="M 256 192 A 70 70 0 1 1 255.99 192 Z M 256 206 A 56 56 0 1 0 256.01 206 Z"
        />
        <path
          fillRule="evenodd"
          d="M 256 218 A 44 44 0 1 1 255.99 218 Z M 256 234 A 28 28 0 1 0 256.01 234 Z"
        />
        <circle cx="256" cy="262" r="17" />
        <rect x="220" y="404" width="72" height="18" rx="9" />
      </g>
    </svg>
  );
}

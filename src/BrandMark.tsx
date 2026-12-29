export function ZenvelliaMark({ size = 32, dark = true }: { size?: number; dark?: boolean }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 512 512"
      aria-hidden="true"
      className="zenvellia-mark-svg"
    >
      <rect width="512" height="512" rx="112" fill={dark ? '#1f2937' : '#0d47a1'} />
      <path
        d="M124 236C124 159.78 183.1 98 256 98C328.9 98 388 159.78 388 236V396C388 404.84 380.84 412 372 412H140C131.16 412 124 404.84 124 396V236Z"
        fill="#1976d2"
      />
      <path
        d="M172 242C172 192.29 209.61 152 256 152C302.39 152 340 192.29 340 242V382H172V242Z"
        fill="#ffc107"
      />
      <path
        d="M172 242C172 197.82 204.2 160.8 246 153.2L246 386L172 386V242Z"
        fill="#ffffff"
      />
      <circle cx="222" cy="276" r="11" fill="#1f2937" />
      <rect x="110" y="380" width="292" height="32" rx="16" fill="#0f172a" />
    </svg>
  )
}

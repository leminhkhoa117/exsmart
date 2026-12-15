/**
 * Doodle cho các trạng thái loading của Research, vẽ theo ngôn ngữ trang
 * giới thiệu: sách mở với dòng chữ đứt chạy (protocol-dash), kettlebell
 * vàng nhấp nhô (doodle-bob) và chấm đỏ tỏa vòng (pin-pulse). Các vòng lặp
 * này đã được tắt trong khối prefers-reduced-motion của index.css.
 */
export function formatElapsed(seconds) {
  const total = Math.max(0, Number(seconds) || 0);
  if (total < 60) return total.toFixed(1) + 's';
  const minutes = Math.floor(total / 60);
  const rest = (total - minutes * 60).toFixed(1);
  return minutes + 'm ' + rest + 's';
}

export default function ResearchDoodle({ size = 56, className = '' }) {
  return (
    <svg
      viewBox="0 0 64 64"
      width={size}
      height={size}
      className={className}
      fill="none"
      aria-hidden="true"
    >
      {/* Chấm đỏ tỏa vòng ở góc trên trái */}
      <circle cx="15" cy="13" r="4" className="pin-pulse" stroke="#ff6b5a" strokeWidth="1.6" />
      <circle cx="15" cy="13" r="3" fill="#ff6b5a" stroke="currentColor" strokeWidth="1.4" />

      {/* Kettlebell vàng nhấp nhô phía trên trang phải */}
      <g className="doodle-bob">
        <path d="M47.5 12a5.5 5.5 0 0 1 5 3" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" />
        <circle cx="50" cy="21" r="7.5" fill="#ffd84d" stroke="currentColor" strokeWidth="2.2" />
        <circle cx="50" cy="21" r="2.4" fill="currentColor" opacity="0.65" />
      </g>

      {/* Sách mở */}
      <path
        d="M9 26c7.5-4.5 16-5.5 23-1.5 7-4 15.5-3 23 1.5v22c-7.5-4.5-16-5.5-23-1.5-7-4-15.5-3-23 1.5Z"
        fill="currentColor"
        fillOpacity="0.07"
        stroke="currentColor"
        strokeWidth="2.4"
        strokeLinejoin="round"
      />
      <path d="M32 24.5v22" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />

      {/* Dòng chữ trên trang chạy đuổi nhau */}
      <path
        d="M14.5 32.5c4.5-2 8.5-2 12.5 0"
        className="protocol-dash"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeDasharray="4 4"
        opacity="0.65"
      />
      <path
        d="M14.5 39.5c4.5-2 8.5-2 12.5 0"
        className="protocol-dash"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeDasharray="4 4"
        opacity="0.45"
      />
      <path
        d="M37 32.5c4-2 8-2 12.5 0"
        className="protocol-dash"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeDasharray="4 4"
        opacity="0.65"
      />
      <path
        d="M37 39.5c4-2 8-2 12.5 0"
        className="protocol-dash"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeDasharray="4 4"
        opacity="0.45"
      />
    </svg>
  );
}

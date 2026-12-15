/**
 * Logo PT Brain: vòng tròn + quỹ đạo nguyên tử + người chạy (gym & science).
 * Dùng chung asset /logo-mark.png để header, favicon và icon PWA luôn khớp nhau.
 * Logo luôn đi kèm wordmark ở header/auth nên được đánh dấu trang trí (alt rỗng).
 */
export default function BrandLogo({ size = 40, className = '', glow = false }) {
  return (
    <span
      className={`relative inline-grid shrink-0 place-items-center ${className}`}
      style={{ width: size, height: size }}
      aria-hidden="true"
    >
      {glow && (
        <span
          className="absolute inset-0 translate-x-1 translate-y-1 rounded-full bg-[#ffd84d]"
          aria-hidden="true"
        />
      )}
      <img
        src="/logo-mark.png"
        width={size}
        height={size}
        alt=""
        className="relative h-full w-full drop-shadow-[2px_2px_0_rgba(30,29,27,0.45)] dark:drop-shadow-[2px_2px_0_rgba(0,0,0,0.65)]"
        draggable="false"
      />
    </span>
  );
}

/**
 * Doodle cho các trạng thái loading của Research, vẽ theo ngôn ngữ trang
 * giới thiệu: sách mở dày dặn với dòng chữ đứt chạy (protocol-dash), kettlebell
 * vàng nhấp nhô (doodle-bob), kính lúp mini và chấm đỏ tỏa vòng (pin-pulse).
 * Các vòng lặp này đã được tắt trong khối prefers-reduced-motion của index.css.
 */
export function formatElapsed(seconds) {
  const total = Math.max(0, Number(seconds) || 0);
  if (total < 60) return total.toFixed(1) + 's';
  const minutes = Math.floor(total / 60);
  const rest = (total - minutes * 60).toFixed(1);
  return minutes + 'm ' + rest + 's';
}

// Bảng màu phẳng cho vật thể; nét chính và chữ luôn dùng currentColor để đổi theo nền.
const YEL = '#ffd84d';
const RED = '#ff6b5a';
const BLU = '#7fc8f8';
const GRN = '#9bd770';
const PUR = '#b79cff';
const PAPER = '#fffdf6';

// Khối sách: bìa ngoài, dải gáy xanh lộ dưới chân trang và đường mép trang.
const BOOK_BASE =
  'M3.8 31C9.8 26.4 17.4 24.6 24.5 26.6C31.6 24.6 39.2 26.4 45.2 31V57.3C39.2 51.4 31.1 50.4 24.5 54C17.9 50.4 9.8 51.4 3.8 57.3Z';
const BOOK_STRIP =
  'M3.8 53.6C9.8 47.7 17.9 46.7 24.5 50.3C31.1 46.7 39.2 47.7 45.2 53.6V57.3C39.2 51.4 31.1 50.4 24.5 54C17.9 50.4 9.8 51.4 3.8 57.3Z';
const BOOK_EDGE =
  'M3.8 53.6C9.8 47.7 17.9 46.7 24.5 50.3C31.1 46.7 39.2 47.7 45.2 53.6';

// Quai kettlebell và dòng chữ được tô highlight trên trang trái.
const HANDLE = 'M46.2 19.8C45.2 6.6 56 6.6 55 19.8';
const TEXT_LINE_1 = 'M9.7 39.4C12.5 37.7 16.3 37.3 20.3 38.6';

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
      <g>
        <circle cx="11.2" cy="10.8" r="5.6" className="pin-pulse" stroke={RED} strokeWidth="1.6" />
        <path
          d="M16.6 6.2 18.2 5M18 9 19.8 8.6"
          stroke={RED}
          strokeWidth="1.5"
          strokeLinecap="round"
          opacity="0.8"
        />
        <circle cx="11.2" cy="10.8" r="3.6" fill={RED} stroke="currentColor" strokeWidth="1.8" />
        <circle cx="10" cy="9.5" r="1.05" fill={PAPER} opacity="0.9" />
      </g>

      {/* Tia lấp lánh nhỏ phía trên sách */}
      <path
        d="M36 7.2 37 9 38.8 10 37 11 36 12.8 35 11 33.2 10 35 9Z"
        fill={YEL}
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinejoin="round"
      />
      <path
        d="M26.1 8.6H29.1M27.6 7.1V10.1"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        opacity="0.45"
      />

      {/* Kettlebell vàng nhấp nhô phía trên bên phải */}
      <g className="doodle-bob">
        <circle cx="50.6" cy="21.7" r="10.6" fill={YEL} opacity="0.26" />
        {/* Quai có gân grip */}
        <path d={HANDLE} stroke="currentColor" strokeWidth="5" strokeLinecap="round" />
        <path d={HANDLE} stroke={YEL} strokeWidth="2.8" strokeLinecap="round" />
        <path
          d="M47.8 10.1 49.1 11.5M50.6 8.75V11.1M53.4 10.1 52.1 11.5"
          stroke="currentColor"
          strokeWidth="1"
          strokeLinecap="round"
          opacity="0.5"
        />
        {/* Thân kettlebell */}
        <circle cx="50.6" cy="22.6" r="7.2" fill={YEL} stroke="currentColor" strokeWidth="2.3" />
        {/* Bóng đổ phẳng và highlight */}
        <path
          d="M53.6 17.17A6.2 6.2 0 1 1 45.5 26.13A6.2 6.2 0 0 0 53.6 17.17Z"
          fill="currentColor"
          opacity="0.14"
        />
        <path d="M45.7 21.7A5 5 0 0 1 47.5 18.7" stroke={PAPER} strokeWidth="1.5" strokeLinecap="round" opacity="0.9" />
        {/* Mặt cười và má hồng */}
        <circle cx="47.7" cy="22.2" r="1" fill="currentColor" />
        <circle cx="53.5" cy="22.2" r="1" fill="currentColor" />
        <path d="M47.8 25.3Q50.6 27.6 53.4 25.3" stroke="currentColor" strokeWidth="1.55" strokeLinecap="round" />
        <circle cx="46.1" cy="24.4" r="1" fill={RED} opacity="0.5" />
        <circle cx="55.1" cy="24.4" r="1" fill={RED} opacity="0.5" />
      </g>

      {/* Sách mở dày dặn */}
      <g>
        {/* Dải gáy bìa xanh lộ dưới chân trang */}
        <path d={BOOK_STRIP} fill={BLU} />
        {/* Bìa ngoài và khối trang */}
        <path
          d={BOOK_BASE}
          fill="currentColor"
          fillOpacity="0.07"
          stroke="currentColor"
          strokeWidth="2.4"
          strokeLinejoin="round"
        />
        {/* Mép trang phía trên dải gáy */}
        <path d={BOOK_EDGE} stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" opacity="0.55" />
        {/* Bóng rãnh gáy */}
        <path d="M24.5 26.6C22.2 29.8 21.1 34.6 21.1 39.4C21.1 44.2 22.2 48.7 24.5 50.3Z" fill="currentColor" opacity="0.09" />
        <path d="M24.5 26.6C26.8 29.8 27.9 34.6 27.9 39.4C27.9 44.2 26.8 48.7 24.5 50.3Z" fill="currentColor" opacity="0.09" />
        {/* Nếp gấp giữa sách */}
        <path d="M24.5 26.9C24.1 34.5 24.1 43.2 24.5 50.2" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" />

        {/* Trang trái: tiêu đề, dòng highlight vàng và chữ đứt chạy */}
        <path d="M9.5 33.7C12.5 31.8 16.5 31.4 20.7 32.9" stroke="currentColor" strokeWidth="2.3" strokeLinecap="round" opacity="0.92" />
        <path d={TEXT_LINE_1} stroke={YEL} strokeWidth="4.2" strokeLinecap="round" opacity="0.9" />
        <path
          d={TEXT_LINE_1}
          className="protocol-dash"
          stroke="currentColor"
          strokeWidth="1.7"
          strokeLinecap="round"
          strokeDasharray="1.82 2.75"
          opacity="0.8"
        />
        <path
          d="M9.7 43.6C11.9 42.4 14.5 42.2 17 43"
          className="protocol-dash"
          stroke="currentColor"
          strokeWidth="1.6"
          strokeLinecap="round"
          strokeDasharray="2.1 2.47"
          opacity="0.55"
        />
        <path d="M18.6 43.5 19.9 44.9 22.3 42" stroke={GRN} strokeWidth="2.1" strokeLinecap="round" strokeLinejoin="round" />

        {/* Trang phải: ghi chú giấy tím gấp góc và biểu đồ cột mini */}
        <g transform="rotate(5 36.8 33.1)">
          <path d="M33.6 29.4H36.8L40 32.6V36.8H33.6Z" fill={PUR} stroke="currentColor" strokeWidth="1.7" strokeLinejoin="round" />
          <path d="M36.8 29.4V32.6H40Z" fill={PAPER} stroke="currentColor" strokeWidth="1.1" strokeLinejoin="round" />
          <path d="M35.6 33.95H38.4M35.6 35.3H37.8" stroke="currentColor" strokeWidth="1.1" strokeLinecap="round" opacity="0.7" />
        </g>
        <rect x="30.2" y="43.1" width="2.5" height="2.8" rx="1" fill={BLU} />
        <rect x="33.7" y="41.4" width="2.5" height="4.5" rx="1" fill={GRN} />
        <rect x="37.2" y="39.7" width="2.5" height="6.2" rx="1" fill={PUR} />
        <path d="M29.2 45.9H40.7" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" opacity="0.8" />

        {/* Ribbon bookmark đỏ thả từ gáy sách */}
        <path d="M23.1 50.2H26.1V60.6L24.6 58.7 23.1 60.6Z" fill={RED} stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round" />
      </g>

      {/* Kính lúp mini ở góc dưới phải */}
      <g>
        <path d="M56.65 51.05 60.25 54.95" stroke="currentColor" strokeWidth="3.4" strokeLinecap="round" />
        <circle cx="53.4" cy="47.8" r="4.6" fill={BLU} fillOpacity="0.9" stroke="currentColor" strokeWidth="2.4" />
        <path d="M50.5 47A3 3 0 0 1 52.4 45" stroke={PAPER} strokeWidth="1.5" strokeLinecap="round" opacity="0.9" />
      </g>
    </svg>
  );
}

import { BLU, CREAM, INK, RED, YEL } from './palette.js';

const SKIN = '#ffdfbe';
const SHADOW = '#efa374';
const DENIM = '#438dd4';
const ARM = `M35 56 Q47 52 57 56 C69 43 88 44 98 60 Q98 50 101 39
             L116 36 C118 47 130 63 129 78 Q129 90 118 91
             C108 92 99 88 90 88 C72 91 59 89 46 83 L31 82Z`;

export default function CurlArmDoodle() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <g stroke={INK} strokeWidth="2.8" strokeLinecap="round" strokeLinejoin="round">
        <ellipse cx="79" cy="53" rx="61" ry="40" stroke="none" fill={YEL} opacity=".45" />
        <ellipse cx="80" cy="95" rx="48" ry="1.9" stroke="none" fill={INK} opacity=".12" />
        <g className="doodle-wiggle" style={{ animationDuration: '3.6s', transformOrigin: '75% 90%' }}>
        {/* Một đường bao từ vai qua mặt trong khuỷu đến cổ tay và trở về. */}
        <path fill={SKIN} stroke="none" d={ARM} />
        <g stroke="none" fill={SHADOW}>
          <path d="M42 61L59 55Q51 66 55 79C69 85 84 82 93 82Q116 89 122 80
                   Q127 73 111 40L116 36C118 47 130 63 129 78Q129 90 118 91
                   C108 92 99 88 90 88C72 91 59 89 46 83Z" />
          <path d="M60 71Q80 78 98 60C94 73 77 81 60 71" />
          <path d="M101 41L116 38L119 47Q109 51 99 49Z" />
        </g>
        <path d={ARM} />
        <path d="M63 56Q72 49 81 52M103 51Q102 56 103 59" stroke={CREAM} strokeWidth="3" />
        <path d="M98 60Q98 64 96 67M68 74Q79 77 89 70M105 63Q111 69 111 76" strokeWidth="2" />
        <path d="M59 78L57 81M63 79L61 82M120 79L118 82M123 78L121 81" strokeWidth="1.3" />

        {/* Tay áo thể thao */}
        <path fill={BLU} d="M14 85C12 61 23 44 42 46Q53 47 59 55C48 61 45 73 48 86Q29 90 14 85Z" />
        <path fill={DENIM} stroke="none" d="M15.3 83Q29 84 36 72L34 79Q39 77 45 64L46 85Q29 88.6 15.3 84.7Z" />
        <path fill={YEL} strokeWidth="2.2" d="M42 87C39 73 43 59 55 51L60 55Q46 66 49 86Z" />
        <path d="M21 64Q25 55 34 52" stroke={CREAM} />
        <path fill={CREAM} strokeWidth="1.6" d="M32 59L23 70H29L26 78L37 66H31L36 59Z" />

        {/* Đòn tạ và bàn tay cùng nghiêng theo trục cổ tay. */}
        <g transform="rotate(-8 106 22)">
          <rect x="70" y="18" width="72" height="8" rx="2" fill={CREAM} />
          <path d="M83 23L85 21M87 23L89 21M123 23L125 21M127 23L129 21" strokeWidth="1.4" />
          {[1, -1].map((side) => (
            <g key={side} transform={`translate(106 22) scale(${side} 1)`}>
              <rect x="24" y="-6" width="6" height="12" rx="2" fill={YEL} strokeWidth="2" />
              <rect x="35" y="-5" width="8" height="10" rx="2" fill={CREAM} />
              <rect x="32" y="-11" width="7" height="22" rx="2.5" fill="#bd4138" strokeWidth="2.4" />
              <rect x="28" y="-13.5" width="7" height="27" rx="2.5" fill={RED} />
              <path d="M31 -9V-4" stroke={CREAM} strokeWidth="1.6" />
            </g>
          ))}
          <path fill={SHADOW} d="M98 36Q97 31 94 28Q91 25 93 20L95 15Q97 12 100 14
                  Q102 10 106 13Q110 10 112 14Q117 12 118 17L119 23Q119 27 116 30L114 36Z" />
          <path fill={SKIN} stroke="none" d="M94 22L96 16Q97 14 100 15Q103 12 106 14
                  Q110 12 112 15Q116 13 117 18L118 22L111 23L108 25L100 23Z" />
          <path d="M100 14L99 21Q99 25 103 24Q105 24 105 21L106 13
                   M105 21Q105 26 109 24Q112 24 112 21V14M112 21Q113 25 118 22" strokeWidth="1.9" />
          <path fill={SKIN} d="M94 27Q91 23 96 21L103 19Q107 18 108 22Q108 25 102 27L101 29" strokeWidth="2.2" />
          <path d="M102 22L104 21.4" stroke={CREAM} strokeWidth="1.4" />
          <rect x="96" y="33" width="20" height="10" rx="2" fill={BLU} strokeWidth="2.5" />
          <path d="M97.3 38H114.7" stroke={CREAM} strokeLinecap="butt" strokeWidth="2.4" />
        </g>
        </g>
        <path className="idle-loop gym-pulse" style={{ animationDuration: '3.6s' }}
          d="M42 37L37 32M49 34L47 24M55 34L58 28" strokeWidth="2.5" />
        <path className="doodle-pop" style={{ animationDuration: '3.6s' }}
          fill={YEL} strokeWidth="2" d="M29 14Q30 24 38 25Q30 26 29 36Q27 26 20 25Q27 24 29 14Z" />
        <path className="doodle-pop" style={{ animationDuration: '3.6s', animationDelay: '-1.8s' }}
          fill={YEL} strokeWidth="2" d="M141 48Q142 55 148 56Q142 57 141 64Q140 57 134 56Q140 55 141 48Z" />
      </g>
    </svg>
  );
}

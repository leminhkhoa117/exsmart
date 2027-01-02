import { BLU, CREAM, INK, RED, YEL } from './palette.js';

const stride = { animationDuration: '2.6s' };

const laces = [
  'M75 39 Q78 31 85 31',
  'M84 44 Q87 36 94 36',
  'M93 49 Q96 41 103 41',
];

export default function StepShoeDoodle() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <path
        fill={BLU}
        opacity=".25"
        d="M23 55 C23 28 65 5 105 10 C144 15 148 54 126 74 C102 96 23 93 23 55Z"
      />
      <ellipse
        className="doodle-shadow"
        style={stride}
        cx="94"
        cy="91"
        rx="45"
        ry="3.5"
        fill={INK}
        fillOpacity=".35"
      />
      <g stroke={INK} strokeLinecap="round" strokeLinejoin="round" strokeWidth="2.6">
        <path d="M5 39 H16 M9 48 H14" />
        <g className="doodle-step" style={stride}>
          <g transform="translate(2 3) rotate(7 85 60)">
            {/* Heel loop, lining and tongue */}
            <path d="M33 40 L23 30 Q20 26 26 24 Q29 23 31 26 L39 37Z" fill={RED} />
            <path d="M31 35 Q35 25 51 30 Q63 34 76 27 L84 47 H34Z" fill={INK} />
            <path
              d="M58 40 L63 24 Q65 17 72 19 Q78 20 81 29 L112 48 L90 56Z"
              fill={RED}
            />
            <path d="M68 23 L73 24" stroke={CREAM} strokeWidth="1.7" />

            {/* A continuous vamp wraps over the toe. */}
            <path
              d="M25 60 Q24 52 30 35 C32 29 37 29 42 33 C52 42 61 37 71 30
                 Q76 26 82 30 L106 44 C117 50 139 43 145 59 Q149 70 117 70 H32Z"
              fill={CREAM}
              strokeWidth="3"
            />
            <path
              d="M26 49 Q36 49 40 37 C54 47 64 39 73 35 L101 56 Q108 60 113 66
                 L28 65 Q24 58 26 49Z"
              fill={BLU}
              strokeWidth="2"
            />
            <path d="M42 42 Q48 46 55 45" strokeDasharray="2 3" strokeWidth="1.2" />
            <path d="M33 55 L34 53 M39 55 L41 51 M45 55 L48 49" strokeWidth="2" />
            <path d="M51 53 L67 41 L65 47 L77 45 L61 55 L63 51Z" fill={YEL} strokeWidth="1.7" />
            <path
              d="M145 59 Q142 51 131 49 C128 57 118 61 108 65 L132 66Z"
              fill={BLU}
              strokeWidth="2"
            />
            <path d="M109 53 h.1 M115 53 h.1 M121 53 h.1 M112 57 h.1 M118 57 h.1" strokeWidth="1.8" />
            {laces.map((d) => (
              <g key={d}>
                <path d={d} strokeWidth="7" />
                <path d={d} stroke={CREAM} strokeWidth="3.2" />
              </g>
            ))}

            {/* Rocker sole and inset heel cushion */}
            <path
              d="M24 57 C42 61 55 55 75 61 C96 66 127 65 144 57
                 C147 56 148 58 147 62 C143 78 106 81 72 76
                 C52 73 30 80 23 71 Q19 65 24 58Z"
              fill={CREAM}
              strokeWidth="3"
            />
            <path
              d="M23 71 C37 74 55 67 75 71 C99 75 134 74 147 62
                 C143 78 106 81 72 76 C52 73 30 80 23 71Z"
              fill={YEL}
              strokeWidth="2"
            />
            <path d="M40 72 v4 M55 71 v4 M99 74 l-2 4 M114 73 l-2 4 M129 71 l-2 4" strokeWidth="1.7" />
            <rect x="31" y="62" width="25" height="5.5" rx="2.75" fill={RED} strokeWidth="1.6" />
            <path d="M35 64.5 H42" stroke={CREAM} strokeWidth="1.5" />
          </g>
        </g>
        <path
          d="M124 13 Q125 22 133 23 Q125 24 124 33 Q123 24 115 23 Q123 22 124 13Z"
          className="doodle-pop"
          style={{ animationDelay: '-0.6s' }}
          fill={YEL}
          strokeWidth="2"
        />
        <path
          d="M17 77 Q18 83 23 84 Q18 85 17 91 Q16 85 11 84 Q16 83 17 77Z"
          className="doodle-pop"
          style={{ animationDelay: '0.8s' }}
          fill={YEL}
          strokeWidth="1.8"
        />
      </g>
    </svg>
  );
}

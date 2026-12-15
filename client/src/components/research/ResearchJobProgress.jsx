import clsx from 'clsx';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../../styles/tokens.stylex.js';
import ResearchDoodle, { formatElapsed } from './ResearchDoodle.jsx';

const styles = stylex.create({
  card: {
    marginTop: 16,
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: '3px 3px 0 ' + sketch.shadow,
    paddingTop: 14,
    paddingBottom: 16,
    paddingLeft: 16,
    paddingRight: 16,
    '@media (min-width: 640px)': { paddingLeft: 18, paddingRight: 18 },
  },
  row: { display: 'flex', alignItems: 'center', gap: 14 },
  doodleBox: { flexShrink: 0, color: sketch.ink, lineHeight: 0 },
  titleWrap: { flexGrow: 1, minWidth: 0 },
  title: {
    margin: 0,
    fontFamily: sketch.fontSans,
    fontSize: 14.5,
    fontWeight: 800,
    lineHeight: 1.4,
    color: sketch.ink,
  },
  elapsed: {
    marginTop: 2,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    letterSpacing: '0.06em',
    color: sketch.inkMuted,
    fontVariantNumeric: 'tabular-nums',
  },
  badge: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 7,
    flexShrink: 0,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.yellow,
    color: sketch.tintInk,
    paddingTop: 4,
    paddingBottom: 4,
    paddingLeft: 10,
    paddingRight: 10,
    fontFamily: sketch.fontMono,
    fontSize: 10.5,
    fontWeight: 700,
    textTransform: 'uppercase',
    letterSpacing: '0.1em',
    whiteSpace: 'nowrap',
  },
  badgeDot: {
    width: 8,
    height: 8,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.red,
    borderWidth: 1.5,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    flexShrink: 0,
  },
  note: {
    marginTop: 10,
    marginBottom: 0,
    fontSize: 12,
    lineHeight: 1.6,
    color: sketch.inkSoft,
  },
  squiggle: { display: 'block', width: '100%', height: 10, marginTop: 12, color: sketch.lineSoft },
  track: {
    marginTop: 6,
    height: 14,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.surface2,
    overflow: 'hidden',
  },
  fill: {
    height: '100%',
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.yellow,
    transitionProperty: 'width',
    transitionDuration: '700ms',
    transitionTimingFunction: 'ease-out',
  },
});

/**
 * Loading cho các job AI ngắn trong Research (tìm bài, tạo tóm tắt nhanh).
 * Doodle sách + kettlebell của trang giới thiệu, thanh tiến trình vàng kẻ
 * sọc chạy và badge sketch — thay LatticeLoader cũ.
 */
export default function ResearchJobProgress({
  stage = 'Đang xử lý',
  elapsed = 0,
  note = 'Thường mất 20–90 giây; bài dài có thể lâu hơn. Bạn có thể rời tab, job vẫn chạy nền.',
  badge = 'Đang xử lý',
  progressBase = 8,
  progressRate = 3,
}) {
  const percent = Math.min(95, progressBase + elapsed * progressRate);
  return (
    <div {...stylex.props(styles.card)} role="status" aria-live="polite">
      <div {...stylex.props(styles.row)}>
        <span {...stylex.props(styles.doodleBox)}>
          <ResearchDoodle size={56} />
        </span>
        <div {...stylex.props(styles.titleWrap)}>
          <p {...stylex.props(styles.title)}>{stage}</p>
          <p {...stylex.props(styles.elapsed)}>Đã chạy {formatElapsed(elapsed)}</p>
        </div>
        <span {...stylex.props(styles.badge)}>
          <span className={clsx(stylex.props(styles.badgeDot).className, 'station-dot-bob')} aria-hidden="true" />
          {badge}
        </span>
      </div>
      <p {...stylex.props(styles.note)}>{note}</p>
      <svg {...stylex.props(styles.squiggle)} viewBox="0 0 300 10" preserveAspectRatio="none" aria-hidden="true">
        <path
          d="M2 6 C30 1 55 10 85 5 C115 0 140 9 170 5 C200 1 225 10 255 5 C275 2 290 6 298 5"
          className="protocol-dash"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeDasharray="5 5"
        />
      </svg>
      <div
        {...stylex.props(styles.track)}
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(percent)}
        aria-label={stage}
      >
        <div
          className={clsx(stylex.props(styles.fill).className, 'sketch-progress-stripes')}
          style={{ width: percent + '%' }}
        />
      </div>
    </div>
  );
}

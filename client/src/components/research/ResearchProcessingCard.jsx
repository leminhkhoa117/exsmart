import clsx from 'clsx';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../../styles/tokens.stylex.js';
import { Button } from '../ui.jsx';
import ResearchDoodle, { formatElapsed } from './ResearchDoodle.jsx';

const styles = stylex.create({
  card: {
    position: 'relative',
    overflow: 'hidden',
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: '5px 5px 0 ' + sketch.shadow,
  },
  inner: {
    position: 'relative',
    textAlign: 'center',
    paddingTop: 44,
    paddingBottom: 48,
    paddingLeft: 24,
    paddingRight: 24,
    backgroundImage: 'radial-gradient(circle, ' + sketch.lineSoft + ' 1px, transparent 1px)',
    backgroundSize: '22px 22px',
    '@media (min-width: 640px)': { paddingTop: 52, paddingBottom: 56, paddingLeft: 32, paddingRight: 32 },
  },
  // Tailwind preflight đặt svg { display: block } nên text-align: center của card
  // không căn giữa được doodle; dùng flex để luôn căn giữa theo chiều ngang.
  doodle: {
    display: 'flex',
    justifyContent: 'center',
    color: sketch.ink,
    lineHeight: 0,
  },
  squiggle: { display: 'block', width: 180, height: 12, marginLeft: 'auto', marginRight: 'auto', marginTop: 2, color: sketch.red },
  title: {
    marginTop: 18,
    marginBottom: 0,
    fontFamily: sketch.fontSans,
    fontSize: 22,
    fontWeight: 800,
    letterSpacing: '-0.01em',
    color: sketch.ink,
  },
  progress: {
    marginTop: 8,
    marginBottom: 0,
    marginLeft: 'auto',
    marginRight: 'auto',
    maxWidth: '42ch',
    fontSize: 13.5,
    lineHeight: 1.65,
    color: sketch.inkSoft,
  },
  elapsedChip: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 7,
    marginTop: 16,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.yellowSoft,
    color: sketch.ink,
    paddingTop: 4,
    paddingBottom: 4,
    paddingLeft: 12,
    paddingRight: 12,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 700,
    letterSpacing: '0.06em',
    fontVariantNumeric: 'tabular-nums',
  },
  trackWrap: { marginTop: 22, marginLeft: 'auto', marginRight: 'auto', maxWidth: 420 },
  track: {
    height: 14,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.surface2,
    overflow: 'hidden',
  },
  scan: {
    display: 'block',
    height: '100%',
    width: '33.333%',
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.yellow,
  },
  trackLabels: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    marginTop: 8,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    textTransform: 'uppercase',
    letterSpacing: '0.08em',
    color: sketch.inkMuted,
  },
  note: {
    marginTop: 18,
    marginBottom: 0,
    marginLeft: 'auto',
    marginRight: 'auto',
    maxWidth: '48ch',
    fontSize: 12,
    lineHeight: 1.65,
    color: sketch.inkSoft,
  },
  backWrap: { marginTop: 22 },
});

/**
 * Trạng thái AI đang tóm tắt bài: doodle sách + kettlebell kiểu trang giới
 * thiệu, thanh quét vàng trong khung sketch và thời gian đã chạy dạng chip.
 */
export default function ResearchProcessingCard({
  progress = 'Đang xử lý...',
  elapsed = 0,
  onBack,
  backLabel = 'Về thư viện',
}) {
  return (
    <section {...stylex.props(styles.card)} aria-label="Đang tóm tắt bài">
      <div {...stylex.props(styles.inner)}>
        <div {...stylex.props(styles.doodle)}>
          <ResearchDoodle size={112} />
        </div>
        <svg {...stylex.props(styles.squiggle)} viewBox="0 0 180 12" aria-hidden="true">
          <path
            d="M3 8 C25 3 45 11 68 6 C91 1 112 10 135 5 C152 2 166 7 177 5"
            className="protocol-dash"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.4"
            strokeLinecap="round"
            strokeDasharray="5 5"
          />
        </svg>

        <h2 {...stylex.props(styles.title)}>Đang tóm tắt bài...</h2>
        <p {...stylex.props(styles.progress)}>{progress || 'Đang xử lý...'}</p>

        <div>
          <span {...stylex.props(styles.elapsedChip)}>
            Đã chạy {formatElapsed(elapsed)}
          </span>
        </div>

        <div {...stylex.props(styles.trackWrap)}>
          <div {...stylex.props(styles.track)} role="progressbar" aria-label="Đang tóm tắt bài">
            <span className={clsx(stylex.props(styles.scan).className, 'research-scan')} />
          </div>
          <div {...stylex.props(styles.trackLabels)}>
            <span>Thường 3–8 phút</span>
            <span>Tối đa 30 phút</span>
          </div>
        </div>

        <p {...stylex.props(styles.note)}>
          Bạn có thể rời tab — job vẫn chạy nền. Nếu quá 3 phút không có cập nhật, hệ thống sẽ báo
          lỗi để bạn bấm “Thử lại”.
        </p>

        {onBack ? (
          <div {...stylex.props(styles.backWrap)}>
            <Button variant="secondary" onClick={onBack}>
              {backLabel}
            </Button>
          </div>
        ) : null}
      </div>
    </section>
  );
}

import { Link } from 'react-router-dom';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from '../styles/tokens.stylex.js';
import { useTheme } from '../hooks/useTheme.jsx';
import BrandLogo from './BrandLogo.jsx';
import { Icon } from './ui.jsx';

const HIGHLIGHTS = [
  { icon: 'book', label: 'Nghiên cứu', text: 'Tìm và tóm tắt bài báo thật từ PubMed, Europe PMC, OpenAlex — giữ nguyên số liệu và trích dẫn.', tint: 'yellow' },
  { icon: 'calculator', label: 'Tính toán', text: '1RM, TDEE, macro, % mỡ, FFMI, vùng nhịp tim — cùng một hệ quy chiếu.', tint: 'green' },
  { icon: 'activity', label: 'Theo dõi', text: 'Cân nặng, số đo, ảnh tiến độ và cảnh báo theo quy tắc.', tint: 'blue' },
  { icon: 'dumbbell', label: 'Giáo án', text: 'Lên split, log buổi tập, đọc volume theo nhóm cơ và điều chỉnh tải.', tint: 'purple' },
];



const styles = stylex.create({
  root: {
    minHeight: '100vh',
    display: 'grid',
    color: sketch.ink,
    fontFamily: sketch.fontSans,
    '@media (min-width: 1024px)': {
      gridTemplateColumns: 'minmax(0, 1fr) 520px',
    },
  },
  left: {
    display: 'flex',
    flexDirection: 'column',
    paddingTop: 'calc(32px + env(safe-area-inset-top))',
    paddingBottom: 'calc(32px + env(safe-area-inset-bottom))',
    paddingLeft: 20,
    paddingRight: 20,
    '@media (min-width: 640px)': { paddingLeft: 32, paddingRight: 32 },
    '@media (min-width: 1024px)': { paddingLeft: 56, paddingRight: 56 },
  },
  leftInner: {
    width: '100%',
    maxWidth: 380,
    marginLeft: 'auto',
    marginRight: 'auto',
    display: 'flex',
    flexDirection: 'column',
    flexGrow: 1,
    '@media (min-width: 1024px)': { marginLeft: 0, marginRight: 0 },
  },
  logoLink: {
    display: 'flex',
    width: 'fit-content',
    alignItems: 'center',
    gap: 10,
    textDecoration: 'none',
  },
  logoBox: {
    width: 42,
    height: 42,
    display: 'grid',
    placeItems: 'center',
    backgroundColor: sketch.surface,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: 13,
    boxShadow: `2px 2px 0 ${sketch.shadow}`,
    flexShrink: 0,
  },
  wordmarkName: {
    display: 'block',
    fontFamily: sketch.fontSans,
    fontSize: 18,
    fontWeight: 900,
    fontStyle: 'italic',
    textTransform: 'uppercase',
    lineHeight: 1,
    color: sketch.ink,
  },
  wordmarkHand: {
    display: 'block',
    fontFamily: sketch.fontHand,
    fontWeight: 700,
    fontSize: 20,
    lineHeight: 1.15,
    color: sketch.red,
  },
  center: {
    flexGrow: 1,
    display: 'flex',
    alignItems: 'center',
    paddingTop: 40,
    paddingBottom: 40,
  },
  centerInner: { width: '100%' },
  title: {
    margin: 0,
    fontFamily: sketch.fontSans,
    fontSize: 'clamp(30px, 5vw, 40px)',
    fontWeight: 900,
    textTransform: 'uppercase',
    lineHeight: 1.08,
    letterSpacing: '-0.02em',
    color: sketch.ink,
  },
  subtitle: {
    marginTop: 10,
    marginBottom: 0,
    fontSize: 13,
    lineHeight: 1.65,
    color: sketch.inkSoft,
  },
  form: { marginTop: 24 },
  footer: {
    marginTop: 24,
    paddingTop: 16,
    borderTopWidth: 2,
    borderTopStyle: 'dashed',
    borderTopColor: sketch.lineSoft,
    fontSize: 12.5,
    color: sketch.inkSoft,
  },
  finePrint: {
    fontFamily: sketch.fontMono,
    fontSize: 12,
    lineHeight: 1.6,
    color: sketch.inkSoft,
    margin: 0,
  },
  aside: {
    display: 'none',
    position: 'relative',
    flexDirection: 'column',
    justifyContent: 'space-between',
    overflow: 'hidden',
    borderLeftWidth: 2,
    borderLeftStyle: 'solid',
    borderLeftColor: sketch.ink,
    backgroundColor: sketch.yellowSoft,
    paddingTop: 48,
    paddingBottom: 48,
    paddingLeft: 40,
    paddingRight: 40,
    '@media (min-width: 1024px)': { display: 'flex' },
    '@media (min-width: 1280px)': { paddingLeft: 56, paddingRight: 56 },
  },
  asideTitle: {
    margin: 0,
    maxWidth: 400,
    fontFamily: sketch.fontSans,
    fontSize: 28,
    fontWeight: 900,
    textTransform: 'uppercase',
    lineHeight: 1.15,
    letterSpacing: '-0.02em',
    color: sketch.ink,
  },
  asideSub: {
    marginTop: 12,
    marginBottom: 0,
    fontSize: 13,
    lineHeight: 1.65,
    color: sketch.inkSoft,
    maxWidth: 420,
  },
  highlightList: {
    listStyle: 'none',
    marginTop: 36,
    marginBottom: 36,
    marginLeft: 0,
    marginRight: 0,
    padding: 0,
    display: 'flex',
    flexDirection: 'column',
    gap: 12,
  },
  highlightItem: {
    display: 'flex',
    gap: 14,
    alignItems: 'flex-start',
    backgroundColor: sketch.surface,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: `5px 5px 0 ${sketch.shadow}`,
    paddingTop: 14,
    paddingBottom: 14,
    paddingLeft: 16,
    paddingRight: 16,
  },
  highlightIcon: {
    width: 40,
    height: 40,
    flexShrink: 0,
    display: 'grid',
    placeItems: 'center',
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    color: sketch.tintInk,
  },
  highlightIconYellow: { backgroundColor: sketch.yellow },
  highlightIconGreen: { backgroundColor: sketch.green },
  highlightIconBlue: { backgroundColor: sketch.blue },
  highlightIconPurple: { backgroundColor: sketch.purple },
  highlightLabel: {
    margin: 0,
    fontSize: 13,
    fontWeight: 800,
    textTransform: 'uppercase',
    letterSpacing: '0.02em',
    color: sketch.ink,
  },
  highlightNum: {
    fontFamily: sketch.fontMono,
    fontSize: 11,
    color: sketch.inkMuted,
  },
  highlightText: {
    marginTop: 3,
    marginBottom: 0,
    fontSize: 12,
    lineHeight: 1.6,
    color: sketch.inkSoft,
  },
  asideFoot: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 16,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    textTransform: 'uppercase',
    letterSpacing: '0.1em',
    color: sketch.inkSoft,
  },
  footDot: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 7,
  },
  dot: {
    width: 8,
    height: 8,
    borderRadius: 999,
    backgroundColor: sketch.green,
    borderWidth: 1.5,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    display: 'inline-block',
  },
});

const TINT_STYLES = {
  yellow: styles.highlightIconYellow,
  green: styles.highlightIconGreen,
  blue: styles.highlightIconBlue,
  purple: styles.highlightIconPurple,
};

export default function AuthShell({ title, subtitle, children, footer }) {
  const { isDark } = useTheme();
  return (
    <div {...stylex.props(isDark ? sketchDark : null, styles.root)}>
      <div {...stylex.props(styles.left)}>
        <div {...stylex.props(styles.leftInner)}>
          <Link to="/" {...stylex.props(styles.logoLink)}>
            <span {...stylex.props(styles.logoBox)}>
              <BrandLogo size={32} />
            </span>
            <span>
              <span {...stylex.props(styles.wordmarkName)}>Exsmart</span>
              <span {...stylex.props(styles.wordmarkHand)}>sổ tay tập luyện</span>
            </span>
          </Link>

          <div {...stylex.props(styles.center)}>
            <div {...stylex.props(styles.centerInner)}>
              <h1 {...stylex.props(styles.title)}>{title}</h1>
              <p {...stylex.props(styles.subtitle)}>{subtitle}</p>

              <div {...stylex.props(styles.form)}>{children}</div>
              {footer && <div {...stylex.props(styles.footer)}>{footer}</div>}
            </div>
          </div>

          <p {...stylex.props(styles.finePrint)}>
            Chỉ số chỉ mang tính ước lượng · Không thay thế bác sĩ
          </p>
        </div>
      </div>

      <aside aria-label="Điểm nổi bật" {...stylex.props(styles.aside)}>
        <div>
          <h2 {...stylex.props(styles.asideTitle)}>
            Bằng chứng, con số và giáo án trong cùng một cuốn sổ.
          </h2>
          <p {...stylex.props(styles.asideSub)}>
            Từ câu hỏi tiếng Việt đến nghiên cứu thật, từ chỉ số cơ thể đến buổi tập hôm nay.
          </p>
          <ul {...stylex.props(styles.highlightList)}>
            {HIGHLIGHTS.map((item, index) => (
              <li key={item.label} {...stylex.props(styles.highlightItem)}>
                <span {...stylex.props(styles.highlightIcon, TINT_STYLES[item.tint])}>
                  <Icon name={item.icon} className="h-5 w-5" />
                </span>
                <span>
                  <span {...stylex.props(styles.highlightNum)}>{String(index + 1).padStart(2, '0')} </span>
                  <span {...stylex.props(styles.highlightLabel)}>{item.label}</span>
                  <p {...stylex.props(styles.highlightText)}>{item.text}</p>
                </span>
              </li>
            ))}
          </ul>
        </div>

        <div {...stylex.props(styles.asideFoot)}>
          <span>Exsmart · 2026</span>
          <span {...stylex.props(styles.footDot)}>
            <span {...stylex.props(styles.dot)} aria-hidden="true" />
            Dữ liệu của bạn
          </span>
        </div>
      </aside>
    </div>
  );
}

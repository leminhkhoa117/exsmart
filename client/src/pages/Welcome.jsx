import { useRef, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import clsx from 'clsx';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../styles/tokens.stylex.js';
import { Alert, Icon } from '../components/ui.jsx';
import { useAuth } from '../hooks/useAuth.jsx';
import { getErrorMessage } from '../api/client.js';
import Glass from '../glass/Glass.jsx';
import { BAR_GLASS_OPTICS } from '../glass/config.js';
import JourneyMap from './welcome/JourneyMap.jsx';
import ScrollConnector from './welcome/ScrollConnector.jsx';
import { FeatureArtGym } from './welcome/gymArt.jsx';
import { useIdleVisible } from './welcome/useIdleVisible.js';
import { STEPS } from './welcome/journeyData.js';

/**
 * Landing "sổ tay huấn luyện": giấy sáng, mực đen, tô màu phẳng, minh hoạ doodle
 * run tay + idle motion. Giu nguyen start()/completeWelcome, copy/so lieu, anchor.
 */

const YEL = '#ffd84d';
const RED = '#ff6b5a';
const GRN = '#9bd770';
const PUR = '#b79cff';
const BLU = '#7fc8f8';

const FEATURES = [
  { icon: 'book', title: 'Research Reader', text: 'Tóm tắt bài báo, dịch toàn văn, giải thích hình/bảng và hỏi đáp ngay trên bài đọc.', art: 'reader', tint: YEL },
  { icon: 'activity', title: 'Body Log', text: 'Một bản ghi mỗi ngày: cân nặng, số đo, ảnh tiến độ và cảnh báo theo quy tắc.', art: 'stepShoe', tint: BLU },
  { icon: 'dumbbell', title: 'Training Planner', text: 'Giáo án full body, upper/lower, PPL hoặc tự tạo; volume 10–20 set/nhóm cơ/tuần.', art: 'curlArm', tint: GRN },
  { icon: 'utensils', title: 'Nutrition', text: 'Nhập bữa bằng ảnh hoặc tay, theo dõi calo/macro và đánh giá mức bám meal plan theo tuần.', art: 'nutrition', tint: YEL },
  { icon: 'body', title: 'Human Atlas 3D', text: '2.234 mảnh giải phẫu, 3.432 cấu trúc, tìm cơ và hỏi AI ngay trên mô hình 3D.', art: 'atlas', tint: GRN },
  { icon: 'cards', title: 'Learn & Review', text: 'Từ điển cá nhân, flashcard SM-2, quiz từ bài đã tóm tắt và sổ tay tìm kiếm toàn văn.', art: 'learn', tint: BLU },
];

const PRINCIPLES = [
  ['book', 'Đọc có chọn lọc', 'Ưu tiên bài tổng quan, meta-analysis và nguồn open access.', YEL],
  ['calculator', 'Số liệu minh bạch', 'Công thức tính bằng code; AI chỉ giải thích và đề xuất.', PUR],
  ['activity', 'Theo dõi liên tục', 'Cân nặng, số đo, buổi tập và cardio nằm cùng một dòng thời gian.', GRN],
];

const START_STEPS = [
  ['01', 'Nhập hồ sơ', 'Giới tính, ngày sinh, chiều cao, cân nặng và mục tiêu ở trang Cài đặt.'],
  ['02', 'Ghi một con số hôm nay', 'Cân nặng, một buổi tập hoặc một buổi chạy bộ. Không cần hoàn hảo.'],
  ['03', 'Đọc xu hướng sau 1–2 tuần', 'Dùng biểu đồ MA7, volume theo nhóm cơ và lịch sử cardio để điều chỉnh.'],
];

const HERO_STATS = [
  ['Nguồn học thuật', 'PubMed · PMC · OpenAlex'],
  ['Công thức lâm sàng', '1RM · TDEE · Navy · FFMI'],
  ['Thư viện & Giải phẫu', '105 bài tập · 59 cơ 3D'],
  ['Nguyên tắc AI', 'Giữ nguyên số liệu gốc'],
];

const MARQUEE_ITEMS = ['Squat', 'Deadlift', '1RM', 'TDEE', 'US Navy', 'FFMI', 'MA7', 'ECG', 'Hypertrophy', 'Progressive overload', 'Flashcard SM-2', '59 nhóm cơ'];

const STEP_ART = { research: 'reader', calculator: 'calc', tracking: 'stepShoe', plan: 'curlArm' };


const welcomeStyles = stylex.create({
  root: {
    minHeight: '100vh',
    backgroundColor: sketch.paper,
    backgroundImage: 'radial-gradient(rgba(30, 29, 27, 0.055) 1px, transparent 1px)',
    backgroundSize: '22px 22px',
    color: sketch.ink,
    fontFamily: sketch.fontSans,
  },
  // Header nổi dạng viên thuốc, tách khỏi mép trên và thu hai bên vào giữa.
  // Nền kính, viền, bóng và khúc xạ do <Glass> + CSS .landing-header lo để
  // landing dùng cùng chất liệu với header trong app (Standard lẫn Liquid).
  headerBar: {
    position: 'sticky',
    top: 'calc(10px + env(safe-area-inset-top))',
    marginTop: 'calc(10px + env(safe-area-inset-top))',
    zIndex: 50,
    width: 'calc(100% - 20px)',
    maxWidth: 1180,
    marginLeft: 'auto',
    marginRight: 'auto',
    borderRadius: sketch.radiusPill,
    color: sketch.ink,
    '@media (min-width: 640px)': { width: 'calc(100% - 40px)' },
    '@media (min-width: 1280px)': { width: 'calc(100% - 96px)' },
  },
  logoImg: {
    width: 40,
    height: 40,
    borderRadius: 12,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    backgroundColor: sketch.surface,
    padding: 2,
  },
  wordmark: {
    display: { default: 'none', '@media (min-width: 380px)': 'block' },
    fontFamily: sketch.fontSans,
    fontSize: { default: 16, '@media (min-width: 400px)': 18 },
    fontWeight: 900,
    textTransform: 'uppercase',
    fontStyle: 'italic',
    lineHeight: 1,
    letterSpacing: '-0.01em',
    color: sketch.ink,
  },
  hand18: { fontFamily: sketch.fontHand, fontWeight: 700, fontSize: 21, lineHeight: 1.2, color: sketch.red },
  hand26: {
    fontFamily: sketch.fontHand,
    fontWeight: 700,
    fontSize: { default: 25, '@media (min-width: 640px)': 30 },
    lineHeight: 1.2,
    color: sketch.red,
  },
  marker: {
    backgroundImage: `linear-gradient(transparent 62%, ${sketch.yellow} 62%, ${sketch.yellow} 94%, transparent 94%)`,
  },
  card: {
    backgroundColor: sketch.surface,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: `5px 5px 0 ${sketch.shadow}`,
  },
  cardYellow: { backgroundColor: sketch.yellow },
  cardLift: {
    transitionProperty: 'box-shadow',
    transitionDuration: '200ms',
    ':hover': { boxShadow: `7px 7px 0 ${sketch.shadow}` },
  },
  pad5: { padding: 20 },
  btnBase: {
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
    gap: 8,
    whiteSpace: 'nowrap',
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    boxShadow: `3px 3px 0 ${sketch.shadow}`,
    fontFamily: sketch.fontSans,
    fontWeight: 900,
    textTransform: 'uppercase',
    letterSpacing: '0.025em',
    color: sketch.tintInk,
    textDecoration: 'none',
    cursor: 'pointer',
    transitionProperty: 'transform, box-shadow, background-color',
    transitionDuration: '140ms',
    ':hover': { transform: 'translate(-1px, -1px)', boxShadow: `5px 5px 0 ${sketch.shadow}` },
    ':active': { transform: 'translate(2px, 2px)', boxShadow: `1px 1px 0 ${sketch.shadow}` },
    ':disabled': { opacity: 0.6 },
  },
  btnYellow: { backgroundColor: sketch.yellow },
  btnWhite: { backgroundColor: sketch.surface, color: sketch.ink },
  btnDark: { backgroundColor: sketch.ink, color: sketch.yellow },
  btnLg: {
    height: 44,
    paddingLeft: { default: 14, '@media (min-width: 640px)': 20 },
    paddingRight: { default: 14, '@media (min-width: 640px)': 20 },
    fontSize: { default: 12.5, '@media (min-width: 640px)': 13 },
  },
  btnHero: {
    height: 56,
    paddingLeft: { default: 20, '@media (min-width: 640px)': 28 },
    paddingRight: { default: 20, '@media (min-width: 640px)': 28 },
    fontSize: 14,
  },
  btnFooterSm: { height: 44, paddingLeft: 16, paddingRight: 16, fontSize: 11.5 },
  inlineLink: {
    fontWeight: 700,
    color: sketch.ink,
    textDecorationLine: 'underline',
    textDecorationColor: sketch.red,
    textDecorationThickness: 2,
    textUnderlineOffset: 3,
    ':hover': { textDecorationColor: sketch.ink },
  },
});

function Squiggle({ className = '', color = RED }) {
  return (
    <svg viewBox="0 0 120 14" className={className} fill="none" aria-hidden="true">
      <path d="M2 9 C14 2 26 12 38 7 C50 2 62 12 74 7 C86 3 98 10 118 6" stroke={color} strokeWidth="3" strokeLinecap="round" />
    </svg>
  );
}

function LandingHeader({ user, onStart, busy, primaryLabel }) {
  return (
    <Glass
      as="header"
      variant="regular"
      optics={BAR_GLASS_OPTICS}
      className={clsx('landing-header', stylex.props(welcomeStyles.headerBar).className)}
    >
      <div className="mx-auto flex h-[56px] w-full items-center justify-between gap-2 px-3 sm:gap-3 sm:px-4">
        <a href="#top" className="flex min-w-0 items-center gap-2 rounded-xl sm:gap-3">
          <img src="/logo-mark.png" alt="" width="40" height="40" fetchpriority="high" decoding="async" className="shrink-0" {...stylex.props(welcomeStyles.logoImg)} />
          <span {...stylex.props(welcomeStyles.wordmark)}>Exsmart</span>
          <span className="hidden items-center gap-2 sm:inline-flex">
            <span aria-hidden="true" className="h-1.5 w-1.5 rounded-full bg-[#ff6b5a]" />
            <span {...stylex.props(welcomeStyles.hand18)}>sổ tay tập luyện</span>
          </span>
        </a>
        <nav className="hidden items-center gap-7 font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-[#1e1d1b]/60 lg:flex" aria-label="Mục lục trang giới thiệu">
          <a href="#hanh-trinh" className="inline-flex min-h-11 items-center transition-colors hover:text-[#1e1d1b]">Hành trình</a>
          <a href="#cach-tap" className="inline-flex min-h-11 items-center transition-colors hover:text-[#1e1d1b]">Cách tập</a>
          <a href="#module" className="inline-flex min-h-11 items-center transition-colors hover:text-[#1e1d1b]">Module</a>
        </nav>
        <div className="flex shrink-0 items-center gap-2">
          {user ? (
            <button type="button" onClick={onStart} disabled={busy} className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnYellow, welcomeStyles.btnLg).className)}>
              {primaryLabel}
              <Icon name="arrowRight" className="h-4 w-4" />
            </button>
          ) : (
            <>
              <Link to="/login" className="hidden min-h-11 items-center px-2 font-mono text-[11px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/75 transition-colors hover:text-[#1e1d1b] sm:inline-flex">
                Đăng nhập
              </Link>
              <Link to="/register" className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnYellow, welcomeStyles.btnLg).className)}>
                Tạo tài khoản
                <Icon name="arrowRight" className="h-4 w-4" />
              </Link>
            </>
          )}
        </div>
      </div>
    </Glass>
  );
}

export default function Welcome() {
  const { user, completeWelcome } = useAuth();
  const navigate = useNavigate();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const marqueeRef = useRef(null);
  const anatomyRef = useRef(null);
  const stepsRef = useRef(null);
  const modulesRef = useRef(null);
  const marqueeIdle = useIdleVisible(marqueeRef, { threshold: 0.05, rootMargin: '40px 0px 40px 0px' });
  const anatomyIdle = useIdleVisible(anatomyRef);
  const stepsIdle = useIdleVisible(stepsRef);
  const modulesIdle = useIdleVisible(modulesRef);

  const start = async () => {
    setError('');
    if (!user) {
      navigate('/register');
      return;
    }
    setBusy(true);
    try {
      if (user.onboardingRequired) await completeWelcome();
      navigate('/dashboard', { replace: true });
    } catch (err) {
      setError(getErrorMessage(err));
      setBusy(false);
    }
  };

  const primaryLabel = busy
    ? 'Đang mở...'
    : user
      ? user.onboardingRequired
        ? 'Bắt đầu theo dõi'
        : 'Vào tổng quan'
      : 'Tạo tài khoản';

  return (
    <div id="top" {...stylex.props(welcomeStyles.root)}>
      <a href="#bat-dau" className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-[60] focus:rounded-full focus:border-2 focus:border-[#1e1d1b] focus:bg-[#ffd84d] focus:px-4 focus:py-2 focus:text-[13px] focus:font-black focus:text-[#1e1d1b]">
        Bỏ qua tới phần bắt đầu
      </a>
      <LandingHeader user={user} onStart={start} busy={busy} primaryLabel={primaryLabel} />

      <main>
        <section id="hanh-trinh" className="relative overflow-hidden">

          <div className="relative mx-auto grid w-full max-w-[1440px] items-center gap-12 px-4 pb-12 pt-10 sm:px-6 sm:pt-12 lg:grid-cols-[0.88fr_1.12fr] lg:px-10 lg:pb-16 lg:pt-16">
            <div className="min-w-0 max-w-[46rem]">
              <div className="flex flex-wrap items-end gap-x-3 gap-y-1">
                <p {...stylex.props(welcomeStyles.hand26)}>phòng gym × phòng lab, bằng chứng thật</p>
                <Squiggle className="mb-1 hidden h-3 w-20 shrink-0 sm:block" color={PUR} />
              </div>
              <h1 className="mt-4 text-[clamp(38px,6vw,78px)] font-black uppercase leading-[1.1] tracking-[-0.02em]">
                <span className="block">Tập không</span>
                <span className="block">đoán mò.</span>
                <span className="mt-1 block">Tập có</span>
                <span className={clsx(stylex.props(welcomeStyles.marker).className, 'inline-block pb-1')}>khoa học.</span>
              </h1>
              <p className="mt-6 max-w-[54ch] text-[15px] leading-relaxed text-[#1e1d1b]/75 sm:text-base">
                Exsmart gom việc đọc bài báo, tính chỉ số, theo dõi cân nặng – số đo – cardio và lên giáo án vào một chỗ. Không phải một app ghi chép thêm, mà là một vòng lặp học → áp dụng → đo lại.
              </p>
              <div className="mt-7 flex flex-wrap items-center gap-3">
                <button type="button" onClick={start} disabled={busy} className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnYellow, welcomeStyles.btnHero).className)}>
                  {primaryLabel}
                  <Icon name="arrowRight" className="h-5 w-5" />
                </button>
                <a href="#cach-tap" className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnWhite, welcomeStyles.btnHero).className)}>
                  Xem cách tập
                  <Icon name="chevronDown" className="h-5 w-5" />
                </a>
              </div>
              {!user && (
                <p className="mt-4 text-[13px] text-[#1e1d1b]/75 sm:hidden">
                  Đã có tài khoản?{' '}
                  <Link to="/login" {...stylex.props(welcomeStyles.inlineLink)}>
                    Đăng nhập
                  </Link>
                </p>
              )}
              {user?.onboardingRequired && (
                <p className="mt-4 flex items-start gap-2 font-mono text-[11.5px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/75">
                  <span aria-hidden="true" className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[#ff6b5a]" />
                  Tài khoản mới: xem nhanh trang này trước khi vào Tổng quan.
                </p>
              )}
              <div className="mt-9 grid grid-cols-2 gap-x-6 gap-y-5 border-t-2 border-[#1e1d1b] pt-5 sm:grid-cols-4">
                {HERO_STATS.map(([label, value]) => (
                  <div key={label}>
                    <p className="font-mono text-[10px] font-bold uppercase tracking-[0.12em] text-[#1e1d1b]/60">{label}</p>
                    <p className="mt-1.5 text-[13px] font-bold leading-snug text-[#1e1d1b]">{value}</p>
                  </div>
                ))}
              </div>
            </div>

            <div className="min-w-0">
              <JourneyMap />
              <div className="mt-3 flex flex-wrap items-center justify-center gap-x-2 gap-y-1">
                <Squiggle className="hidden h-3 w-16 shrink-0 sm:block" color={GRN} />
                <p className="text-center font-mono text-[10.5px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/60">
                  Kéo slider — kettlebell chạy hết 4 trạm
                </p>
                <Squiggle className="hidden h-3 w-16 shrink-0 sm:block" color={PUR} />
              </div>
            </div>
          </div>

          <div ref={marqueeRef} data-idle={marqueeIdle ? 'run' : 'pause'} aria-hidden="true" className="relative overflow-hidden border-y-2 border-[#1e1d1b] bg-[#ffd84d] py-3">
            <div className="gym-marquee-track idle-loop flex w-max">
              {[0, 1].map((copy) => (
                <div key={copy} className="flex shrink-0 items-center">
                  {MARQUEE_ITEMS.map((item) => (
                    <span key={copy + '-' + item} className="flex items-center">
                      <span className="px-5 text-[20px] font-black uppercase leading-none text-[#1e1d1b]/80">{item}</span>
                      <span className="text-[18px] font-black text-[#ff6b5a]">✳</span>
                    </span>
                  ))}
                </div>
              ))}
            </div>
          </div>
        </section>

        {error && (
          <div className="mx-auto w-full max-w-[1440px] px-4 pt-6 sm:px-6 lg:px-10">
            <Alert tone="danger">{error}</Alert>
          </div>
        )}

        <ScrollConnector />

        <section className="cv-section mx-auto w-full max-w-[1440px] px-4 pb-4 pt-4 sm:px-6 sm:pt-6 lg:px-10 lg:pb-4 lg:pt-8" style={{ '--cv-h': '900px' }}>
          <div className="grid items-start gap-12 lg:grid-cols-[1.05fr_0.95fr]">
            <div className="min-w-0">
              <p {...stylex.props(welcomeStyles.hand26)}>triết lý sổ tay</p>
              <h2 className="mt-3 max-w-[19ch] font-sans text-[clamp(30px,4vw,50px)] font-black uppercase leading-[1.12] tracking-[-0.02em]">
                Khoa học không làm bạn yếu đi. <span className={clsx(stylex.props(welcomeStyles.marker).className, 'inline-block')}>Nó làm mỗi rep đáng giá hơn.</span>
              </h2>
              <p className="mt-5 max-w-[58ch] text-[14.5px] leading-relaxed text-[#1e1d1b]/75">
                Phần lớn người tập phải mở quá nhiều tab: một trang đọc paper, một app đếm calo, một file Excel cân nặng và một ứng dụng ghi set. Exsmart nối chúng lại để mỗi quyết định đều có dữ liệu phía sau.
              </p>
              <div className="mt-7 grid gap-4 sm:grid-cols-2">
                <div {...stylex.props(welcomeStyles.card, welcomeStyles.pad5)}>
                  <p className="font-mono text-[10.5px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/60">Ví dụ một vòng lặp</p>
                  <p className="mt-2 text-[13px] leading-relaxed text-[#1e1d1b]/75">
                    Đọc một meta-analysis về volume → chọn tăng 2 set/tuần cho nhóm cơ yếu → log 4 tuần → so volume, cân nặng và cảm giác hồi phục rồi điều chỉnh.
                  </p>
                </div>
                <div {...stylex.props(welcomeStyles.card, welcomeStyles.pad5)}>
                  <p className="text-[15px] font-black uppercase text-[#1e1d1b]">Không cần làm tất cả ngay</p>
                  <p className="mt-2 text-[13px] leading-relaxed text-[#1e1d1b]/75">
                    Bắt đầu bằng cân nặng và một buổi tập. Khi đã quen, thêm nghiên cứu, dinh dưỡng và theo dõi cardio.
                  </p>
                </div>
              </div>
            </div>
            <div className="grid gap-4">
              {PRINCIPLES.map(([icon, title, text, tint], index) => (
                <div key={title} className={clsx(stylex.props(welcomeStyles.card, welcomeStyles.cardLift, welcomeStyles.pad5).className, 'flex items-start gap-4')} style={{ transform: 'rotate(' + (index % 2 ? 0.6 : -0.6) + 'deg)' }}>
                  <span className="grid h-12 w-12 shrink-0 place-items-center rounded-2xl border-2 border-[#1e1d1b]" style={{ backgroundColor: tint }}>
                    <Icon name={icon} className="h-6 w-6 text-[#1e1d1b]" />
                  </span>
                  <div>
                    <h3 className="text-[15px] font-black uppercase tracking-wide text-[#1e1d1b]">{title}</h3>
                    <p className="mt-1 text-[12.5px] leading-relaxed text-[#1e1d1b]/75">{text}</p>
                  </div>
                </div>
              ))}
            </div>
          </div>

          <div ref={anatomyRef} data-idle={anatomyIdle ? 'run' : 'pause'} className={clsx(stylex.props(welcomeStyles.card).className, 'cv-block mt-12 grid items-center gap-8 overflow-hidden p-6 sm:p-8 lg:grid-cols-[300px_1fr] lg:p-10')} style={{ '--cv-h': '330px' }}>
            <div className="mx-auto h-44 w-full max-w-[300px]" aria-hidden="true">
              <FeatureArtGym type="atlas" />
            </div>
            <div>
              <p className="font-mono text-[11px] font-bold uppercase tracking-[0.14em] text-[#1e1d1b]/60">Human Atlas 3D</p>
              <h3 className="mt-2 text-[26px] font-black uppercase leading-[1.12] tracking-[-0.01em] sm:text-[32px]">
                2.234 mảnh giải phẫu.<br />3.432 cấu trúc. <span className={clsx(stylex.props(welcomeStyles.marker).className, 'inline-block')}>Một mô hình.</span>
              </h3>
              <p className="mt-3 max-w-[62ch] text-[13.5px] leading-relaxed text-[#1e1d1b]/75">
                Tìm cơ và hỏi AI ngay trên mô hình 3D, thay vì đoán nhóm cơ đang làm việc từ một cái tên trong giáo án.
              </p>
              <div className="mt-5 grid grid-cols-3 gap-4 border-t-2 border-dashed border-[#1e1d1b]/25 pt-4">
                {[
                  ['105', 'Bài tập'],
                  ['59', 'Nhóm cơ'],
                  ['2.234', 'Mảnh giải phẫu'],
                ].map(([num, label]) => (
                  <div key={label}>
                    <p className="font-mono text-[24px] font-bold leading-none tabular-nums text-[#1e1d1b] sm:text-[30px]">{num}</p>
                    <p className="mt-1.5 font-mono text-[10px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/60">{label}</p>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </section>

        <ScrollConnector />

        <section id="cach-tap" ref={stepsRef} data-idle={stepsIdle ? 'run' : 'pause'} className="cv-section mx-auto w-full max-w-[1440px] scroll-mt-24 px-4 pb-14 sm:px-6 lg:px-10 lg:pb-20" style={{ '--cv-h': '700px' }}>
          <div className="flex flex-wrap items-end justify-between gap-5">
            <div>
              <p {...stylex.props(welcomeStyles.hand26)}>cách vận hành</p>
              <h2 className="mt-2 font-sans text-[clamp(32px,4.4vw,56px)] font-black uppercase leading-[1.12] tracking-[-0.02em]">
                Bốn nước đi<span className="text-[#ff6b5a]">.</span>
              </h2>
            </div>
            <p className="max-w-md text-[13.5px] leading-relaxed text-[#1e1d1b]/75">
              Mỗi bước đều có dữ liệu đầu vào rõ ràng. Bạn có thể bắt đầu ở bất kỳ mục nào — không cần theo đúng thứ tự.
            </p>
          </div>
          <div className="mt-8 grid gap-5 sm:grid-cols-2 xl:grid-cols-4">
            {STEPS.map((step, index) => (
              <article
                key={step.number}
                className={clsx(stylex.props(welcomeStyles.card, welcomeStyles.cardLift, welcomeStyles.pad5).className, 'group relative overflow-hidden')}
                style={{ transform: 'rotate(' + (index % 2 ? 0.8 : -0.8) + 'deg)' }}
              >
                <span aria-hidden="true" className="absolute right-4 top-3 font-mono text-[44px] font-bold leading-none text-[#1e1d1b]/[0.07]">{step.number}</span>
                <span className="inline-flex items-center rounded-full border-2 border-[#1e1d1b] bg-[#ffd84d] px-2.5 py-0.5 font-mono text-[10px] font-bold uppercase tracking-[0.06em]">
                  Bước {step.number}
                </span>
                <div className="my-3 h-24" aria-hidden="true">
                  <FeatureArtGym type={STEP_ART[step.art] || 'reader'} />
                </div>
                <h3 className="text-[16px] font-black uppercase leading-tight tracking-[-0.01em]">{step.title}</h3>
                <p className="mt-1.5 text-[12.5px] leading-relaxed text-[#1e1d1b]/75">{step.text}</p>
                <span className="mt-3 block h-1.5 w-10 rounded-full bg-[#ff6b5a] transition-all duration-300 group-hover:w-full group-hover:bg-[#1e1d1b]" aria-hidden="true" />
              </article>
            ))}
          </div>
        </section>

        <section id="module" ref={modulesRef} data-idle={modulesIdle ? 'run' : 'pause'} className="cv-section mx-auto w-full max-w-[1440px] scroll-mt-24 px-4 pb-14 sm:px-6 lg:px-10 lg:pb-20" style={{ '--cv-h': '920px' }}>
          <div className="flex flex-wrap items-end justify-between gap-5">
            <div>
              <p {...stylex.props(welcomeStyles.hand26)}>thiết bị đầy đủ</p>
              <h2 className="mt-2 font-sans text-[clamp(32px,4.4vw,56px)] font-black uppercase leading-[1.12] tracking-[-0.02em]">
                Sáu module<span className="text-[#ff6b5a]">.</span> Một vòng lặp.
              </h2>
            </div>
            <p className="max-w-md text-[13.5px] leading-relaxed text-[#1e1d1b]/75">
              Mọi module đều dùng chung một hồ sơ và một dòng thời gian — dữ liệu bạn nhập ở đây xuất hiện ở nơi kia.
            </p>
          </div>
          <div className="mt-8 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
            {FEATURES.map((feature, index) => (
              <article
                key={feature.title}
                className={clsx(stylex.props(welcomeStyles.card, welcomeStyles.cardLift, welcomeStyles.pad5).className, 'group')}
                style={{ transform: 'rotate(' + (index % 3 === 1 ? 0.7 : index % 3 === 2 ? -0.6 : 0) + 'deg)' }}
              >
                <div className="flex items-center justify-between">
                  <span className="font-mono text-[10px] font-bold uppercase tracking-[0.12em] text-[#1e1d1b]/60">Module 0{index + 1}</span>
                  <span className="grid h-9 w-9 place-items-center rounded-full border-2 border-[#1e1d1b]" style={{ backgroundColor: feature.tint }}>
                    <Icon name={feature.icon} className="h-[17px] w-[17px] text-[#1e1d1b]" />
                  </span>
                </div>
                <div className="my-3 h-28" aria-hidden="true">
                  <FeatureArtGym type={feature.art} />
                </div>
                <h3 className="text-[16px] font-black uppercase leading-tight tracking-[-0.01em]">{feature.title}</h3>
                <p className="mt-1.5 text-[12.5px] leading-relaxed text-[#1e1d1b]/75">{feature.text}</p>
              </article>
            ))}
          </div>
        </section>

        <section id="bat-dau" className="cv-section mx-auto w-full max-w-[1440px] scroll-mt-24 px-4 pb-14 sm:px-6 lg:px-10 lg:pb-20" style={{ '--cv-h': '560px' }}>
          <div className={clsx(stylex.props(welcomeStyles.card, welcomeStyles.cardYellow).className, 'grid gap-8 p-6 sm:p-9 lg:grid-cols-[1.05fr_0.95fr] lg:p-10')}>
            <div className="min-w-0">
              <p className="font-mono text-[11px] font-bold uppercase tracking-[0.16em] text-[#1e1d1b]/60">Bắt đầu</p>
              <h2 className="mt-2 font-sans text-[clamp(32px,4.4vw,54px)] font-black uppercase leading-[1.12] tracking-[-0.02em]">
                Rep đầu tiên<br />hôm nay.
              </h2>
              <p className="mt-4 max-w-[48ch] text-[14px] font-medium leading-relaxed text-[#1e1d1b]/75">
                Chỉ cần 3 bước. Dữ liệu của bạn chỉ bạn thấy, có thể xuất CSV/PDF hoặc xóa toàn bộ bất cứ lúc nào.
              </p>
              <button type="button" onClick={start} disabled={busy} className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnDark, welcomeStyles.btnHero).className, 'mt-6')}>
                {primaryLabel}
                <Icon name="arrowRight" className="h-5 w-5" />
              </button>
            </div>
            <div>
              <div className="divide-y-2 divide-dashed divide-[#1e1d1b]/25 border-y-2 border-[#1e1d1b]/30">
                {START_STEPS.map(([number, title, text]) => (
                  <div key={number} className="grid grid-cols-[42px_minmax(0,1fr)] items-start gap-3 py-3.5">
                    <span className="font-mono text-[14px] font-bold tabular-nums text-[#1e1d1b]/60">{number}</span>
                    <div>
                      <p className="text-[14px] font-black uppercase tracking-wide text-[#1e1d1b]">{title}</p>
                      <p className="mt-0.5 text-[12.5px] leading-relaxed text-[#1e1d1b]/75">{text}</p>
                    </div>
                  </div>
                ))}
              </div>
              <p className="mt-3 text-[11px] leading-[1.6] text-[#1e1d1b]/75">
                Chỉ số và gợi ý chỉ mang tính ước lượng, không thay thế bác sĩ, PT hoặc chuyên gia dinh dưỡng. Bản tóm tắt AI có thể sai — hãy đối chiếu bài gốc với kết luận quan trọng.
              </p>
            </div>
          </div>
        </section>
      </main>

      <footer className="border-t-2 border-[#1e1d1b]">
        <div className="mx-auto flex w-full max-w-[1440px] flex-wrap items-center justify-between gap-4 px-4 py-7 sm:px-6 lg:px-10">
          <div className="flex items-center gap-3">
            <img src="/logo-mark.png" alt="" width="36" height="36" loading="lazy" decoding="async" className="h-9 w-9 rounded-lg border-2 border-[#1e1d1b] bg-[#fffdf6] p-0.5" />
            <span className="text-[15px] font-black uppercase italic leading-none">Exsmart</span>
            <span className="hidden items-center gap-2 sm:inline-flex">
              <span aria-hidden="true" className="h-1.5 w-1.5 rounded-full bg-[#ff6b5a]" />
              <span {...stylex.props(welcomeStyles.hand18)}>sổ tay tập luyện</span>
            </span>
          </div>
          <div className="flex flex-wrap items-center gap-x-5 gap-y-2 font-mono text-[10.5px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/75">
            <a href="#hanh-trinh" className="inline-flex min-h-11 items-center transition-colors hover:text-[#1e1d1b]">Hành trình</a>
            <a href="#cach-tap" className="inline-flex min-h-11 items-center transition-colors hover:text-[#1e1d1b]">Cách tập</a>
            {user ? (
              <button type="button" onClick={start} disabled={busy} className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnYellow, welcomeStyles.btnFooterSm).className)}>
                {primaryLabel}
                <Icon name="arrowRight" className="h-4 w-4" />
              </button>
            ) : (
              <>
                <Link to="/login" className="inline-flex min-h-11 items-center transition-colors hover:text-[#1e1d1b]">Đăng nhập</Link>
                <Link to="/register" className={clsx(stylex.props(welcomeStyles.btnBase, welcomeStyles.btnYellow, welcomeStyles.btnFooterSm).className)}>
                  Tạo tài khoản
                  <Icon name="arrowRight" className="h-4 w-4" />
                </Link>
              </>
            )}
          </div>
          <p className="w-full font-mono text-[10.5px] uppercase tracking-[0.1em] text-[#1e1d1b]/60 sm:w-auto">Exsmart · 2026</p>
        </div>
      </footer>
    </div>
  );
}

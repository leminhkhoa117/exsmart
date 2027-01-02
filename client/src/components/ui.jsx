import { cloneElement, forwardRef, isValidElement, useEffect, useId, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import clsx from 'clsx';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from '../styles/tokens.stylex.js';
import { useTheme } from '../hooks/useTheme.jsx';
import { ICONS } from './uiIcons.jsx';



export function Icon({ name, className = 'h-4 w-4', strokeWidth = 1.7 }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
      aria-hidden="true"
    >
      {ICONS[name] ?? null}
    </svg>
  );
}

/** Đọc isDark an toàn: primitive có thể render ngoài ThemeProvider (test/lab). */
function useIsDarkSafe() {
  try {
    return useTheme().isDark;
  } catch {
    return false;
  }
}

/**
 * Gộp stylex.props với className/style do caller truyền (Tailwind trong giai
 * đoạn chuyển đổi). Phần tử primitive thuộc StyleX; className của caller chỉ
 * nên lo layout (spacing/flex), không đặt lại màu/viền đã thuộc StyleX.
 */
function sxMerge(sxResult, className, style) {
  return {
    className: clsx(sxResult?.className, className),
    style: { ...(sxResult?.style || {}), ...(style || {}) },
  };
}

const cardShadow = `5px 5px 0 ${sketch.shadow}`;

const uiStyles = stylex.create({
  card: {
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: cardShadow,
    paddingTop: 16,
    paddingBottom: 16,
    paddingLeft: 16,
    paddingRight: 16,
    '@media (min-width: 640px)': {
      paddingTop: 20,
      paddingBottom: 20,
      paddingLeft: 20,
      paddingRight: 20,
    },
  },
  panel: {
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: cardShadow,
  },
  panelHeader: {
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'flex-start',
    justifyContent: 'space-between',
    gap: 12,
    paddingTop: 16,
    paddingBottom: 14,
    paddingLeft: 16,
    paddingRight: 16,
    borderBottomWidth: 2,
    borderBottomStyle: 'dashed',
    borderBottomColor: sketch.lineSoft,
    '@media (min-width: 640px)': { paddingLeft: 20, paddingRight: 20 },
  },
  panelTitle: {
    fontFamily: sketch.fontSans,
    fontSize: 16,
    fontWeight: 800,
    lineHeight: 1.3,
    letterSpacing: '0.01em',
    color: sketch.ink,
    margin: 0,
  },
  panelNote: {
    marginTop: 2,
    marginBottom: 0,
    fontSize: 12,
    lineHeight: 1.55,
    color: sketch.inkSoft,
  },
  panelBody: {
    paddingTop: 20,
    paddingBottom: 20,
    paddingLeft: 16,
    paddingRight: 16,
    '@media (min-width: 640px)': { paddingLeft: 20, paddingRight: 20 },
  },
  panelBodyFlush: { overflow: 'hidden' },
  pageHead: {
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'flex-end',
    justifyContent: 'space-between',
    columnGap: 24,
    rowGap: 12,
    borderBottomWidth: 2,
    borderBottomStyle: 'solid',
    borderBottomColor: sketch.ink,
    paddingBottom: 16,
    marginBottom: 24,
  },
  pageTitle: {
    fontFamily: sketch.fontSans,
    fontSize: 'clamp(28px, 4vw, 40px)',
    fontWeight: 900,
    textTransform: 'uppercase',
    lineHeight: 1.08,
    letterSpacing: '-0.02em',
    color: sketch.ink,
    margin: 0,
  },
  pageSub: {
    marginTop: 8,
    marginBottom: 0,
    maxWidth: '70ch',
    fontSize: 13,
    lineHeight: 1.6,
    color: sketch.inkSoft,
  },
  pageMeta: {
    marginTop: 12,
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    columnGap: 12,
    rowGap: 4,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    textTransform: 'uppercase',
    letterSpacing: '0.1em',
    color: sketch.inkMuted,
  },
  pageActions: { display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: 8 },
  metric: {
    position: 'relative',
    paddingTop: 16,
    paddingBottom: 16,
    paddingLeft: 16,
    paddingRight: 16,
    '@media (min-width: 640px)': { paddingLeft: 20, paddingRight: 20 },
  },
  metricTop: { display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between', gap: 8 },
  metricLabel: {
    display: 'flex',
    alignItems: 'center',
    gap: 4,
    margin: 0,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    textTransform: 'uppercase',
    letterSpacing: '0.08em',
    color: sketch.inkMuted,
  },
  metricValue: {
    marginTop: 6,
    marginBottom: 0,
    fontFamily: sketch.fontMono,
    fontWeight: 600,
    lineHeight: 1,
    letterSpacing: '-0.04em',
    fontVariantNumeric: 'tabular-nums',
    fontSize: 'clamp(22px, 6vw, 30px)',
    color: sketch.ink,
  },
  metricValueBrand: { color: sketch.successText },
  metricValueDanger: { color: sketch.dangerText },
  metricValueWarning: { color: sketch.warnText },
  metricUnit: {
    marginLeft: 4,
    fontFamily: sketch.fontSans,
    fontSize: 11,
    fontWeight: 500,
    letterSpacing: 'normal',
    color: sketch.inkMuted,
  },
  metricNote: { marginTop: 8, marginBottom: 0, fontSize: 11, lineHeight: 1.45, color: sketch.inkSoft },
  fieldLabel: {
    display: 'block',
    marginBottom: 8,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    textTransform: 'uppercase',
    letterSpacing: '0.08em',
    color: sketch.inkSoft,
  },
  fieldHint: { marginTop: 4, marginBottom: 0, fontSize: 11, lineHeight: 1.55, color: sketch.inkMuted },
  fieldError: {
    marginTop: 4,
    marginBottom: 0,
    fontSize: 11,
    fontWeight: 600,
    lineHeight: 1.55,
    color: sketch.dangerText,
  },
  alertBase: {
    display: 'flex',
    alignItems: 'flex-start',
    gap: 10,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    paddingTop: 10,
    paddingBottom: 10,
    paddingLeft: 12,
    paddingRight: 12,
    fontSize: 12.5,
    lineHeight: 1.6,
    color: sketch.ink,
  },
  alertInfo: { backgroundColor: sketch.blueSoft },
  alertWarning: { backgroundColor: sketch.yellowSoft, color: sketch.warnText },
  alertDanger: { backgroundColor: sketch.redSoft, color: sketch.dangerText },
  alertSuccess: { backgroundColor: sketch.greenSoft, color: sketch.successText },
  alertTitle: { fontWeight: 700 },
  segmented: {
    display: 'flex',
    gap: 4,
    maxWidth: '100%',
    minWidth: 0,
    overflowX: 'auto',
    overscrollBehaviorX: 'contain',
    padding: 4,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.surface,
    scrollbarWidth: 'none',
    '::-webkit-scrollbar': { display: 'none' },
  },
  tab: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 6,
    minHeight: 36,
    flexShrink: 0,
    whiteSpace: 'nowrap',
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: 'transparent',
    borderRadius: sketch.radiusPill,
    paddingLeft: 14,
    paddingRight: 14,
    fontFamily: sketch.fontSans,
    fontSize: 13,
    fontWeight: 700,
    color: sketch.inkSoft,
    backgroundColor: 'transparent',
    cursor: 'pointer',
    transitionProperty: 'background-color, color, box-shadow, transform',
    transitionDuration: '140ms',
    ':hover': { backgroundColor: sketch.surface2, color: sketch.ink },
    '@media (max-width: 767px)': { minHeight: 44 },
  },
  tabActive: {
    backgroundColor: sketch.yellow,
    color: sketch.tintInk,
    borderColor: sketch.ink,
    boxShadow: `2px 2px 0 ${sketch.shadow}`,
    ':hover': { backgroundColor: sketch.yellow, color: sketch.tintInk },
  },
  badgeBase: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 4,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    paddingTop: 2,
    paddingBottom: 2,
    paddingLeft: 8,
    paddingRight: 8,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    textTransform: 'uppercase',
    letterSpacing: '0.06em',
    lineHeight: 1.5,
    color: sketch.ink,
    backgroundColor: sketch.surface2,
  },
  badgePine: { backgroundColor: sketch.greenSoft, color: sketch.successText },
  badgeSuccess: { backgroundColor: sketch.greenSoft, color: sketch.successText },
  badgeAlert: { backgroundColor: sketch.redSoft, color: sketch.dangerText },
  badgeDanger: { backgroundColor: sketch.redSoft, color: sketch.dangerText },
  badgeWarn: { backgroundColor: sketch.yellowSoft, color: sketch.warnText },
  badgeWarning: { backgroundColor: sketch.yellowSoft, color: sketch.warnText },
  badgeInfo: { backgroundColor: sketch.blueSoft, color: sketch.ink },
  empty: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'flex-start',
    gap: 8,
    paddingTop: 24,
    paddingBottom: 24,
    paddingLeft: 20,
    paddingRight: 20,
  },
  emptyIcon: {
    display: 'grid',
    placeItems: 'center',
    width: 34,
    height: 34,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    backgroundColor: sketch.yellowSoft,
    color: sketch.ink,
  },
  emptyTitle: { margin: 0, fontFamily: sketch.fontSans, fontSize: 16, fontWeight: 800, color: sketch.ink },
  emptyNote: { margin: 0, maxWidth: '54ch', fontSize: 12.5, lineHeight: 1.6, color: sketch.inkSoft },
  emptyAction: { marginTop: 4, display: 'flex', flexWrap: 'wrap', gap: 8 },
  loading: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 10,
    paddingTop: 64,
    paddingBottom: 64,
    fontSize: 12,
    color: sketch.inkMuted,
  },
  infotipBtn: {
    display: 'grid',
    placeItems: 'center',
    width: 24,
    height: 24,
    margin: -4,
    borderRadius: sketch.radiusPill,
    borderWidth: 0,
    borderStyle: 'solid',
    backgroundColor: 'transparent',
    color: sketch.inkMuted,
    cursor: 'pointer',
    transitionProperty: 'color',
    transitionDuration: '140ms',
    ':hover': { color: sketch.ink },
    '@media (max-width: 767px)': { width: 44, height: 44, margin: -10 },
  },
  tooltip: {
    position: 'fixed',
    zIndex: 80,
    width: 248,
    maxWidth: 'calc(100vw - 16px)',
    pointerEvents: 'none',
    overflowWrap: 'anywhere',
    backgroundColor: sketch.surface,
    color: sketch.inkSoft,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    boxShadow: `3px 3px 0 ${sketch.shadow}`,
    paddingTop: 12,
    paddingBottom: 12,
    paddingLeft: 12,
    paddingRight: 12,
    textAlign: 'left',
    fontSize: 12,
    lineHeight: 1.6,
  },
  tooltipLabel: {
    display: 'block',
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    textTransform: 'uppercase',
    letterSpacing: '0.1em',
    color: sketch.inkMuted,
  },
  modalOverlay: {
    position: 'fixed',
    inset: 0,
    zIndex: 50,
    display: 'flex',
    alignItems: 'flex-end',
    justifyContent: 'center',
    backgroundColor: 'rgba(24, 21, 17, 0.62)',
    '@media (min-width: 640px)': { alignItems: 'center', padding: 16 },
  },
  modalPanel: {
    width: '100%',
    maxHeight: '92dvh',
    overflowY: 'auto',
    overscrollBehavior: 'contain',
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderTopLeftRadius: 22,
    borderTopRightRadius: 22,
    outline: 'none',
    paddingTop: 20,
    paddingLeft: 20,
    paddingRight: 20,
    paddingBottom: 'calc(1.25rem + env(safe-area-inset-bottom))',
    boxShadow: cardShadow,
    '@media (min-width: 640px)': { borderRadius: sketch.radiusCard },
  },
});

export function Card({ className, style, children, ...props }) {
  const sx = stylex.props(uiStyles.card);
  return (
    <div {...sxMerge(sx, className, style)} {...props}>
      {children}
    </div>
  );
}

export function Panel({ title, note, actions, children, className, bodyClassName, flush }) {
  return (
    <section {...stylex.props(uiStyles.panel)} className={clsx(stylex.props(uiStyles.panel).className, className)}>
      {(title || actions) && (
        <header {...stylex.props(uiStyles.panelHeader)}>
          <div className="min-w-0">
            {title && <h2 {...stylex.props(uiStyles.panelTitle)}>{title}</h2>}
            {note && <p {...stylex.props(uiStyles.panelNote)}>{note}</p>}
          </div>
          {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
        </header>
      )}
      <div
        {...stylex.props(flush ? uiStyles.panelBodyFlush : uiStyles.panelBody)}
        className={clsx(flush ? stylex.props(uiStyles.panelBodyFlush).className : stylex.props(uiStyles.panelBody).className, bodyClassName)}
      >
        {children}
      </div>
    </section>
  );
}

export function PageHeader({ title, subtitle, actions, meta, as: Heading = 'h1' }) {
  return (
    <div {...stylex.props(uiStyles.pageHead)}>
      <div className="min-w-0">
        {title && <Heading {...stylex.props(uiStyles.pageTitle)}>{title}</Heading>}
        {subtitle && <p {...stylex.props(uiStyles.pageSub)}>{subtitle}</p>}
        {meta && <div {...stylex.props(uiStyles.pageMeta)}>{meta}</div>}
      </div>
      {actions && <div {...stylex.props(uiStyles.pageActions)}>{actions}</div>}
    </div>
  );
}

const STAT_TONE_STYLES = {
  default: null,
  brand: uiStyles.metricValueBrand,
  danger: uiStyles.metricValueDanger,
  warning: uiStyles.metricValueWarning,
};

export function Stat({ label, value, unit, hint, tone = 'default', icon, info }) {
  return (
    <div {...stylex.props(uiStyles.metric)}>
      <div {...stylex.props(uiStyles.metricTop)}>
        <p {...stylex.props(uiStyles.metricLabel)}>
          {label}
          {info && <InfoTip label={label}>{info}</InfoTip>}
        </p>
        {icon && <Icon name={icon} className="mt-0.5 h-3.5 w-3.5 opacity-60" />}
      </div>
      <p {...stylex.props(uiStyles.metricValue, STAT_TONE_STYLES[tone])}>
        {value}
        {unit && <span {...stylex.props(uiStyles.metricUnit)}>{unit}</span>}
      </p>
      {hint && <p {...stylex.props(uiStyles.metricNote)}>{hint}</p>}
    </div>
  );
}

/**
 * Chú thích ngắn cho một chỉ số: bấm/hover vào biểu tượng ⓘ để đọc định nghĩa.
 */
export function InfoTip({ label, children, className }) {
  const [open, setOpen] = useState(false);
  const [pinned, setPinned] = useState(false);
  const [position, setPosition] = useState(null);
  const buttonRef = useRef(null);
  const tooltipId = useId();
  const isDark = useIsDarkSafe();

  const show = () => {
    const rect = buttonRef.current?.getBoundingClientRect();
    if (rect) {
      const width = Math.min(248, Math.max(160, window.innerWidth - 16));
      const left = Math.max(
        8,
        Math.min(window.innerWidth - width - 8, rect.left + rect.width / 2 - width / 2),
      );
      const placeBelow = rect.top < 120;
      setPosition({
        left,
        width,
        top: placeBelow ? rect.bottom + 8 : rect.top - 8,
        below: placeBelow,
      });
    }
    setOpen(true);
  };

  useEffect(() => {
    if (!open) return undefined;
    const close = () => {
      setOpen(false);
      setPinned(false);
    };
    const onKey = (event) => {
      if (event.key === 'Escape') close();
    };
    window.addEventListener('scroll', close, true);
    window.addEventListener('resize', close);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('scroll', close, true);
      window.removeEventListener('resize', close);
      window.removeEventListener('keydown', onKey);
    };
  }, [open]);

  return (
    <span className={clsx('inline-flex align-middle', className)}>
      <button
        ref={buttonRef}
        type="button"
        aria-label={`Giải thích chỉ số ${label}`}
        aria-expanded={open}
        aria-describedby={open ? tooltipId : undefined}
        {...stylex.props(uiStyles.infotipBtn)}
        onClick={(event) => {
          event.preventDefault();
          event.stopPropagation();
          if (pinned) {
            setPinned(false);
            setOpen(false);
          } else {
            show();
            setPinned(true);
          }
        }}
        onMouseEnter={show}
        onMouseLeave={() => {
          if (!pinned) setOpen(false);
        }}
        onFocus={show}
        onBlur={() => {
          if (!pinned) setOpen(false);
        }}
      >
        <Icon name="info" className="h-3 w-3" />
      </button>
      {open &&
        position &&
        createPortal(
          <span
            id={tooltipId}
            role="tooltip"
            {...stylex.props(isDark ? sketchDark : null, uiStyles.tooltip)}
            style={{
              left: position.left,
              width: position.width,
              top: position.top,
              transform: position.below ? 'none' : 'translateY(-100%)',
            }}
          >
            <span {...stylex.props(uiStyles.tooltipLabel)}>{label}</span>
            <span className="mt-1 block">{children}</span>
          </span>,
          document.body,
        )}
    </span>
  );
}

export function Field({ label, hint, error, children, className }) {
  const autoId = useId();
  const controlId = `${autoId}-ctl`;
  const hintId = `${autoId}-hint`;
  const errorId = `${autoId}-err`;
  const describedBy = [error ? errorId : hint ? hintId : null].filter(Boolean).join(' ') || undefined;
  const single = isValidElement(children);
  const control = single
    ? cloneElement(children, {
        id: children.props.id ?? controlId,
        'aria-describedby': children.props['aria-describedby'] ?? describedBy,
        ...(error ? { 'aria-invalid': true } : {}),
      })
    : children;
  return (
    <div className={className}>
      <label {...stylex.props(uiStyles.fieldLabel)} htmlFor={single ? (children.props.id ?? controlId) : undefined}>
        {label}
      </label>
      {control}
      {hint && !error && (
        <p id={hintId} {...stylex.props(uiStyles.fieldHint)} className={stylex.props(uiStyles.fieldHint).className}>
          {hint}
        </p>
      )}
      {error && (
        <p id={errorId} role="alert" {...stylex.props(uiStyles.fieldError)}>
          {error}
        </p>
      )}
    </div>
  );
}

const ALERT_TONE_STYLES = {
  info: uiStyles.alertInfo,
  warning: uiStyles.alertWarning,
  danger: uiStyles.alertDanger,
  success: uiStyles.alertSuccess,
};

export function Alert({ tone = 'info', title, children, className }) {
  const icon =
    tone === 'danger' || tone === 'warning' ? 'alert' : tone === 'success' ? 'check' : 'info';
  const toneStyle = ALERT_TONE_STYLES[tone] || uiStyles.alertInfo;
  return (
    <div
      role={tone === 'danger' ? 'alert' : 'status'}
      {...sxMerge(stylex.props(uiStyles.alertBase, toneStyle), className)}
    >
      <Icon name={icon} className="mt-0.5 h-3.5 w-3.5 shrink-0" />
      <div className="min-w-0">
        {title && <p {...stylex.props(uiStyles.alertTitle)}>{title}</p>}
        <div className={clsx(title && 'mt-0.5')}>{children}</div>
      </div>
    </div>
  );
}

export function Segmented({ options, value, onChange, className }) {
  const tabRefs = useRef([]);
  const onKeyDown = (event, index) => {
    let next = null;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = (index + 1) % options.length;
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp')
      next = (index - 1 + options.length) % options.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = options.length - 1;
    if (next === null) return;
    event.preventDefault();
    onChange(options[next].value);
    tabRefs.current[next]?.focus();
  };
  return (
    <div {...sxMerge(stylex.props(uiStyles.segmented), className)} role="tablist">
      {options.map((opt, index) => (
        <button
          key={opt.value}
          ref={(el) => {
            tabRefs.current[index] = el;
          }}
          type="button"
          role="tab"
          aria-selected={value === opt.value}
          tabIndex={value === opt.value ? 0 : -1}
          onClick={() => onChange(opt.value)}
          onKeyDown={(event) => onKeyDown(event, index)}
          {...stylex.props(uiStyles.tab, value === opt.value ? uiStyles.tabActive : null)}
        >
          {opt.icon && <Icon name={opt.icon} className="h-3.5 w-3.5" />}
          {opt.label}
        </button>
      ))}
    </div>
  );
}

const BADGE_TONE_STYLES = {
  neutral: null,
  pine: uiStyles.badgePine,
  success: uiStyles.badgeSuccess,
  alert: uiStyles.badgeAlert,
  danger: uiStyles.badgeDanger,
  warn: uiStyles.badgeWarn,
  warning: uiStyles.badgeWarning,
  info: uiStyles.badgeInfo,
};

export function Badge({ tone = 'neutral', children, className }) {
  return (
    <span {...sxMerge(stylex.props(uiStyles.badgeBase, BADGE_TONE_STYLES[tone]), className)}>{children}</span>
  );
}

export function EmptyState({ icon = 'info', title, note, action, className }) {
  return (
    <div {...sxMerge(stylex.props(uiStyles.empty), className)}>
      <span {...stylex.props(uiStyles.emptyIcon)}>
        <Icon name={icon} className="h-4 w-4" />
      </span>
      <p {...stylex.props(uiStyles.emptyTitle)}>{title}</p>
      {note && <p {...stylex.props(uiStyles.emptyNote)}>{note}</p>}
      {action && <div {...stylex.props(uiStyles.emptyAction)}>{action}</div>}
    </div>
  );
}

export function Spinner({ className = 'h-5 w-5' }) {
  return (
    <svg className={clsx('animate-spin', className)} viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <circle className="opacity-20" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
      <path
        className="opacity-90"
        fill="none"
        stroke="currentColor"
        strokeWidth="4"
        strokeLinecap="round"
        d="M22 12a10 10 0 0 0-10-10"
      />
    </svg>
  );
}

export function LoadingBlock({ label = 'Đang tải dữ liệu…' }) {
  return (
    <div role="status" aria-label={label} {...stylex.props(uiStyles.loading)}>
      <Spinner className="h-4 w-4" />
      {label}
    </div>
  );
}

/** Render modal ra document.body để không bị cắt bởi stacking context của Layout. */
export function Portal({ children }) {
  return createPortal(children, document.body);
}

/**
 * Vỏ modal dùng chung: backdrop đóng khi bấm ra ngoài, Escape đóng, khóa cuộn
 * nền và đưa focus vào hộp thoại khi mở. Nội dung/trạng thái do từng trang tự
 * quản lý — Modal chỉ thay lớp vỏ lặp lại ở 10 modal trước đây.
 */
export function Modal({ label, labelledBy, onClose, className, children, panelRef: externalRef }) {
  const ownRef = useRef(null);
  const panelRef = externalRef ?? ownRef;
  const onCloseRef = useRef(onClose);
  const isDark = useIsDarkSafe();
  onCloseRef.current = onClose;
  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    panelRef.current?.focus();
    const onKey = (event) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        onCloseRef.current?.();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
      document.body.style.overflow = previousOverflow;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return (
    <Portal>
      <div
        {...stylex.props(isDark ? sketchDark : null, uiStyles.modalOverlay)}
        onMouseDown={(event) => {
          if (event.target === event.currentTarget) onCloseRef.current?.();
        }}
      >
        <div
          ref={panelRef}
          tabIndex={-1}
          role="dialog"
          aria-modal="true"
          aria-label={labelledBy ? undefined : label}
          aria-labelledby={labelledBy}
          {...sxMerge(stylex.props(uiStyles.modalPanel), className)}
          onMouseDown={(event) => event.stopPropagation()}
        >
          {children}
        </div>
      </div>
    </Portal>
  );
}


/* ---------- Form controls (StyleX) ---------- */

const controlStyles = stylex.create({
  btnBase: {
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 7,
    height: 36,
    flexShrink: 0,
    whiteSpace: 'nowrap',
    paddingLeft: 15,
    paddingRight: 15,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: 'transparent',
    borderRadius: sketch.radiusPill,
    fontFamily: sketch.fontSans,
    fontSize: 13,
    fontWeight: 800,
    lineHeight: 1,
    letterSpacing: '0.01em',
    color: sketch.ink,
    backgroundColor: 'transparent',
    textDecoration: 'none',
    userSelect: 'none',
    cursor: 'pointer',
    transitionProperty: 'transform, box-shadow, background-color, color, border-color',
    transitionDuration: '130ms',
    transitionTimingFunction: 'cubic-bezier(0.2, 0.8, 0.2, 1)',
    ':active': { transform: 'translateY(0.5px)' },
    ':focus-visible': {
      outlineWidth: 3,
      outlineStyle: 'solid',
      outlineColor: sketch.ink,
      outlineOffset: 2,
    },
    ':disabled': { opacity: 0.55, cursor: 'not-allowed', boxShadow: 'none', transform: 'none' },
    // Hover/active của variant có specificity ngang :disabled nên phải chặn riêng,
    // nếu không nút disabled vẫn nhấc lên khi rê chuột.
    ':disabled:hover': { boxShadow: 'none', transform: 'none' },
    ':disabled:active': { boxShadow: 'none', transform: 'none' },
    '@media (max-width: 767px)': { minHeight: 44 },
  },
  btnPrimary: {
    backgroundColor: sketch.yellow,
    borderColor: sketch.ink,
    color: sketch.tintInk,
    boxShadow: `inset 0 1px 0 rgba(255, 253, 240, 0.62), inset 0 -2px 0 rgba(30, 29, 27, 0.16), 3px 3px 0 ${sketch.shadow}`,
    ':hover': {
      transform: 'translate(-1px, -1px)',
      boxShadow: `inset 0 1px 0 rgba(255, 253, 240, 0.8), inset 0 -2px 0 rgba(30, 29, 27, 0.14), 5px 5px 0 ${sketch.shadow}`,
    },
    ':active': {
      transform: 'translate(2px, 2px)',
      boxShadow: `inset 0 2px 0 rgba(30, 29, 27, 0.16), inset 0 -1px 0 rgba(255, 253, 240, 0.4), 1px 1px 0 ${sketch.shadow}`,
    },
    ':disabled': { opacity: 0.55, boxShadow: 'none', transform: 'none' },
    ':disabled:hover': { backgroundColor: sketch.yellow, boxShadow: 'none', transform: 'none' },
    ':disabled:active': { backgroundColor: sketch.yellow, boxShadow: 'none', transform: 'none' },
  },
  btnSecondary: {
    backgroundColor: sketch.surface,
    borderColor: sketch.ink,
    color: sketch.ink,
    boxShadow: `inset 0 1px 0 rgba(255, 255, 255, 0.45), inset 0 -2px 0 rgba(0, 0, 0, 0.1), 3px 3px 0 ${sketch.shadow}`,
    ':hover': {
      backgroundColor: sketch.surface2,
      transform: 'translate(-1px, -1px)',
      boxShadow: `inset 0 1px 0 rgba(255, 255, 255, 0.5), inset 0 -2px 0 rgba(0, 0, 0, 0.1), 5px 5px 0 ${sketch.shadow}`,
    },
    ':active': {
      transform: 'translate(2px, 2px)',
      boxShadow: `inset 0 2px 0 rgba(0, 0, 0, 0.14), inset 0 -1px 0 rgba(255, 255, 255, 0.25), 1px 1px 0 ${sketch.shadow}`,
    },
    ':disabled': { opacity: 0.55, boxShadow: 'none', transform: 'none' },
    ':disabled:hover': { backgroundColor: sketch.surface, boxShadow: 'none', transform: 'none' },
    ':disabled:active': { backgroundColor: sketch.surface, boxShadow: 'none', transform: 'none' },
  },
  btnGhost: {
    color: sketch.inkSoft,
    ':hover': { backgroundColor: sketch.surface2, color: sketch.ink },
    ':active': {
      backgroundColor: sketch.surface2,
      color: sketch.ink,
      transform: 'translateY(1px)',
      boxShadow: 'inset 0 2px 0 rgba(0, 0, 0, 0.08)',
    },
    ':disabled': { opacity: 0.55, backgroundColor: 'transparent', color: sketch.inkMuted, boxShadow: 'none', transform: 'none' },
    ':disabled:hover': { backgroundColor: 'transparent', color: sketch.inkMuted, boxShadow: 'none', transform: 'none' },
    ':disabled:active': { backgroundColor: 'transparent', color: sketch.inkMuted, boxShadow: 'none', transform: 'none' },
  },
  btnDanger: {
    backgroundColor: sketch.red,
    borderColor: sketch.ink,
    color: sketch.tintInk,
    boxShadow: `inset 0 1px 0 rgba(255, 226, 218, 0.58), inset 0 -2px 0 rgba(30, 29, 27, 0.18), 3px 3px 0 ${sketch.shadow}`,
    ':hover': {
      transform: 'translate(-1px, -1px)',
      boxShadow: `inset 0 1px 0 rgba(255, 232, 224, 0.74), inset 0 -2px 0 rgba(30, 29, 27, 0.16), 5px 5px 0 ${sketch.shadow}`,
    },
    ':active': {
      transform: 'translate(2px, 2px)',
      boxShadow: `inset 0 2px 0 rgba(30, 29, 27, 0.18), inset 0 -1px 0 rgba(255, 226, 218, 0.4), 1px 1px 0 ${sketch.shadow}`,
    },
    ':disabled': { opacity: 0.55, boxShadow: 'none', transform: 'none' },
    ':disabled:hover': { backgroundColor: sketch.red, boxShadow: 'none', transform: 'none' },
    ':disabled:active': { backgroundColor: sketch.red, boxShadow: 'none', transform: 'none' },
  },
  btnSm: {
    height: 32,
    minWidth: 32,
    gap: 6,
    paddingLeft: 11,
    paddingRight: 11,
    fontSize: 12,
    letterSpacing: '0.012em',
    '@media (max-width: 767px)': { minHeight: 36 },
  },
  inputBase: {
    width: '100%',
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    backgroundColor: sketch.surface,
    color: sketch.ink,
    fontFamily: sketch.fontSans,
    fontSize: 13,
    paddingTop: 8,
    paddingBottom: 8,
    paddingLeft: 12,
    paddingRight: 12,
    transitionProperty: 'box-shadow, background-color',
    transitionDuration: '140ms',
    ':hover': { backgroundColor: sketch.surface2 },
    ':focus': {
      outline: 'none',
      backgroundColor: sketch.surface,
      // Dùng mực thay vì shadow đen để bóng focus vẫn rõ trên nền tối.
      boxShadow: `3px 3px 0 ${sketch.ink}`,
    },
    '@media (max-width: 639px)': { fontSize: 16 },
  },
  inputSingle: {
    height: 36,
    '@media (max-width: 767px)': { minHeight: 44 },
  },
  textarea: { minHeight: 76, lineHeight: 1.6, resize: 'vertical' },
  select: {
    height: 36,
    // Giữ mũi tên native: data-URI chevron không đổi màu theo token dark được.
    paddingRight: 12,
  },
});

const BUTTON_VARIANTS = {
  primary: controlStyles.btnPrimary,
  secondary: controlStyles.btnSecondary,
  ghost: controlStyles.btnGhost,
  danger: controlStyles.btnDanger,
};

/**
 * Nút/Link sketch dùng chung. `as` nhận component (vd. react-router Link)
 * khi cần render thành thẻ khác; thuộc tính `type` chỉ gắn cho <button>.
 */
export function Button({
  variant = 'primary',
  size,
  as: Tag = 'button',
  className,
  style,
  type = 'button',
  children,
  ...props
}) {
  const sx = stylex.props(
    controlStyles.btnBase,
    BUTTON_VARIANTS[variant] || controlStyles.btnPrimary,
    size === 'sm' ? controlStyles.btnSm : null,
  );
  const merged = sxMerge(sx, className, style);
  if (Tag === 'button') {
    return (
      <Tag type={type} {...merged} {...props}>
        {children}
      </Tag>
    );
  }
  return (
    <Tag {...merged} {...props}>
      {children}
    </Tag>
  );
}

export const Input = forwardRef(function Input({ className, style, ...props }, ref) {
  return (
    <input
      ref={ref}
      {...sxMerge(stylex.props(controlStyles.inputBase, controlStyles.inputSingle), className, style)}
      {...props}
    />
  );
});

export const Textarea = forwardRef(function Textarea({ className, style, ...props }, ref) {
  return (
    <textarea
      ref={ref}
      {...sxMerge(stylex.props(controlStyles.inputBase, controlStyles.textarea), className, style)}
      {...props}
    />
  );
});

export const Select = forwardRef(function Select({ className, style, children, ...props }, ref) {
  return (
    <select
      ref={ref}
      {...sxMerge(
        stylex.props(controlStyles.inputBase, controlStyles.inputSingle, controlStyles.select),
        className,
        style,
      )}
      {...props}
    >
      {children}
    </select>
  );
});

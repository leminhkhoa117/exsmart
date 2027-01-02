import { useEffect, useRef, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import clsx from 'clsx';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from '../styles/tokens.stylex.js';
import { useAuth } from '../hooks/useAuth.jsx';
import { useTheme } from '../hooks/useTheme.jsx';
import { Icon } from './ui.jsx';
import BrandLogo from './BrandLogo.jsx';
import Glass from '../glass/Glass.jsx';
import { BAR_GLASS_OPTICS, BOTTOM_NAV_GLASS_OPTICS } from '../glass/config.js';
import { initials } from '../lib/format.js';

const GROUPS = [
  {
    label: 'Cơ thể',
    items: [
      { to: '/body-log', label: 'Theo dõi cơ thể', icon: 'activity' },
      { to: '/body-assessment', label: 'AI thể trạng', icon: 'camera' },
      { to: '/muscles', label: 'Cơ bắp 3D', icon: 'body' },
    ],
  },
  {
    label: 'Kế hoạch',
    items: [
      { to: '/nutrition', label: 'Dinh dưỡng', icon: 'utensils' },
      { to: '/training', label: 'Giáo án', icon: 'dumbbell', trainingTab: 'planner' },
      { to: '/training?tab=workout', label: 'Log buổi tập', icon: 'clipboard', trainingTab: 'workout' },
    ],
  },
  {
    label: 'Kiến thức',
    items: [
      { to: '/research', label: 'Nghiên cứu', icon: 'book' },
      { to: '/learn', label: 'Học tập', icon: 'notebook' },
    ],
  },
  {
    label: 'Công cụ',
    items: [
      { to: '/calculators', label: 'Máy tính chỉ số', icon: 'calculator' },
      { to: '/studio', label: 'Theme Studio', icon: 'palette' },
    ],
  },
];

/** 5 mục chính hiện thẳng trên header; Tổng quan chỉ nằm ở header, không lặp lại trong menu "Tất cả". */
const PRIMARY = [
  { group: 'Hôm nay', to: '/dashboard', label: 'Tổng quan', icon: 'dashboard' },
  { group: 'Cơ thể', to: '/body-log', label: 'Cơ thể', icon: 'activity' },
  { group: 'Kế hoạch', to: '/training', label: 'Kế hoạch', icon: 'dumbbell' },
  { group: 'Kiến thức', to: '/research', label: 'Kiến thức', icon: 'book' },
  { group: 'Công cụ', to: '/calculators', label: 'Công cụ', icon: 'calculator' },
];

const MOBILE_NAV = [
  { to: '/body-log', label: 'Cơ thể', icon: 'activity' },
  { to: '/nutrition', label: 'Dinh dưỡng', icon: 'utensils' },
  { to: '/training', label: 'Giáo án', icon: 'dumbbell' },
  { to: '/research', label: 'Nghiên cứu', icon: 'book' },
];

function useActive() {
  const location = useLocation();
  const tab = new URLSearchParams(location.search).get('tab');

  return (item) => {
    if (item.trainingTab) {
      if (location.pathname !== '/training') return false;
      const current = tab || 'planner';
      if (item.trainingTab === 'planner') return current !== 'workout';
      return current === item.trainingTab;
    }
    if (item.end) return location.pathname === item.to;
    return location.pathname === item.to;
  };
}

const styles = stylex.create({
  root: {
    minHeight: '100vh',
    color: sketch.ink,
    fontFamily: sketch.fontSans,
  },
  // Header nổi dạng viên thuốc: tách khỏi mép trên, thu hai bên vào giữa như thanh nổi.
  headerBar: {
    position: 'sticky',
    top: 'calc(10px + env(safe-area-inset-top))',
    marginTop: 'calc(10px + env(safe-area-inset-top))',
    zIndex: 30,
    width: 'calc(100% - 20px)',
    maxWidth: 1180,
    marginLeft: 'auto',
    marginRight: 'auto',
    borderRadius: sketch.radiusPill,
    // Viền/bóng mực chuyển sang CSS theo chế độ vật liệu (Standard) để không đè lên
    // hiệu ứng Liquid Glass (nền kính, sheen, specular, viền sáng) của header.
    '@media (min-width: 640px)': { width: 'calc(100% - 40px)' },
    '@media (min-width: 1280px)': { width: 'calc(100% - 96px)' },
  },
  headerInner: {
    marginLeft: 'auto',
    marginRight: 'auto',
    height: 56,
    width: '100%',
    display: 'flex',
    alignItems: 'center',
    gap: 8,
    paddingLeft: 8,
    paddingRight: 8,
    '@media (min-width: 640px)': { paddingLeft: 12, paddingRight: 10, gap: 10 },
    '@media (min-width: 1024px)': { paddingLeft: 14, paddingRight: 10 },
  },
  logoLink: {
    display: 'flex',
    alignItems: 'center',
    gap: 10,
    textDecoration: 'none',
    flexShrink: 0,
  },
  logoBox: {
    width: 42,
    height: 42,
    display: 'grid',
    placeItems: 'center',
    flexShrink: 0,
  },
  wordmark: {
    display: 'flex',
    flexDirection: 'column',
    lineHeight: 1,
  },
  wordmarkName: {
    fontFamily: sketch.fontSans,
    fontSize: 17,
    fontWeight: 900,
    fontStyle: 'italic',
    textTransform: 'uppercase',
    letterSpacing: '-0.01em',
    color: sketch.ink,
    whiteSpace: 'nowrap',
  },
  wordmarkHand: {
    fontFamily: sketch.fontHand,
    fontWeight: 700,
    fontSize: 19,
    lineHeight: 1.1,
    color: sketch.red,
    whiteSpace: 'nowrap',
    '@media (max-width: 1279px)': { display: 'none' },
  },
  menuButton: {
    display: 'grid',
    placeItems: 'center',
    width: 40,
    height: 40,
    flexShrink: 0,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.surface,
    color: sketch.ink,
    boxShadow: `2px 2px 0 ${sketch.shadow}`,
    cursor: 'pointer',
    '@media (min-width: 1024px)': { display: 'none' },
  },
  primaryNav: {
    display: 'none',
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    gap: 2,
    minWidth: 0,
    '@media (min-width: 1024px)': { display: 'flex' },
  },
  navPill: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 7,
    minHeight: 40,
    paddingLeft: 11,
    paddingRight: 11,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: 'transparent',
    borderRadius: sketch.radiusPill,
    fontFamily: sketch.fontSans,
    fontSize: 13,
    fontWeight: 700,
    color: sketch.inkSoft,
    textDecoration: 'none',
    whiteSpace: 'nowrap',
    cursor: 'pointer',
    transitionProperty: 'background-color, color, box-shadow, transform, border-color',
    transitionDuration: '140ms',
    ':hover': { backgroundColor: sketch.surface2, color: sketch.ink },
  },
  navPillActive: {
    backgroundColor: sketch.yellow,
    borderColor: sketch.ink,
    color: sketch.tintInk,
    boxShadow: `2px 2px 0 ${sketch.shadow}`,
    ':hover': { backgroundColor: sketch.yellow, color: sketch.tintInk },
  },
  allMenuWrap: { position: 'relative' },
  allMenuPanel: {
    position: 'absolute',
    top: 'calc(100% + 10px)',
    right: 0,
    width: 560,
    maxWidth: 'calc(100vw - 24px)',
    maxHeight: 'calc(100dvh - 96px)',
    overflowY: 'auto',
    overscrollBehavior: 'contain',
    zIndex: 40,
    backgroundColor: sketch.surface,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: `6px 6px 0 ${sketch.shadow}`,
    padding: 16,
    display: 'grid',
    gridTemplateColumns: '1fr 1fr',
    columnGap: 20,
    rowGap: 14,
  },
  groupLabel: {
    display: 'flex',
    alignItems: 'center',
    gap: 7,
    marginTop: 0,
    marginBottom: 8,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 700,
    textTransform: 'uppercase',
    letterSpacing: '0.12em',
    color: sketch.inkMuted,
  },
  groupDot: {
    width: 8,
    height: 8,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.red,
    borderWidth: 1.5,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    flexShrink: 0,
  },
  menuItem: {
    display: 'flex',
    alignItems: 'center',
    gap: 9,
    paddingTop: 8,
    paddingBottom: 8,
    paddingLeft: 10,
    paddingRight: 10,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: 'transparent',
    borderRadius: sketch.radiusControl,
    fontSize: 13,
    fontWeight: 600,
    color: sketch.inkSoft,
    textDecoration: 'none',
    ':hover': { backgroundColor: sketch.surface2, color: sketch.ink, borderColor: sketch.ink },
  },
  menuItemActive: {
    backgroundColor: sketch.yellow,
    borderColor: sketch.ink,
    color: sketch.tintInk,
    fontWeight: 800,
    ':hover': { backgroundColor: sketch.yellow, color: sketch.tintInk },
  },
  rightCluster: {
    display: 'flex',
    alignItems: 'center',
    gap: 8,
    marginLeft: 'auto',
    flexShrink: 0,
    '@media (min-width: 1024px)': { marginLeft: 0 },
  },
  iconButton: {
    display: 'grid',
    placeItems: 'center',
    width: 40,
    height: 40,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.surface,
    color: sketch.ink,
    boxShadow: `2px 2px 0 ${sketch.shadow}`,
    cursor: 'pointer',
    textDecoration: 'none',
    transitionProperty: 'background-color, transform, box-shadow',
    transitionDuration: '140ms',
    ':hover': { backgroundColor: sketch.yellow },
    ':active': { transform: 'translate(2px, 2px)', boxShadow: `0px 0px 0 ${sketch.shadow}` },
  },
  userPill: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 8,
    minHeight: 40,
    paddingTop: 4,
    paddingBottom: 4,
    paddingLeft: 5,
    paddingRight: 10,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
    backgroundColor: sketch.surface,
    color: sketch.ink,
    boxShadow: `2px 2px 0 ${sketch.shadow}`,
    textDecoration: 'none',
    transitionProperty: 'background-color',
    transitionDuration: '140ms',
    ':hover': { backgroundColor: sketch.surface2 },
  },
  avatar: {
    width: 30,
    height: 30,
    display: 'grid',
    placeItems: 'center',
    borderRadius: sketch.radiusPill,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    backgroundColor: sketch.yellow,
    color: sketch.tintInk,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 700,
    flexShrink: 0,
  },
  logoutButton: {
    display: 'none',
    '@media (min-width: 640px)': { display: 'grid' },
  },
  userName: {
    maxWidth: 130,
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    fontSize: 12,
    fontWeight: 700,
    display: 'none',
    // Ẩn tên ở dải lg (1024–1279) để 4 mục nav + "Tất cả" không chạm cụm bên phải.
    '@media (min-width: 768px) and (max-width: 1023px)': { display: 'inline' },
    '@media (min-width: 1280px)': { display: 'inline' },
  },
  offlineBar: {
    backgroundColor: sketch.yellow,
    color: sketch.tintInk,
    borderBottomWidth: 2,
    borderBottomStyle: 'solid',
    borderBottomColor: sketch.ink,
    paddingTop: 7,
    paddingBottom: 7,
    paddingLeft: 16,
    paddingRight: 16,
    textAlign: 'center',
    fontSize: 11,
    fontWeight: 700,
  },
  main: {
    width: '100%',
    maxWidth: 1440,
    marginLeft: 'auto',
    marginRight: 'auto',
    paddingTop: 24,
    paddingBottom: 'calc(76px + env(safe-area-inset-bottom))',
    paddingLeft: 16,
    paddingRight: 16,
    overflowX: 'clip',
    '@media (min-width: 640px)': { paddingLeft: 24, paddingRight: 24 },
    '@media (min-width: 768px)': { paddingBottom: 56 },
    '@media (min-width: 1024px)': { paddingLeft: 40, paddingRight: 40, paddingTop: 32 },
  },
  studio: {
    maxWidth: 'none',
    paddingLeft: 10,
    paddingRight: 10,
    paddingTop: 10,
    '@media (min-width: 640px)': { paddingLeft: 18, paddingRight: 18 },
    '@media (min-width: 1024px)': { paddingLeft: 24, paddingRight: 24, paddingTop: 12 },
  },
  bottomNav: {
    position: 'fixed',
    left: 0,
    right: 0,
    bottom: 0,
    zIndex: 30,
    borderTopWidth: 2,
    borderTopStyle: 'solid',
    borderTopColor: sketch.ink,
    backgroundColor: sketch.surface,
    paddingBottom: 'env(safe-area-inset-bottom)',
    '@media (min-width: 768px)': { display: 'none' },
  },
  bottomNavInner: {
    marginLeft: 'auto',
    marginRight: 'auto',
    maxWidth: 448,
    display: 'grid',
    gridTemplateColumns: 'repeat(4, minmax(0, 1fr))',
  },
  bottomItem: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    gap: 3,
    paddingTop: 8,
    paddingBottom: 8,
    paddingLeft: 4,
    paddingRight: 4,
    fontSize: 11,
    fontWeight: 600,
    lineHeight: 1.2,
    color: sketch.inkSoft,
    textDecoration: 'none',
    whiteSpace: 'nowrap',
  },
  bottomItemActive: { color: sketch.ink },
  bottomChip: {
    width: 46,
    height: 26,
    display: 'grid',
    placeItems: 'center',
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: 'transparent',
    borderRadius: sketch.radiusPill,
    color: sketch.inkSoft,
  },
  bottomChipActive: {
    backgroundColor: sketch.yellow,
    borderColor: sketch.ink,
    color: sketch.tintInk,
  },
  drawerOverlay: {
    position: 'fixed',
    inset: 0,
    zIndex: 50,
    '@media (min-width: 1024px)': { display: 'none' },
  },
  drawerScrim: {
    position: 'absolute',
    inset: 0,
    backgroundColor: 'rgba(24, 21, 17, 0.55)',
    borderWidth: 0,
    padding: 0,
    cursor: 'pointer',
  },
  drawerPanel: {
    position: 'absolute',
    top: 0,
    bottom: 0,
    left: 0,
    width: 300,
    maxWidth: '86vw',
    overflowY: 'auto',
    overscrollBehavior: 'contain',
    backgroundColor: sketch.paper,
    borderRightWidth: 2,
    borderRightStyle: 'solid',
    borderRightColor: sketch.ink,
    paddingTop: 'calc(14px + env(safe-area-inset-top))',
    paddingBottom: 'calc(14px + env(safe-area-inset-bottom))',
    paddingLeft: 16,
    paddingRight: 16,
  },
  drawerHead: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
    marginBottom: 8,
  },
  drawerGroupLabel: {
    marginTop: 18,
    marginBottom: 6,
    marginLeft: 2,
    marginRight: 2,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 700,
    textTransform: 'uppercase',
    letterSpacing: '0.14em',
    color: sketch.inkMuted,
  },
  drawerFoot: {
    marginTop: 22,
    paddingTop: 14,
    borderTopWidth: 2,
    borderTopStyle: 'dashed',
    borderTopColor: sketch.lineSoft,
  },
  userRow: {
    display: 'flex',
    alignItems: 'center',
    gap: 10,
    marginTop: 10,
    paddingTop: 10,
    paddingBottom: 10,
    paddingLeft: 10,
    paddingRight: 10,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    backgroundColor: sketch.surface,
  },
  userMeta: { minWidth: 0, flexGrow: 1 },
  userMetaName: {
    display: 'block',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    fontSize: 13,
    fontWeight: 700,
    color: sketch.ink,
  },
  userMetaEmail: {
    display: 'block',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    fontSize: 11,
    color: sketch.inkSoft,
  },
});

function GroupItems({ group, isActive, onNavigate }) {
  return (
    <div>
      {group.items.map((item) => {
        const active = isActive(item);
        return (
          <Link
            key={item.to + item.label}
            to={item.to}
            onClick={onNavigate}
            aria-current={active ? 'page' : undefined}
            {...stylex.props(styles.menuItem, active ? styles.menuItemActive : null)}
          >
            <Icon name={item.icon} className="h-4 w-4 shrink-0" />
            <span>{item.label}</span>
          </Link>
        );
      })}
    </div>
  );
}

function MenuContent({ onNavigate }) {
  const isActive = useActive();
  const { user, logout } = useAuth();
  const navigate = useNavigate();

  return (
    <div>
      {GROUPS.map((group) => (
        <div key={group.label}>
          <p {...stylex.props(styles.drawerGroupLabel)}>{group.label}</p>
          <GroupItems group={group} isActive={isActive} onNavigate={onNavigate} />
        </div>
      ))}
      <div {...stylex.props(styles.drawerFoot)}>
        <Link
          to="/settings"
          onClick={onNavigate}
          {...stylex.props(styles.menuItem, isActive({ to: '/settings' }) ? styles.menuItemActive : null)}
        >
          <Icon name="settings" className="h-4 w-4 shrink-0" />
          <span>Hồ sơ &amp; cài đặt</span>
        </Link>
        <div {...stylex.props(styles.userRow)}>
          <span {...stylex.props(styles.avatar)}>{initials(user?.name) || 'PT'}</span>
          <span {...stylex.props(styles.userMeta)}>
            <span {...stylex.props(styles.userMetaName)}>{user?.name}</span>
            <span {...stylex.props(styles.userMetaEmail)}>{user?.email}</span>
          </span>
          <button
            type="button"
            title="Đăng xuất"
            aria-label="Đăng xuất"
            onClick={() => {
              logout();
              navigate('/login');
            }}
            {...stylex.props(styles.iconButton)}
          >
            <Icon name="logout" className="h-4 w-4" />
          </button>
        </div>
      </div>
    </div>
  );
}

export default function Layout({ children }) {
  const { isDark, setMode, customization } = useTheme();
  const { offline, logout } = useAuth();
  const location = useLocation();
  const navigate = useNavigate();
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [allOpen, setAllOpen] = useState(false);
  const allMenuRef = useRef(null);
  const isActive = useActive();

  // Liquid Glass chỉ còn cho chrome điều hướng: bottom nav mobile giữ hành vi
  // cũ (chỉ khi material=liquid bật); header luôn là Glass (xem dưới).
  const liquidMaterial = customization?.material === 'liquid';
  const liquidBottomNav = liquidMaterial && Boolean(customization?.glassComponents?.bottomNav?.enabled);
  const BottomNavShell = liquidBottomNav ? Glass : 'nav';

  useEffect(() => {
    setDrawerOpen(false);
    setAllOpen(false);
  }, [location.pathname, location.search]);

  useEffect(() => {
    if (!allOpen) return undefined;
    const onPointerDown = (event) => {
      if (allMenuRef.current && !allMenuRef.current.contains(event.target)) setAllOpen(false);
    };
    const onKey = (event) => {
      if (event.key === 'Escape') setAllOpen(false);
    };
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('keydown', onKey);
    };
  }, [allOpen]);

  const groupPathActive = (groupLabel) => {
    const group = GROUPS.find((g) => g.label === groupLabel);
    return group ? group.items.some((i) => isActive(i)) : false;
  };

  const headerSx = stylex.props(styles.headerBar);

  return (
    <div {...stylex.props(isDark ? sketchDark : null, styles.root)}>
      <Glass
        as="header"
        variant="regular"
        optics={BAR_GLASS_OPTICS}
        className={clsx('app-header', headerSx.className)}
      >
        <div {...stylex.props(styles.headerInner)}>
          <button
            type="button"
            onClick={() => setDrawerOpen(true)}
            aria-label="Mở menu"
            aria-expanded={drawerOpen}
            {...stylex.props(styles.menuButton)}
          >
            <Icon name="menu" className="h-4 w-4" />
          </button>

          <Link to="/dashboard" aria-label="Exsmart" {...stylex.props(styles.logoLink)}>
            <span {...stylex.props(styles.logoBox)}>
              <BrandLogo size={42} />
            </span>
            <span {...stylex.props(styles.wordmark)}>
              <span {...stylex.props(styles.wordmarkName)}>Exsmart</span>
              <span {...stylex.props(styles.wordmarkHand)}>sổ tay tập luyện</span>
            </span>
          </Link>

          <nav aria-label="Điều hướng chính" {...stylex.props(styles.primaryNav)}>
            {PRIMARY.map((item) => {
              // Tổng quan không có trong GROUPS (chỉ ở header) nên phải khớp route trực tiếp của mục.
              const active = isActive(item) || groupPathActive(item.group);
              return (
                <Link
                  key={item.to}
                  to={item.to}
                  aria-current={active ? 'page' : undefined}
                  {...stylex.props(styles.navPill, active ? styles.navPillActive : null)}
                >
                  <Icon name={item.icon} className="h-4 w-4 shrink-0" />
                  {item.label}
                </Link>
              );
            })}
            <div ref={allMenuRef} {...stylex.props(styles.allMenuWrap)}>
              <button
                type="button"
                aria-haspopup="menu"
                aria-expanded={allOpen}
                onClick={() => setAllOpen((v) => !v)}
                {...stylex.props(styles.navPill, allOpen ? styles.navPillActive : null)}
              >
                <Icon name="menu" className="h-4 w-4 shrink-0" />
                Tất cả
                <Icon name="chevronDown" className="h-3.5 w-3.5 shrink-0" />
              </button>
              {allOpen && (
                <div role="menu" aria-label="Tất cả mục điều hướng" {...stylex.props(styles.allMenuPanel)}>
                  {GROUPS.map((group) => (
                    <div key={group.label}>
                      <p {...stylex.props(styles.groupLabel)}>
                        <span {...stylex.props(styles.groupDot)} aria-hidden="true" />
                        {group.label}
                      </p>
                      <GroupItems group={group} isActive={isActive} onNavigate={() => setAllOpen(false)} />
                    </div>
                  ))}
                </div>
              )}
            </div>
          </nav>

          <div {...stylex.props(styles.rightCluster)}>
            <button
              type="button"
              onClick={() => setMode(isDark ? 'light' : 'dark')}
              title={isDark ? 'Chuyển sang nền sáng' : 'Chuyển sang nền tối'}
              aria-label="Đổi chế độ sáng tối"
              {...stylex.props(styles.iconButton)}
            >
              <Icon name={isDark ? 'sun' : 'moon'} className="h-4 w-4" />
            </button>
            <Link to="/settings" title="Hồ sơ & cài đặt" aria-label="Hồ sơ & cài đặt" {...stylex.props(styles.userPill)}>
              <span {...stylex.props(styles.avatar)}>
                <UserInitials />
              </span>
              <UserHeaderName />
              <Icon name="chevronDown" className="h-3 w-3" />
            </Link>
            <button
              type="button"
              title="Đăng xuất"
              aria-label="Đăng xuất"
              onClick={() => {
                logout();
                navigate('/login');
              }}
              {...stylex.props(styles.iconButton, styles.logoutButton)}
            >
              <Icon name="logout" className="h-4 w-4" />
            </button>
          </div>
        </div>
      </Glass>

      {offline ? (
        <div role="status" {...stylex.props(styles.offlineBar)}>
          Đang dùng phiên đã lưu trên máy · chưa kết nối lại được máy chủ. Thử tải lại khi có mạng.
        </div>
      ) : null}

      <main {...stylex.props(styles.main, location.pathname === '/muscles' && styles.studio)}>
        <div key={location.pathname} className="animate-fade-up">
          {children}
        </div>
      </main>

      <BottomNavShell
        {...(liquidBottomNav
          ? { as: 'nav', variant: 'panel', optics: BOTTOM_NAV_GLASS_OPTICS }
          : {})}
        aria-label="Điều hướng nhanh"
        {...stylex.props(styles.bottomNav)}
      >
        <div {...stylex.props(styles.bottomNavInner)}>
          {MOBILE_NAV.map((item) => {
            const active = item.end
              ? location.pathname === item.to
              : location.pathname.startsWith(item.to);
            return (
              <Link
                key={item.to}
                to={item.to}
                aria-current={active ? 'page' : undefined}
                {...stylex.props(styles.bottomItem, active ? styles.bottomItemActive : null)}
              >
                <span {...stylex.props(styles.bottomChip, active ? styles.bottomChipActive : null)}>
                  <Icon name={item.icon} className="h-[18px] w-[18px]" />
                </span>
                {item.label}
              </Link>
            );
          })}
        </div>
      </BottomNavShell>

      {drawerOpen && (
        <div {...stylex.props(styles.drawerOverlay)}>
          <button
            type="button"
            aria-label="Đóng menu"
            onClick={() => setDrawerOpen(false)}
            {...stylex.props(styles.drawerScrim)}
          />
          <div
            role="dialog"
            aria-modal="true"
            aria-label="Menu điều hướng"
            className="app-drawer"
            {...stylex.props(styles.drawerPanel)}
          >
            <div {...stylex.props(styles.drawerHead)}>
              <Link to="/dashboard" onClick={() => setDrawerOpen(false)} {...stylex.props(styles.logoLink)}>
                <span {...stylex.props(styles.logoBox)}>
                  <BrandLogo size={42} />
                </span>
                <span {...stylex.props(styles.wordmark)}>
                  <span {...stylex.props(styles.wordmarkName)}>Exsmart</span>
                </span>
              </Link>
              <button
                type="button"
                aria-label="Đóng menu"
                onClick={() => setDrawerOpen(false)}
                {...stylex.props(styles.iconButton)}
              >
                <Icon name="close" className="h-4 w-4" />
              </button>
            </div>
            <MenuContent onNavigate={() => setDrawerOpen(false)} />
          </div>
        </div>
      )}
    </div>
  );
}

function UserInitials() {
  const { user } = useAuth();
  return <>{initials(user?.name) || 'PT'}</>;
}

function UserHeaderName() {
  const { user } = useAuth();
  if (!user?.name) return null;
  return <span {...stylex.props(styles.userName)}>{user.name}</span>;
}

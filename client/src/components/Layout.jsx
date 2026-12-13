import { useEffect, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import clsx from 'clsx';
import { useAuth } from '../hooks/useAuth.jsx';
import { useTheme } from '../hooks/useTheme.jsx';
import { Icon } from './ui.jsx';
import BrandLogo from './BrandLogo.jsx';
import Glass from '../glass/Glass.jsx';
import { BAR_GLASS_OPTICS, BOTTOM_NAV_GLASS_OPTICS } from '../glass/config.js';
import { initials } from '../lib/format.js';
import { formatLongDate, todayKey } from '../lib/date.js';

const GROUPS = [
  {
    label: 'Hôm nay',
    items: [{ to: '/dashboard', label: 'Tổng quan', icon: 'dashboard', end: true }],
  },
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

const MOBILE_NAV = [
  { to: '/dashboard', label: 'Tổng quan', icon: 'dashboard', end: true },
  { to: '/body-log', label: 'Cơ thể', icon: 'activity' },
  { to: '/nutrition', label: 'Dinh dưỡng', icon: 'utensils' },
  { to: '/training', label: 'Giáo án', icon: 'dumbbell' },
  { to: '/research', label: 'Nghiên cứu', icon: 'book' },
];

const NAV_COLLAPSED_KEY = 'ptbrain.navCollapsed';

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

function NavItem({ item, active, onClick, rail = false }) {
  return (
    <Link
      to={item.to}
      onClick={onClick}
      title={rail ? item.label : undefined}
      aria-label={rail ? item.label : undefined}
      aria-current={active ? 'page' : undefined}
      className={clsx(
        'group relative flex h-9 items-center gap-2.5 rounded-md px-2.5 text-[13px] font-medium transition-all duration-150',
        active
          ? 'bg-white/[0.11] text-white shadow-[inset_0_1px_0_rgba(255,255,255,0.08)] before:absolute before:inset-y-1.5 before:left-0 before:w-[3px] before:rounded-r before:bg-pine-300'
          : 'text-white/60 hover:bg-white/[0.06] hover:text-white/95',
        rail && 'justify-center px-0',
      )}
    >
      <Icon
        name={item.icon}
        className={clsx(
          'h-4 w-4 shrink-0 transition-transform duration-150 group-hover:scale-105',
          active ? 'text-pine-300' : 'text-white/50 group-hover:text-white/80',
        )}
      />
      {!rail && <span className="truncate">{item.label}</span>}
    </Link>
  );
}

function SidebarContent({ onNavigate, rail = false, onCollapse, onExpand }) {
  const { user, logout } = useAuth();
  const isActive = useActive();
  const navigate = useNavigate();

  return (
    <div className="flex h-full flex-col">
      <div className={clsx('flex h-14 items-center gap-2.5 border-b border-white/[0.08]', rail ? 'justify-center px-0' : 'px-4')}>
        <Link to="/dashboard" onClick={onNavigate} className="flex min-w-0 items-center gap-2.5">
          <BrandLogo size={30} />
          {!rail && (
            <span className="min-w-0">
              <span className="block truncate font-display text-[16px] font-semibold leading-none text-white">
                PT Brain
              </span>
              <span className="mt-1 block truncate font-mono text-[11px] uppercase tracking-[0.14em] text-pine-300">
                Evidence-based
              </span>
            </span>
          )}
        </Link>
        {!rail && onCollapse && (
          <button
            type="button"
            onClick={onCollapse}
            title="Thu gọn thanh điều hướng"
            aria-label="Thu gọn thanh điều hướng"
            aria-expanded="true"
            className="ml-auto hidden h-7 w-7 shrink-0 place-items-center rounded text-white/65 transition-colors hover:bg-white/[0.06] hover:text-white lg:grid"
          >
            <Icon name="chevronRight" className="h-4 w-4 rotate-180" />
          </button>
        )}
      </div>

      <nav
        aria-label="Điều hướng chính"
        className={clsx('flex-1 overflow-y-auto pb-4', rail ? 'px-2 pt-4' : 'px-2')}
      >
        {GROUPS.map((group) => (
          <div key={group.label}>
            {!rail && <p className="nav-section">{group.label}</p>}
            {rail && <div className="mx-2 my-3 border-t border-white/[0.07]" />}
            <div className="space-y-0.5">
              {group.items.map((item) => (
                <NavItem
                  key={item.to}
                  item={item}
                  active={isActive(item)}
                  onClick={onNavigate}
                  rail={rail}
                />
              ))}
            </div>
          </div>
        ))}
      </nav>

      <div className={clsx('border-t border-white/[0.08] p-2', rail && 'px-1')}>
        {rail && onExpand && (
          <button
            type="button"
            onClick={onExpand}
            title="Mở rộng thanh điều hướng"
            aria-label="Mở rộng thanh điều hướng"
            aria-expanded="false"
            className="mb-1 hidden h-9 w-full items-center justify-center rounded-md text-white/65 transition-colors hover:bg-white/[0.05] hover:text-white lg:flex"
          >
            <Icon name="chevronRight" className="h-4 w-4" />
          </button>
        )}
        <Link
          to="/settings"
          onClick={onNavigate}
          title="Cài đặt"
          className={clsx(
            'flex h-9 items-center gap-2.5 rounded-md px-2.5 text-[13px] font-medium transition-colors',
            'text-white/60 hover:bg-white/[0.05] hover:text-white',
            rail && 'justify-center px-0',
          )}
        >
          <Icon name="settings" className="h-4 w-4 shrink-0 text-white/45" />
          {!rail && 'Cài đặt'}
        </Link>

        <div
          className={clsx(
            'mt-1 flex items-center gap-2.5 rounded-md px-2 py-2',
            rail && 'justify-center px-0',
          )}
        >
          <span className="grid h-7 w-7 shrink-0 place-items-center rounded-full border border-white/15 bg-white/[0.06] font-mono text-[11px] font-medium text-white">
            {initials(user?.name) || 'PT'}
          </span>
          {!rail && (
            <>
              <span className="min-w-0 flex-1">
                <span className="block truncate text-[12px] font-medium text-white/90">{user?.name}</span>
                <span className="sidebar-user-email block truncate text-[11px] text-white/60">{user?.email}</span>
              </span>
              <button
                type="button"
                title="Đăng xuất"
                aria-label="Đăng xuất"
                onClick={() => {
                  logout();
                  navigate('/login');
                }}
                className="grid h-9 w-9 place-items-center rounded text-white/65 transition-colors hover:bg-white/[0.06] hover:text-white"
              >
                <Icon name="logout" className="h-3.5 w-3.5" />
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}

export default function Layout({ children }) {
  const { isDark, toggle, customization } = useTheme();
  const liquidMaterial = customization?.material === 'liquid';
  const headerConfig = customization?.glassComponents?.header;
  const liquidHeader = liquidMaterial
    ? Boolean(headerConfig?.enabled)
    : (customization?.components?.header || 'glass') === 'glass';
  const HeaderShell = liquidHeader ? Glass : 'header';
  // Bottom-nav chỉ dùng kính khi Liquid bật và component này được bật; chế độ
  // Standard mặc định nền đặc để chữ luôn đọc rõ trên mọi nội dung cuộn qua.
  const liquidBottomNav = liquidMaterial && Boolean(customization?.glassComponents?.bottomNav?.enabled);
  const BottomNavShell = liquidBottomNav ? Glass : 'nav';
  const { offline } = useAuth();
  const location = useLocation();
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [navCollapsed, setNavCollapsed] = useState(() => {
    try {
      return window.localStorage.getItem(NAV_COLLAPSED_KEY) === '1';
    } catch {
      return false;
    }
  });

  useEffect(() => {
    setDrawerOpen(false);
  }, [location.pathname, location.search]);

  useEffect(() => {
    try {
      window.localStorage.setItem(NAV_COLLAPSED_KEY, navCollapsed ? '1' : '0');
    } catch {
      // Trình duyệt chặn localStorage: chỉ mất trạng thái sau khi tải lại.
    }
  }, [navCollapsed]);

  const isActive = useActive();
  const activeItem = GROUPS.flatMap((g) => g.items).find((item) => isActive(item));
  const section =
    (location.pathname === '/settings' ? 'Tài khoản' : null) ||
    GROUPS.find((g) => g.items.some((i) => i.to.split('?')[0] === location.pathname))?.label ||
    'PT Brain';
  const activeLabel =
    location.pathname === '/settings' ? 'Hồ sơ & cài đặt' : activeItem?.label || null;

  return (
    <div className="min-h-screen">
      {/* Desktop / tablet rail */}
      <aside
        id="app-sidebar"
        className={clsx(
          'app-shell fixed inset-y-0 left-0 z-40 hidden w-16 border-r transition-[width] duration-200 md:block',
          navCollapsed ? 'lg:w-16' : 'lg:w-[248px]',
        )}
      >
        <div className={clsx('h-full', navCollapsed ? 'hidden' : 'hidden lg:block')}>
          <SidebarContent onCollapse={() => setNavCollapsed(true)} />
        </div>
        <div className={clsx('h-full', navCollapsed ? 'block' : 'lg:hidden')}>
          <SidebarContent
            rail
            onExpand={navCollapsed ? () => setNavCollapsed(false) : undefined}
          />
        </div>
      </aside>

      <div
        className={clsx(
          'transition-[padding] duration-200 md:pl-16',
          navCollapsed ? 'lg:pl-16' : 'lg:pl-[248px]',
        )}
      >
        <HeaderShell
          {...(liquidHeader
            ? {
                as: 'header',
                variant: 'regular',
                optics: BAR_GLASS_OPTICS,
                style: { '--ts-header-bg': 'transparent', '--ts-header-blur': 'none' },
              }
            : {})}
          className="app-header sticky top-0 z-30"
        >
          <div className="mx-auto flex h-14 max-w-[1320px] items-center gap-3 px-4 sm:px-6 lg:px-8">
            <button
              type="button"
              onClick={() => setDrawerOpen(true)}
              className="header-control grid h-9 w-9 place-items-center rounded-md border border-line bg-surface text-slate-600 md:hidden dark:border-white/10 dark:bg-white/[0.03] dark:text-slate-300"
              aria-label="Mở menu"
            >
              <Icon name="menu" className="h-4 w-4" />
            </button>

            <Link to="/dashboard" className="flex min-h-11 items-center gap-2 md:hidden">
              <BrandLogo size={26} />
              <span className="font-display text-[15px] font-semibold text-slate-900 dark:text-white">
                PT Brain
              </span>
            </Link>

            <div className="hidden min-w-0 items-center gap-2 md:flex">
              <span className="header-crumb rounded bg-paper-2 px-2 py-0.5 font-mono text-[11px] font-medium uppercase tracking-[0.12em] text-pine-700 dark:bg-white/[0.06] dark:text-pine-300">
                {section}
              </span>
              {activeLabel && (
                <>
                  <Icon name="chevronRight" className="h-3 w-3 text-slate-300 dark:text-slate-600" />
                  <span className="truncate text-[13px] font-semibold text-slate-800 dark:text-slate-100">
                    {activeLabel}
                  </span>
                </>
              )}
              <span className="mx-1 h-3 w-px bg-line dark:bg-white/[0.1]" aria-hidden="true" />
              <span className="header-date truncate font-mono text-[11.5px] text-slate-500 dark:text-slate-400">
                {formatLongDate(todayKey())}
              </span>
            </div>

            <div className="ml-auto flex items-center gap-1.5">
              <button
                type="button"
                onClick={toggle}
                className="header-control grid h-9 w-9 place-items-center rounded-md border border-line bg-surface text-slate-500 transition-colors hover:border-line-strong hover:bg-paper-2 hover:text-slate-900 dark:border-white/10 dark:bg-white/[0.03] dark:text-slate-400 dark:hover:bg-white/[0.07] dark:hover:text-white"
                title={isDark ? 'Chuyển sang nền sáng' : 'Chuyển sang nền tối'}
                aria-label="Đổi chế độ sáng tối"
              >
                <Icon name={isDark ? 'sun' : 'moon'} className="h-4 w-4" />
              </button>
              <Link
                to="/settings"
                className="header-control hidden items-center gap-2 rounded-md border border-line bg-surface py-1 pl-1 pr-2.5 transition-colors hover:border-line-strong hover:bg-paper-2 sm:flex dark:border-white/10 dark:bg-white/[0.03] dark:hover:border-white/20"
                title="Hồ sơ & cài đặt"
              >
                <span className="grid h-7 w-7 place-items-center rounded-full bg-pine-700 font-mono text-[11px] font-medium text-white dark:bg-pine-500 dark:text-[color:var(--ts-on-accent-500)]">
                  <UserInitials />
                </span>
                <UserHeaderName />
                <Icon name="chevronDown" className="h-3 w-3 text-slate-500 dark:text-slate-400" />
              </Link>
            </div>
          </div>
        </HeaderShell>

        {offline ? (
          <div
            role="status"
            className="border-b border-amber-200 bg-amber-50 px-4 py-1.5 text-center text-[11px] font-medium text-amber-800 dark:border-amber-900/60 dark:bg-amber-950/40 dark:text-amber-200"
          >
            Đang dùng phiên đã lưu trên máy · chưa kết nối lại được máy chủ. Thử tải lại khi có mạng.
          </div>
        ) : null}

        <main className="mx-auto w-full max-w-[1320px] overflow-x-clip px-4 pb-[calc(72px+env(safe-area-inset-bottom))] pt-6 sm:px-6 md:pb-14 lg:px-8 lg:pt-8">
          <div key={location.pathname} className="animate-fade-up">
            {children}
          </div>
        </main>
      </div>

      {/* Mobile bottom nav */}
      <BottomNavShell
        {...(liquidBottomNav
          ? { as: 'nav', variant: 'panel', optics: BOTTOM_NAV_GLASS_OPTICS }
          : {})}
        aria-label="Điều hướng nhanh"
        className="fixed inset-x-0 bottom-0 z-30 border-t border-line bg-surface/95 pb-[env(safe-area-inset-bottom)] backdrop-blur-md md:hidden dark:border-white/[0.08] dark:bg-surface-deep/95"
      >
        <div className="mx-auto grid max-w-md grid-cols-5">
          {MOBILE_NAV.map((item) => {
            const active = item.end
              ? location.pathname === item.to
              : location.pathname.startsWith(item.to);
            return (
              <Link
                key={item.to}
                to={item.to}
                aria-current={active ? 'page' : undefined}
                className={clsx(
                  'flex flex-col items-center gap-1 whitespace-nowrap px-1 py-2 text-center text-[11px] font-medium leading-tight',
                  active ? 'text-pine-700 dark:text-pine-300' : 'text-slate-500 dark:text-slate-300',
                )}
              >
                <Icon name={item.icon} className="h-[18px] w-[18px]" />
                {item.label}
              </Link>
            );
          })}
        </div>
      </BottomNavShell>

      {/* Mobile drawer */}
      {drawerOpen && (
        <div className="fixed inset-0 z-50 md:hidden">
          <button
            type="button"
            className="absolute inset-0 bg-black/50"
            onClick={() => setDrawerOpen(false)}
            aria-label="Đóng menu"
          />
          <div
            role="dialog"
            aria-modal="true"
            aria-label="Menu điều hướng"
            className="app-shell app-drawer absolute inset-y-0 left-0 w-[280px] shadow-overlay"
          >
            <button
              type="button"
              onClick={() => setDrawerOpen(false)}
              className="absolute right-2 top-2 z-10 grid h-10 w-10 place-items-center rounded text-white/75 hover:bg-white/[0.08] hover:text-white"
              aria-label="Đóng menu"
            >
              <Icon name="close" className="h-4 w-4" />
            </button>
            <SidebarContent onNavigate={() => setDrawerOpen(false)} />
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
  return (
    <span className="hidden max-w-[130px] truncate text-[12px] font-medium text-slate-700 md:inline dark:text-slate-200">
      {user.name}
    </span>
  );
}

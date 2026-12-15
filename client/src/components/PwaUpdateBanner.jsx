import { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from '../styles/tokens.stylex.js';
import { useTheme } from '../hooks/useTheme.jsx';
import { Button, Icon } from './ui.jsx';

const styles = stylex.create({
  banner: {
    position: 'fixed',
    left: 16,
    right: 16,
    bottom: 'calc(4.5rem + env(safe-area-inset-bottom))',
    zIndex: 35,
    marginLeft: 'auto',
    marginRight: 'auto',
    maxWidth: 448,
    display: 'flex',
    alignItems: 'center',
    gap: 12,
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusControl,
    boxShadow: `3px 3px 0 ${sketch.shadow}`,
    paddingTop: 12,
    paddingBottom: 12,
    paddingLeft: 12,
    paddingRight: 12,
    '@media (min-width: 768px)': { bottom: 16 },
  },
  icon: {
    display: 'grid',
    placeItems: 'center',
    width: 32,
    height: 32,
    flexShrink: 0,
    borderRadius: sketch.radiusPill,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    backgroundColor: sketch.yellow,
    color: sketch.tintInk,
  },
  body: { minWidth: 0, flexGrow: 1, flexShrink: 1 },
  title: {
    margin: 0,
    fontSize: 13,
    fontWeight: 800,
    lineHeight: 1.35,
    color: sketch.ink,
  },
  note: {
    marginTop: 2,
    marginBottom: 0,
    fontSize: 11.5,
    lineHeight: 1.45,
    color: sketch.inkSoft,
  },
  close: {
    display: 'grid',
    placeItems: 'center',
    width: 36,
    height: 36,
    flexShrink: 0,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: 'transparent',
    borderRadius: sketch.radiusPill,
    backgroundColor: 'transparent',
    color: sketch.inkSoft,
    cursor: 'pointer',
    transitionProperty: 'background-color, color, border-color',
    transitionDuration: '140ms',
    ':hover': { backgroundColor: sketch.surface2, borderColor: sketch.ink, color: sketch.ink },
  },
});

/**
 * Khi service worker mới chiếm quyền điều khiển trang, JS đang chạy vẫn là bản
 * cũ. Hiện banner để người dùng chủ động tải lại thay vì phải đóng/mở app.
 */
export default function PwaUpdateBanner() {
  const { isDark } = useTheme();
  const [visible, setVisible] = useState(false);
  const [dismissed, setDismissed] = useState(() => {
    try {
      return window.sessionStorage.getItem('ptbrain:pwa-banner-dismissed') === '1';
    } catch {
      return false;
    }
  });

  useEffect(() => {
    if (!import.meta.env.PROD || !('serviceWorker' in navigator)) return undefined;
    // Lần cài đặt đầu tiên chưa có controller; tránh hiện banner ngay.
    if (!navigator.serviceWorker.controller) return undefined;

    let refreshing = false;
    const onControllerChange = () => {
      if (refreshing) return;
      refreshing = true;
      setVisible(true);
    };
    navigator.serviceWorker.addEventListener('controllerchange', onControllerChange);
    return () => navigator.serviceWorker.removeEventListener('controllerchange', onControllerChange);
  }, []);

  if (!visible || dismissed) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      {...stylex.props(isDark ? sketchDark : null, styles.banner)}
    >
      <span {...stylex.props(styles.icon)}>
        <Icon name="download" className="h-4 w-4" />
      </span>
      <div {...stylex.props(styles.body)}>
        <p {...stylex.props(styles.title)}>Đã có bản mới</p>
        <p {...stylex.props(styles.note)}>Tải lại để dùng phiên bản mới nhất.</p>
      </div>
      <Button size="sm" onClick={() => window.location.reload()}>
        Tải lại
      </Button>
      <button
        type="button"
        {...stylex.props(styles.close)}
        aria-label="Đóng thông báo"
        onClick={() => {
          setDismissed(true);
          try {
            window.sessionStorage.setItem('ptbrain:pwa-banner-dismissed', '1');
          } catch {
            /* chỉ mất trạng thái đóng khi tải lại trang */
          }
        }}
      >
        <Icon name="close" className="h-4 w-4" />
      </button>
    </div>
  );
}

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useState,
} from 'react';
import { buildStudioVars } from '../theme/apply.js';
import { DEFAULT_CUSTOMIZATION, normalizeCustomization } from '../theme/presets.js';
import ThemeFxLayer from '../theme/ThemeFxLayer.jsx';

const ThemeContext = createContext(null);
const THEME_KEY = 'pt-theme';
const STUDIO_KEY = 'ptbrain.studio.v1';
const STUDIO_VARS_KEY = 'ptbrain.studio.vars.v1';

function readStudio() {
  try {
    const raw = localStorage.getItem(STUDIO_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      const normalized = normalizeCustomization(parsed);
      // Cấu hình cũ chưa có appearance: kế thừa lựa chọn sáng/tối đã lưu (pt-theme).
      if (!parsed?.appearance) {
        try {
          const legacy = localStorage.getItem(THEME_KEY);
          if (legacy === 'light' || legacy === 'dark') {
            normalized.appearance = { ...normalized.appearance, mode: legacy };
          }
        } catch {
          /* ignore */
        }
      }
      return normalized;
    }
  } catch {
    /* ignore */
  }
  return normalizeCustomization(DEFAULT_CUSTOMIZATION);
}

/** Chế độ appearance -> theme hiệu lực: hệ thống theo OS, còn lại cố định. */
function resolveModeTheme(mode, isSystemDark) {
  if (mode === 'light' || mode === 'dark') return mode;
  return isSystemDark ? 'dark' : 'light';
}

function writeStudio(value) {
  try {
    localStorage.setItem(STUDIO_KEY, JSON.stringify(value));
  } catch {
    /* ignore */
  }
}

/**
 * Lưu sẵn biến CSS cho cả 2 chế độ để theme-init.js áp dụng trước khi React
 * mount — tránh nháy màu khi tải lại trang với theme tùy chỉnh.
 */
function persistBootVars(customization) {
  try {
    localStorage.setItem(
      STUDIO_VARS_KEY,
      JSON.stringify({
        version: 1,
        themeId: customization.themeId,
        light: buildStudioVars(customization, 'light'),
        dark: buildStudioVars(customization, 'dark'),
      }),
    );
  } catch {
    /* ignore */
  }
}

const STUDIO_FONT_URL =
  'https://fonts.googleapis.com/css2?family=DM+Sans:wght@400;500;600;700&family=Fraunces:opsz,wght@9..144,400;9..144,600&family=IBM+Plex+Mono:wght@400;500&family=Manrope:wght@400;500;600;700&family=Playfair+Display:wght@400;600&family=Space+Grotesk:wght@400;500;600;700&display=swap';

/** Tải lười các cặp font của Theme Studio (6 họ) — người dùng mặc định Journal không phải trả chi phí này. */
export function ensureStudioFonts() {
  if (typeof document === 'undefined') return;
  if (document.getElementById('ts-studio-fonts')) return;
  const link = document.createElement('link');
  link.id = 'ts-studio-fonts';
  link.rel = 'stylesheet';
  link.href = STUDIO_FONT_URL;
  document.head.appendChild(link);
}

function applyRoot(customization, mode) {
  if (customization.typeId && customization.typeId !== 'journal') ensureStudioFonts();
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  const vars = buildStudioVars(customization, mode);
  for (const [name, value] of Object.entries(vars)) {
    root.style.setProperty(name, value);
  }
  root.dataset.tsTheme = customization.themeId;
  root.dataset.tsMode = mode;
  root.dataset.tsButton = customization.components.button;
  root.dataset.tsCard = customization.components.card;
  root.dataset.tsMetric = customization.components.metric;
  root.dataset.tsTransition = customization.effects?.transition || 'settle';

  const shell = vars['--ts-shell'];
  const meta = document.querySelector('meta[name="theme-color"]');
  if (shell && meta) meta.setAttribute('content', `rgb(${shell})`);
}

export function ThemeProvider({ children }) {
  const [customization, setCustomization] = useState(readStudio);
  const [systemDark, setSystemDark] = useState(
    () =>
      typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches,
  );
  const [theme, setTheme] = useState(() =>
    resolveModeTheme(customization.appearance?.mode, systemDark),
  );

  useLayoutEffect(() => {
    const root = document.documentElement;
    root.classList.toggle('dark', theme === 'dark');
    applyRoot(customization, theme);
    try {
      localStorage.setItem(THEME_KEY, theme);
    } catch {
      /* ignore */
    }
  }, [theme, customization]);

  // Theo dõi OS khi appearance.mode = 'system'.
  useEffect(() => {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return undefined;
    const query = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = (event) => setSystemDark(event.matches);
    query.addEventListener?.('change', onChange);
    return () => query.removeEventListener?.('change', onChange);
  }, []);

  // appearance.mode là nguồn đúng của sáng/tối; toggle tạm thời ở Studio
  // preview vẫn qua setTheme nhưng sẽ đồng bộ lại khi mode thay đổi.
  useEffect(() => {
    setTheme(resolveModeTheme(customization.appearance?.mode, systemDark));
  }, [customization.appearance?.mode, systemDark]);

  // Chuẩn bị biến CSS cho lần tải kế tiếp (theme-init.js chạy trước bundle).
  useEffect(() => {
    persistBootVars(customization);
  }, [customization]);

  // Đồng bộ khi mở nhiều tab: một tab áp dụng theme thì tab còn lại theo ngay.
  useEffect(() => {
    const onStorage = (event) => {
      if (event.key === STUDIO_KEY && event.newValue) {
        try {
          setCustomization(normalizeCustomization(JSON.parse(event.newValue)));
        } catch {
          /* ignore */
        }
      }
      if (event.key === THEME_KEY && (event.newValue === 'dark' || event.newValue === 'light')) {
        setTheme(event.newValue);
      }
    };
    window.addEventListener('storage', onStorage);
    return () => window.removeEventListener('storage', onStorage);
  }, []);

  const applyCustomization = useCallback((next) => {
    const normalized = normalizeCustomization(next);
    setCustomization(normalized);
    writeStudio(normalized);
    return normalized;
  }, []);

  const resetCustomization = useCallback(() => {
    const normalized = normalizeCustomization(DEFAULT_CUSTOMIZATION);
    setCustomization(normalized);
    writeStudio(normalized);
    return normalized;
  }, []);

  /** Đặt chế độ sáng/tối bền vững (header + Studio dùng chung). */
  const setMode = useCallback((mode) => {
    setCustomization((current) => {
      const normalized = normalizeCustomization({
        ...current,
        appearance: { ...current.appearance, mode },
      });
      writeStudio(normalized);
      return normalized;
    });
  }, []);

  const value = useMemo(
    () => ({
      theme,
      isDark: theme === 'dark',
      toggle: () => setTheme((current) => (current === 'dark' ? 'light' : 'dark')),
      setMode,
      setTheme,
      customization,
      applyCustomization,
      resetCustomization,
    }),
    [theme, customization, applyCustomization, resetCustomization, setMode],
  );

  return (
    <ThemeContext.Provider value={value}>
      <div className="ts-root">
        <ThemeFxLayer customization={customization} />
        <div className="ts-content">{children}</div>
      </div>
    </ThemeContext.Provider>
  );
}

export function useTheme() {
  const ctx = useContext(ThemeContext);
  if (!ctx) throw new Error('useTheme phải dùng bên trong ThemeProvider');
  return ctx;
}

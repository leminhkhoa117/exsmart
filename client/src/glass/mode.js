/**
 * Glass mode + user settings.
 *
 * - refract: Blink + backdrop-filter + URL SVG filter.
 * - frost: blur/tint/rim cho Safari, Firefox hoặc khi tắt lens.
 * - solid: nền đục khi người dùng tắt transparency (hoặc hệ điều hành yêu cầu
 *   giảm trong suốt).
 */

export const GLASS_SETTINGS_KEY = 'exsmart.glass.v1';

export const DEFAULT_GLASS_SETTINGS = Object.freeze({
  transparency: 'on',
  refraction: true,
  clarity: 0.95,
});

const TRANSPARENCY_VALUES = new Set(['system', 'on', 'off']);

const clamp = (value, min, max) => Math.min(max, Math.max(min, value));

export function normalizeGlassSettings(value) {
  const source = value && typeof value === 'object' ? value : {};
  const transparency = TRANSPARENCY_VALUES.has(source.transparency)
    ? source.transparency
    : DEFAULT_GLASS_SETTINGS.transparency;
  const refraction =
    typeof source.refraction === 'boolean' ? source.refraction : DEFAULT_GLASS_SETTINGS.refraction;
  const rawClarity = Number(source.clarity);
  const clarity = Number.isFinite(rawClarity)
    ? clamp(rawClarity, 0, 1)
    : DEFAULT_GLASS_SETTINGS.clarity;

  return { transparency, refraction, clarity };
}

export function parseGlassSettings(raw) {
  if (typeof raw === 'string') {
    try {
      return normalizeGlassSettings(JSON.parse(raw));
    } catch {
      return { ...DEFAULT_GLASS_SETTINGS };
    }
  }
  return normalizeGlassSettings(raw);
}

export function readGlassSettings(storage) {
  try {
    const raw = storage?.getItem?.(GLASS_SETTINGS_KEY);
    if (raw) return parseGlassSettings(raw);
  } catch {
    // localStorage bị chặn hoặc dữ liệu hỏng: dùng mặc định.
  }
  return { ...DEFAULT_GLASS_SETTINGS };
}

export function writeGlassSettings(storage, settings) {
  try {
    storage?.setItem?.(GLASS_SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    // Không lưu được thì vẫn giữ giá trị trong phiên.
  }
}

/**
 * Chỉ Blink vẽ được url(#filter) bên trong backdrop-filter. Mọi trình duyệt
 * trên iOS đều là WebKit, kể cả khi UA ghi CriOS/EdgiOS; iPad desktop-mode
 * giả Macintosh nên phải dựa thêm vào maxTouchPoints.
 */
export function supportsRefraction(environment = {}) {
  const ua = String(environment.userAgent || '');
  const maxTouchPoints = Number(environment.maxTouchPoints) || 0;
  const supportsBackdrop =
    environment.supportsBackdropFilter ??
    Boolean(
      typeof CSS !== 'undefined' &&
        typeof CSS.supports === 'function' &&
        CSS.supports('backdrop-filter', 'blur(1px)'),
    );

  const isIOS = /iPad|iPhone|iPod/i.test(ua) || (/Macintosh/i.test(ua) && maxTouchPoints > 1);
  const isChromium = /(?:Chrome|Chromium|CriOS)\//i.test(ua);

  return Boolean(supportsBackdrop && isChromium && !isIOS);
}

export function resolveGlassMode(settings, { reducedTransparency = false, supported = true } = {}) {
  const safe = normalizeGlassSettings(settings);
  if (safe.transparency === 'off') return 'solid';
  if (safe.transparency === 'system' && reducedTransparency) return 'solid';
  if (safe.refraction && supported) return 'refract';
  return 'frost';
}

export function createGlassModeController({
  win = typeof window !== 'undefined' ? window : null,
  storage,
  root,
} = {}) {
  const safeStorage = storage ?? win?.localStorage;

  let settings = readGlassSettings(safeStorage);
  const media =
    typeof win?.matchMedia === 'function'
      ? win.matchMedia('(prefers-reduced-transparency: reduce)')
      : null;

  const supported = supportsRefraction({
    userAgent: win?.navigator?.userAgent || '',
    maxTouchPoints: win?.navigator?.maxTouchPoints || 0,
    supportsBackdropFilter:
      typeof win?.CSS?.supports === 'function'
        ? win.CSS.supports('backdrop-filter', 'blur(1px)')
        : undefined,
  });

  let mode = resolveGlassMode(settings, {
    reducedTransparency: Boolean(media?.matches),
    supported,
  });

  const listeners = new Set();
  const rootElement = root ?? win?.document?.documentElement;

  function applyClarity() {
    try {
      rootElement?.style?.setProperty('--lg-clarity', String(settings.clarity));
    } catch {
      // document chưa sẵn sàng (SSR/test) — bỏ qua.
    }
  }

  function notify() {
    for (const listener of listeners) {
      try {
        listener({ settings: { ...settings }, mode, supported });
      } catch {
        // Một subscriber lỗi không được chặn các subscriber khác.
      }
    }
  }

  function recompute(fromMedia = false) {
    const next = resolveGlassMode(settings, {
      reducedTransparency: Boolean(media?.matches),
      supported,
    });
    if (next !== mode) {
      mode = next;
      notify();
    } else if (fromMedia) {
      notify();
    }
  }

  function onMediaChange() {
    recompute(true);
  }

  function onStorage(event) {
    if (event?.key !== GLASS_SETTINGS_KEY) return;
    settings = parseGlassSettings(event.newValue);
    applyClarity();
    recompute();
    notify();
  }

  function setSettings(partial, { persist = true } = {}) {
    settings = normalizeGlassSettings({ ...settings, ...partial });
    applyClarity();
    recompute();
    if (persist) writeGlassSettings(safeStorage, settings);
    notify();
    return { ...settings };
  }

  function resetSettings() {
    settings = { ...DEFAULT_GLASS_SETTINGS };
    applyClarity();
    recompute();
    writeGlassSettings(safeStorage, settings);
    notify();
    return { ...settings };
  }

  function subscribe(listener) {
    if (typeof listener !== 'function') return () => {};
    listeners.add(listener);
    return () => listeners.delete(listener);
  }

  if (typeof media?.addEventListener === 'function') {
    media.addEventListener('change', onMediaChange);
  } else {
    media?.addListener?.(onMediaChange);
  }
  win?.addEventListener?.('storage', onStorage);

  applyClarity();

  return {
    get settings() {
      return { ...settings };
    },
    get mode() {
      return mode;
    },
    get supported() {
      return supported;
    },
    getSettings: () => ({ ...settings }),
    getMode: () => mode,
    setSettings,
    resetSettings,
    subscribe,
    destroy() {
      listeners.clear();
      if (typeof media?.removeEventListener === 'function') {
        media.removeEventListener('change', onMediaChange);
      } else {
        media?.removeListener?.(onMediaChange);
      }
      win?.removeEventListener?.('storage', onStorage);
    },
  };
}

let sharedController = null;

export function initGlassMode(options) {
  if (typeof window === 'undefined') return null;
  if (!sharedController) sharedController = createGlassModeController(options);
  return sharedController;
}

export function getGlassMode() {
  return sharedController ?? initGlassMode();
}

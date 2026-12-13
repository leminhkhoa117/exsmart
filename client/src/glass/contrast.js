/**
 * Text contrast theo backdrop (tuỳ chọn).
 *
 * Trình duyệt không cho đọc màu thật phía sau một phần tử, nên app tự đăng ký
 * các "lightness source" (nền trang, canvas, ảnh lớn...). Mỗi glass surface lấy
 * mẫu vài điểm, trộn với tint của chính nó rồi chọn data-tone có hysteresis.
 */

const clamp = (value, min, max) => Math.min(max, Math.max(min, value));

export function srgbToLinear(channel) {
  const c = clamp(Number(channel) || 0, 0, 1);
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

/** OKLab lightness từ sRGB 0..1. */
export function rgbToOklabLightness({ r = 0, g = 0, b = 0 } = {}) {
  const lr = srgbToLinear(r);
  const lg = srgbToLinear(g);
  const lb = srgbToLinear(b);

  const l = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb);
  const m = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb);
  const s = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb);

  return clamp(0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 0, 1);
}

function parseAlpha(raw, fallback = 1) {
  if (raw === undefined) return fallback;
  const text = String(raw).trim();
  if (!text) return fallback;
  const value = text.endsWith('%') ? parseFloat(text) / 100 : parseFloat(text);
  return Number.isFinite(value) ? clamp(value, 0, 1) : fallback;
}

function parseRgbPart(raw, scale = 255) {
  const text = String(raw).trim();
  const value = text.endsWith('%') ? (parseFloat(text) / 100) * scale : parseFloat(text);
  if (!Number.isFinite(value)) return null;
  return scale === 255 ? clamp(value, 0, 255) / 255 : clamp(value, 0, 1);
}

function splitColorArgs(body) {
  const slash = body.indexOf('/');
  const main = slash >= 0 ? body.slice(0, slash) : body;
  const alpha = slash >= 0 ? body.slice(slash + 1).trim() : undefined;
  return { main: main.trim(), alpha };
}

function parseHex(value) {
  const raw = value.slice(1);
  if (![3, 4, 6, 8].includes(raw.length)) return null;
  const expand = (part) => (part.length === 1 ? part + part : part);
  const short = raw.length === 3 || raw.length === 4;
  const step = short ? 1 : 2;
  const parts = [];
  for (let i = 0; i < raw.length; i += step) parts.push(expand(raw.slice(i, i + step)));
  const [r, g, b, a] = parts.map((part) => parseInt(part, 16));
  if ([r, g, b].some((item) => !Number.isFinite(item))) return null;
  return {
    r: r / 255,
    g: g / 255,
    b: b / 255,
    a: Number.isFinite(a) ? a / 255 : 1,
  };
}

function oklchToRgb(L, C, H) {
  const h = (H * Math.PI) / 180;
  const a = C * Math.cos(h);
  const b = C * Math.sin(h);

  const l = Math.pow(L + 0.3963377774 * a + 0.2158037573 * b, 3);
  const m = Math.pow(L - 0.1055613458 * a - 0.0638541728 * b, 3);
  const s = Math.pow(L - 0.0894841775 * a - 1.291485548 * b, 3);

  const linR = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
  const linG = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
  const linB = -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s;

  const toSrgb = (channel) =>
    channel <= 0.0031308 ? 12.92 * channel : 1.055 * Math.pow(channel, 1 / 2.4) - 0.055;

  return {
    r: clamp(toSrgb(linR), 0, 1),
    g: clamp(toSrgb(linG), 0, 1),
    b: clamp(toSrgb(linB), 0, 1),
  };
}

/**
 * Parse các dạng màu computed thường gặp. Trả r/g/b 0..1 + a + OKLab L.
 * Không hỗ trợ color(display-p3 …) hoặc lab()/lch() — trả null để bỏ qua.
 */
export function parseCssColor(value) {
  if (typeof value !== 'string') return null;
  const text = value.trim().toLowerCase();
  if (!text) return null;
  if (text === 'transparent') return { r: 0, g: 0, b: 0, a: 0, l: 0 };
  if (text === 'white') return { r: 1, g: 1, b: 1, a: 1, l: 1 };
  if (text === 'black') return { r: 0, g: 0, b: 0, a: 1, l: 0 };
  if (text.startsWith('#')) {
    const hex = parseHex(text);
    return hex ? { ...hex, l: rgbToOklabLightness(hex) } : null;
  }

  const open = text.indexOf('(');
  const close = text.lastIndexOf(')');
  if (open < 0 || close < 0) return null;

  const fn = text.slice(0, open).trim();
  if (fn === 'oklch' || fn === 'oklab') {
    const { main, alpha } = splitColorArgs(text.slice(open + 1, close));
    const parts = main.replace(/,/g, ' ').trim().split(/\s+/);
    if (parts.length < 3) return null;
    const Lraw = parts[0].endsWith('%') ? parseFloat(parts[0]) / 100 : parseFloat(parts[0]);
    if (!Number.isFinite(Lraw)) return null;
    const L = clamp(Lraw, 0, 1);
    const C = parseFloat(parts[1]);
    const H = parseFloat(parts[2]);
    if (fn === 'oklch' && Number.isFinite(C) && Number.isFinite(H)) {
      return { ...oklchToRgb(L, C, H), a: parseAlpha(alpha), l: L };
    }
    const aLab = parseFloat(parts[1]);
    const bLab = parseFloat(parts[2]);
    if (Number.isFinite(aLab) && Number.isFinite(bLab)) {
      return {
        ...oklchToRgb(L, Math.hypot(aLab, bLab), (Math.atan2(bLab, aLab) * 180) / Math.PI),
        a: parseAlpha(alpha),
        l: L,
      };
    }
    return { r: 0, g: 0, b: 0, a: parseAlpha(alpha), l: L };
  }

  if (fn === 'rgb' || fn === 'rgba') {
    const { main, alpha } = splitColorArgs(text.slice(open + 1, close));
    let parts = main.replace(/,/g, ' ').trim().split(/\s+/);
    if (parts.length < 3) return null;
    // Cú pháp cũ rgba(r, g, b, a) đặt alpha ở phần tử thứ tư.
    let inlineAlpha = alpha;
    if (parts.length >= 4 && inlineAlpha === undefined) {
      inlineAlpha = parts[3];
      parts = parts.slice(0, 3);
    }
    const r = parseRgbPart(parts[0]);
    const g = parseRgbPart(parts[1]);
    const b = parseRgbPart(parts[2]);
    if (r === null || g === null || b === null) return null;
    return { r, g, b, a: parseAlpha(inlineAlpha), l: rgbToOklabLightness({ r, g, b }) };
  }

  if (fn === 'color') {
    const { main, alpha } = splitColorArgs(text.slice(open + 1, close));
    const parts = main.replace(/,/g, ' ').trim().split(/\s+/);
    if (parts[0] !== 'srgb' || parts.length < 4) return null;
    const r = parseRgbPart(parts[1], 1);
    const g = parseRgbPart(parts[2], 1);
    const b = parseRgbPart(parts[3], 1);
    if (r === null || g === null || b === null) return null;
    return { r, g, b, a: parseAlpha(alpha), l: rgbToOklabLightness({ r, g, b }) };
  }

  return null;
}

export function colorLightness(color) {
  if (!color) return null;
  if (Number.isFinite(color.l)) return clamp(color.l, 0, 1);
  return rgbToOklabLightness(color);
}

/** Độ sáng nhìn thấy sau khi pha tint của kính. */
export function mixThroughTint(backdropLightness, tintColor, tintAlpha) {
  if (!Number.isFinite(backdropLightness)) return null;
  const alpha = clamp(Number(tintAlpha) || 0, 0, 1);
  const tintL = colorLightness(tintColor);
  if (tintL === null) return backdropLightness;
  return tintL * alpha + backdropLightness * (1 - alpha);
}

/** Hysteresis để text không nhấp nháy khi backdrop dao động quanh ngưỡng. */
export function chooseTone(lightness, previous = null) {
  if (!Number.isFinite(lightness)) return previous;
  if (lightness > 0.66) return 'light';
  if (lightness < 0.56) return 'dark';
  return previous || (lightness >= 0.61 ? 'light' : 'dark');
}

const DEFAULT_POINTS = [
  [0.5, 0.5],
  [0.22, 0.22],
  [0.78, 0.22],
  [0.22, 0.78],
  [0.78, 0.78],
];

function intersects(a, b) {
  return !(
    a.right <= b.left ||
    a.left >= b.right ||
    a.bottom <= b.top ||
    a.top >= b.bottom
  );
}

export function createLightnessRegistry({ viewport } = {}) {
  const sources = [];
  const getViewport =
    viewport ||
    (() => ({
      width: typeof window !== 'undefined' ? window.innerWidth : 0,
      height: typeof window !== 'undefined' ? window.innerHeight : 0,
    }));

  function registerLightnessSource(source) {
    if (!source || typeof source.sample !== 'function') {
      throw new Error('Lightness source cần hàm sample(fx, fy)');
    }
    sources.push(source);
    sources.sort((a, b) => (Number(b.z) || 0) - (Number(a.z) || 0));
    return () => {
      const index = sources.indexOf(source);
      if (index >= 0) sources.splice(index, 1);
    };
  }

  function sample(rect, points = DEFAULT_POINTS) {
    if (!rect || rect.width <= 0 || rect.height <= 0) return null;
    const vp = getViewport() || { width: 0, height: 0 };

    for (const source of sources) {
      let bounds = null;
      try {
        bounds = typeof source.bounds === 'function' ? source.bounds() : null;
      } catch {
        bounds = null;
      }
      if (bounds && !intersects(bounds, rect)) continue;

      const values = [];
      for (const [px, py] of points) {
        const x = rect.left + rect.width * px;
        const y = rect.top + rect.height * py;
        if (bounds && (x < bounds.left || x > bounds.right || y < bounds.top || y > bounds.bottom)) {
          continue;
        }
        const fx = bounds ? (x - bounds.left) / (bounds.width || 1) : x / (vp.width || 1);
        const fy = bounds ? (y - bounds.top) / (bounds.height || 1) : y / (vp.height || 1);
        let value = null;
        try {
          value = source.sample(fx, fy);
        } catch {
          value = null;
        }
        if (Number.isFinite(value)) values.push(clamp(value, 0, 1));
      }

      if (values.length) {
        return values.reduce((sum, value) => sum + value, 0) / values.length;
      }
    }

    return null;
  }

  return {
    registerLightnessSource,
    sample,
    get size() {
      return sources.length;
    },
  };
}

let sharedRegistry = null;

export function getLightnessRegistry() {
  if (!sharedRegistry) sharedRegistry = createLightnessRegistry();
  return sharedRegistry;
}

export function registerLightnessSource(source) {
  return getLightnessRegistry().registerLightnessSource(source);
}

/**
 * Gắn data-tone cho một glass surface. Caller cần đăng ký ít nhất một
 * lightness source để có dữ liệu; nếu không, hàm giữ nguyên tone cũ.
 */
export function attachContrast(element, options = {}) {
  if (!element) return { destroy() {} };
  const registry = options.registry || getLightnessRegistry();
  const intervalMs = options.intervalMs ?? 1500;
  const onTone = options.onTone;
  let destroyed = false;
  let scrollTimer = 0;
  let interval = 0;
  let observer = null;
  let resizeObserver = null;
  let intersectionObserver = null;
  // Chỉ đo mẫu nền khi bề mặt thật sự nằm trong viewport; bề mặt ngoài màn hình
  // không cần sample mỗi 1500ms (tiết kiệm layout read liên tục khi cuộn dài).
  let visible = typeof IntersectionObserver === 'undefined';

  function evaluate() {
    if (destroyed || !visible || !element.isConnected) return;
    if (document.visibilityState === 'hidden') return;

    const rect = element.getBoundingClientRect();
    const backdrop = registry.sample(rect);
    if (!Number.isFinite(backdrop)) return;

    let tint = null;
    try {
      tint = parseCssColor(getComputedStyle(element).backgroundColor);
    } catch {
      tint = null;
    }

    const alpha = tint?.a ?? 0;
    const lightness = mixThroughTint(backdrop, tint, alpha);
    const tone = chooseTone(lightness, element.dataset.tone || null);
    if (tone) element.dataset.tone = tone;
    onTone?.(tone, lightness);
  }

  function scheduleScroll() {
    if (scrollTimer) return;
    scrollTimer = setTimeout(() => {
      scrollTimer = 0;
      evaluate();
    }, 120);
  }

  function onVisibility() {
    if (document.visibilityState === 'visible') evaluate();
  }

  window.addEventListener('resize', evaluate);
  window.addEventListener('scroll', scheduleScroll, { passive: true });
  document.addEventListener('visibilitychange', onVisibility);

  if (typeof MutationObserver !== 'undefined' && document.documentElement) {
    observer = new MutationObserver(evaluate);
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['class', 'style', 'data-theme', 'data-ts-mode'],
    });
  }
  if (typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(evaluate);
    resizeObserver.observe(element);
  }
  if (typeof IntersectionObserver !== 'undefined') {
    intersectionObserver = new IntersectionObserver(
      (entries) => {
        visible = entries[0]?.isIntersecting ?? false;
        if (visible) evaluate();
      },
      { threshold: 0 },
    );
    intersectionObserver.observe(element);
  }
  if (intervalMs > 0) interval = setInterval(evaluate, intervalMs);

  evaluate();

  return {
    evaluate,
    destroy() {
      destroyed = true;
      if (scrollTimer) clearTimeout(scrollTimer);
      if (interval) clearInterval(interval);
      observer?.disconnect();
      resizeObserver?.disconnect();
      intersectionObserver?.disconnect();
      window.removeEventListener('resize', evaluate);
      window.removeEventListener('scroll', scheduleScroll);
      document.removeEventListener('visibilitychange', onVisibility);
    },
  };
}

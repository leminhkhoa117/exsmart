import { mixHex, readableOn, triplet } from './color.js';
import {
  getAccentScale,
  getDangerScale,
  getInkScale,
  getShape,
  getTheme,
  getTypePair,
  getWarnScale,
} from './presets.js';
import { componentVars, componentVarsFor, effectVars } from './variants.js';

function scaleVars(prefix, scale) {
  const vars = {};
  for (const [step, hex] of Object.entries(scale)) {
    vars[`--ts-${prefix}-${step}`] = triplet(hex);
  }
  return vars;
}

/**
 * Các biến nền tảng dùng chung cho cả app, preview và từng ô variant.
 * mode: 'light' | 'dark'
 */
export function buildBaseVars(config, mode = 'light') {
  const theme = getTheme(config.themeId);
  const surfaces = theme.surfaces[mode === 'dark' ? 'dark' : 'light'];
  const type = getTypePair(config.typeId);
  const shape = getShape(config.shapeId);
  const shell = theme.shell;
  const accent = getAccentScale(theme, config.accentOverride);
  const inkVars = scaleVars('ink', getInkScale(theme));

  // Liquid light có ambient accent phía sau nội dung. Ở nền đã pha màu, ink-500
  // chỉ còn ~3.8–4.6:1 (dưới AA cho nhãn 11px). Dùng bậc 600 cho mọi text
  // "muted" trong Liquid sáng; Standard giữ nguyên thang ink.
  if (config.material === 'liquid' && mode !== 'dark') {
    // Cả text muted cấp 400 và 500 đều nằm trên ambient ấm; kéo về 600 để
    // nhãn 9.5–11px đạt AA thay vì 3.2–4.0:1.
    inkVars['--ts-ink-400'] = inkVars['--ts-ink-600'];
    inkVars['--ts-ink-500'] = inkVars['--ts-ink-600'];
  }

  if (config.material === 'liquid' && mode === 'dark') {
    // Ambient tối cũng nâng nền; ink-400 có theme chỉ còn 4.43:1. Dùng 300
    // cho text muted trong Liquid tối để giữ AA.
    inkVars['--ts-ink-400'] = inkVars['--ts-ink-300'];
    inkVars['--ts-ink-500'] = inkVars['--ts-ink-300'];
  }

  // Nền trang tùy chỉnh từ Studio (appearance): màu giấy riêng ghi đè giấy
  // của preset, độ sáng dịch cả 4 bề mặt giấy về đen/trắng theo % đã chọn.
  let { paper, paper2, surface, surface2 } = surfaces;
  const customBg = config.appearance?.background;
  if (customBg) {
    paper = customBg;
    paper2 = mixHex(customBg, mode === 'dark' ? '#ffffff' : '#000000', 0.07);
  }
  const brightness = Number(config.appearance?.brightness);
  if (Number.isFinite(brightness) && brightness !== 100) {
    const amt = Math.min(Math.abs(brightness - 100) / 100, 0.4);
    const target = brightness < 100 ? '#000000' : '#ffffff';
    paper = mixHex(paper, target, amt);
    paper2 = mixHex(paper2, target, amt);
    surface = mixHex(surface, target, amt);
    surface2 = mixHex(surface2, target, amt);
  }

  return {
    ...inkVars,
    ...scaleVars('accent', accent),
    ...scaleVars('danger', getDangerScale(theme)),
    ...scaleVars('warn', getWarnScale(theme)),
    '--ts-on-accent-400': readableOn(accent[400]),
    '--ts-on-accent-500': readableOn(accent[500]),
    '--ts-on-accent-600': readableOn(accent[600]),
    '--ts-on-accent-700': readableOn(accent[700]),
    '--ts-paper': triplet(paper),
    '--ts-paper-2': triplet(paper2),
    '--ts-surface': triplet(surface),
    '--ts-surface-2': triplet(surface2),
    '--ts-line': triplet(surfaces.line),
    '--ts-line-strong': triplet(surfaces.lineStrong),
    '--ts-page-deep': triplet(surfaces.pageDeep),
    '--ts-surface-deep': triplet(surfaces.surfaceDeep),
    '--ts-shell': triplet(shell),
    '--ts-shell-2': triplet(mixHex(shell, '#ffffff', 0.07)),
    '--ts-shell-3': triplet(mixHex(shell, '#000000', 0.32)),
    '--ts-shell-ink': triplet('#e8e5db'),
    '--ts-accent-live': `rgb(var(--ts-accent-${mode === 'dark' ? '400' : '600'}))`,
    '--ts-font-display': type.display,
    '--ts-font-sans': type.sans,
    '--ts-font-mono': type.mono,
    '--ts-radius': String(shape.radius),
    ...effectVars(config.effects),
  };
}

/** Toàn bộ biến của một cấu hình, gồm cả component. */
export function buildStudioVars(config, mode = 'light') {
  return {
    ...buildBaseVars(config, mode),
    ...componentVars(config.components, mode),
  };
}

/** Biến nền + đúng một nhóm component, dùng cho ô xem trước variant. */
export function buildVariantVars(config, group, value, mode = 'light') {
  return {
    ...buildBaseVars(config, mode),
    ...componentVarsFor(group, value, mode),
  };
}

export const buildThemeVars = buildStudioVars;

/**
 * Liquid mode runtime: áp material lên các component class đã đăng ký.
 *
 * Engine chỉ chạy cho surface "macro" trong budget; surface nhỏ dùng CSS glass
 * (không displacement) để tránh hàng chục SVG filter trên một trang.
 */

import { getGlassShapeRadius } from '../theme/presets.js';
import { attachGlass } from './engine.js';
import { getGlassMode } from './mode.js';
import { LIQUID_COMPONENT_SELECTORS, resolveVariant } from './componentMap.js';
import { LENS_DISPERSION } from './config.js';

const LENS_MIN_AREA = 6000;
const LENS_BUDGET = 4;
// Sidebar full-height thường chỉ thấy nền phẳng; lens lớn ở đây tốn GPU mà
// gần như không thấy khúc xạ. Giữ CSS glass + specular CSS.
const LENS_EXCLUDE = new Set(['sidebar']);

const runtime = {
  active: false,
  config: null,
  observer: null,
  frame: 0,
  lensCount: 0,
  unsubscribeMode: null,
  lensTimer: 0,
  classTimer: 0,
  pendingLenses: new Map(),
  entries: new Map(),
};

function restoreRuntimeClasses() {
  if (!runtime.active) return;
  for (const [element, entry] of runtime.entries) {
    if (entry.managed && element.isConnected && !element.classList.contains('lg')) {
      element.classList.add('lg');
    }
  }
}

const scheduleSync = () => {
  if (!runtime.active || runtime.frame) return;
  runtime.frame = 1;
  const run = () => {
    runtime.frame = 0;
    sync();
  };
  if (typeof queueMicrotask === 'function') queueMicrotask(run);
  else setTimeout(run, 0);
};

const modeForCss = () => (getGlassMode()?.getMode?.() === 'solid' ? 'solid' : 'frost');

function isVisible(element) {
  return Boolean(element.getClientRects().length) && element.isConnected;
}

function isNested(element) {
  return Boolean(element.parentElement?.closest?.('.lg'));
}

const LENS_PRIORITY = {
  modal: 100,
  menu: 90,
  header: 70,
  card: 50,
  metric: 40,
  alert: 30,
  button: 20,
};

function lensPriority(key) {
  return LENS_PRIORITY[key] || 10;
}

function evictLowestLens(incomingPriority) {
  let candidate = null;
  let candidatePriority = Infinity;
  for (const [element, entry] of runtime.entries) {
    if (!entry.handle || !entry.managed) continue;
    const priority = lensPriority(entry.key);
    if (priority >= incomingPriority || priority >= candidatePriority) continue;
    candidate = { element, entry };
    candidatePriority = priority;
  }
  if (!candidate) return false;

  candidate.entry.handle.destroy();
  runtime.lensCount = Math.max(0, runtime.lensCount - 1);
  candidate.entry.handle = null;
  candidate.element.__lgHandle = null;
  candidate.element.classList.add('lg');
  candidate.element.dataset.lgLod = 'css';
  candidate.element.dataset.lgMode = modeForCss();
  return true;
}

function remember(element) {
  return {
    radius: element.style.borderRadius || '',
    cardRadius: element.style.getPropertyValue('--ts-card-radius'),
    component: element.dataset.lgComponent || '',
    variant: element.dataset.lgVariant || '',
    managed: element.dataset.lgManaged === 'runtime',
  };
}

function applyShape(element, entry, key, config) {
  if (config.shape === 'auto') {
    element.style.borderRadius = entry.prev.radius;
    if (key === 'card') {
      if (entry.prev.cardRadius) element.style.setProperty('--ts-card-radius', entry.prev.cardRadius);
      else element.style.removeProperty('--ts-card-radius');
    }
    return;
  }

  const radius = getGlassShapeRadius(config.shape);
  if (radius !== 'inherit') element.style.borderRadius = radius;
  if (key === 'card' && radius !== 'inherit') {
    element.style.setProperty('--ts-card-radius', radius);
  }
}

function cleanupElement(element) {
  const entry = runtime.entries.get(element);
  if (!entry) return;

  runtime.pendingLenses.delete(element);

  // Handle của surface do <Glass> quản lý thuộc về React; runtime không được
  // destroy khi tắt Liquid mode, nếu không header/CTA mất material ở mode thường.
  if (entry.handle && entry.managed) {
    entry.handle.destroy();
    runtime.lensCount = Math.max(0, runtime.lensCount - 1);
    element.__lgHandle = null;
  }

  if (entry.managed) {
    element.classList.remove('lg');
    delete element.dataset.lgComponent;
    delete element.dataset.lgVariant;
    delete element.dataset.lgMode;
    delete element.dataset.lgManaged;
    delete element.dataset.lgShape;
    delete element.dataset.lgNested;
    delete element.dataset.lgTone;
    delete element.dataset.lgLod;
  } else {
    if (entry.prev.component) element.dataset.lgComponent = entry.prev.component;
    else delete element.dataset.lgComponent;
    if (entry.prev.variant) element.dataset.lgVariant = entry.prev.variant;
    else delete element.dataset.lgVariant;
  }

  element.style.borderRadius = entry.prev.radius;
  if (entry.prev.cardRadius) element.style.setProperty('--ts-card-radius', entry.prev.cardRadius);
  else element.style.removeProperty('--ts-card-radius');
  element.style.removeProperty('--lg-clarity');
  element.style.removeProperty('--lg-opacity');

  runtime.entries.delete(element);
}

function applyElement(element, definition, config, nested) {
  if (!config?.enabled) {
    cleanupElement(element);
    return;
  }

  const key = definition.key;
  const existing = runtime.entries.get(element);
  const prev = existing?.prev || remember(element);
  const external = !existing?.managed && element.classList.contains('lg');
  const managed = !external;

  if (managed) {
    element.classList.add('lg');
    element.dataset.lgManaged = 'runtime';
  } else {
    element.dataset.lgManaged = 'external';
  }

  element.dataset.lgComponent = key;
  element.dataset.lgVariant = resolveVariant(key, element, config);
  element.dataset.lgShape = config.shape;
  element.dataset.lgNested = nested ? 'true' : 'false';
  if (key === 'button' && element.classList.contains('btn-danger')) {
    element.dataset.lgTone = 'danger';
  } else {
    delete element.dataset.lgTone;
  }
  element.style.setProperty('--lg-clarity', String(config.clarity));
  element.style.setProperty('--lg-opacity', String(config.opacity));

  const temporaryEntry = { prev, managed };
  applyShape(element, temporaryEntry, key, config);

  const area = element.offsetWidth * element.offsetHeight;
  const wantsLens =
    config.lens === 'on' ||
    (config.lens === 'auto' && definition.macro && area >= LENS_MIN_AREA);

  if ((key === 'modal' || key === 'menu') && runtime.lensCount >= LENS_BUDGET) {
    evictLowestLens(lensPriority(key));
  }

  const canLens =
    wantsLens &&
    !nested &&
    !LENS_EXCLUDE.has(key) &&
    isVisible(element) &&
    config.refraction > 0 &&
    runtime.lensCount < LENS_BUDGET;

  let handle = existing?.handle || element.__lgHandle || null;

  // Surface do <Glass> quản lý (header, CTA) giữ engine của nó; runtime chỉ
  // cập nhật optics/style, không tự ý destroy handle của React.
  if (external) {
    if (handle) {
      handle.update({
        bezel: config.bezel,
        refraction: config.refraction,
        dispersion: LENS_DISPERSION[key] ?? 0,
      });
    }
    element.dataset.lgLod = handle ? 'lens' : 'css';
    runtime.entries.set(element, { key, managed: false, prev, handle });
    return;
  }

  if (handle && !canLens) {
    handle.destroy();
    runtime.lensCount = Math.max(0, runtime.lensCount - 1);
    element.__lgHandle = null;
    handle = null;
  }

  if (canLens && !handle) {
    // CSS glass lên trước; gắn lens sau khi layout ổn định. Gắn filter ngay
    // trong lúc React còn commit có thể làm Chromium kẹt compositor.
    runtime.pendingLenses.set(element, {
      key,
      bezel: config.bezel,
      refraction: config.refraction,
      specular: key === 'button' ? 0.6 : 0.5,
    });
    scheduleLensAttach();
  } else if (handle && canLens) {
    runtime.pendingLenses.delete(element);
    handle.update({
      bezel: config.bezel,
      refraction: config.refraction,
      dispersion: 0,
    });
  } else {
    runtime.pendingLenses.delete(element);
  }

  if (!handle) {
    element.dataset.lgMode = modeForCss();
  }
  element.dataset.lgLod = handle ? 'lens' : 'css';

  runtime.entries.set(element, { key, managed, prev, handle });
}

function attachPendingLens() {
  runtime.lensTimer = 0;
  if (!runtime.active) return;
  if (runtime.lensCount >= LENS_BUDGET) {
    runtime.pendingLenses.clear();
    return;
  }

  for (const [element, spec] of runtime.pendingLenses) {
    const entry = runtime.entries.get(element);
    if (!entry || !element.isConnected) {
      runtime.pendingLenses.delete(element);
      continue;
    }
    if (entry.handle) {
      runtime.pendingLenses.delete(element);
      continue;
    }
    if (!isVisible(element) || runtime.lensCount >= LENS_BUDGET) continue;

    try {
      const handle = attachGlass(element, {
        bezel: spec.bezel,
        refraction: spec.refraction,
        dispersion: 0,
        specular: spec.specular,
      });
      runtime.lensCount += 1;
      entry.handle = handle;
      element.__lgHandle = handle;
      element.dataset.lgLod = 'lens';
    } catch {
      // Bỏ qua surface lỗi; CSS glass vẫn còn.
    }
    runtime.pendingLenses.delete(element);
    break;
  }

  if (runtime.pendingLenses.size) scheduleLensAttach(180);
}

function scheduleLensAttach(delay = 800) {
  if (!runtime.active || runtime.lensTimer || !runtime.pendingLenses.size) return;
  runtime.lensTimer = setTimeout(() => {
    runtime.lensTimer = 0;
    attachPendingLens();
  }, delay);
}

function sync() {
  if (!runtime.active || !runtime.config) return;
  const seen = new Set();

  for (const definition of LIQUID_COMPONENT_SELECTORS) {
    const config = runtime.config[definition.key];
    if (!config?.enabled) continue;
    // Control của top bar chỉ là kính khi chính top bar đang là kính.
    if (definition.key === 'chrome' && !runtime.config.header?.enabled) continue;

    let nodes;
    try {
      nodes = document.querySelectorAll(definition.selector);
    } catch {
      continue;
    }

    for (const element of nodes) {
      if (seen.has(element) || !element.isConnected) continue;
      if (element.closest('[data-lg-ignore]')) continue;
      const nested = isNested(element);
      if (nested && !definition.allowNested) continue;
      seen.add(element);
      applyElement(element, definition, config, nested);
    }
  }

  for (const [element] of runtime.entries) {
    if (!seen.has(element) || !element.isConnected) cleanupElement(element);
  }
}

function onModeChange() {
  for (const [element, entry] of runtime.entries) {
    if (!entry.handle && element.isConnected) element.dataset.lgMode = modeForCss();
  }
}

export function startLiquidComponents(config) {
  if (runtime.active) {
    updateLiquidComponents(config);
    return;
  }
  if (typeof document === 'undefined' || !document.body) return;

  runtime.active = true;
  runtime.config = config;
  document.documentElement.dataset.material = 'liquid';
  runtime.unsubscribeMode = getGlassMode()?.subscribe?.(onModeChange) ?? null;
  runtime.observer = new MutationObserver(scheduleSync);
  runtime.observer.observe(document.body, { childList: true, subtree: true });
  // React có thể ghi lại className và làm mất class runtime thêm. Chỉ phục hồi
  // class (không chạy lại toàn bộ engine) để tránh vòng lặp attribute.
  runtime.classTimer = setInterval(restoreRuntimeClasses, 1000);

  sync();
  scheduleSync();
}

export function updateLiquidComponents(config) {
  if (!runtime.active) return;
  runtime.config = config;
  sync();
}

export function stopLiquidComponents() {
  runtime.active = false;
  runtime.config = null;
  runtime.frame = 0;
  if (runtime.lensTimer) clearTimeout(runtime.lensTimer);
  runtime.lensTimer = 0;
  if (runtime.classTimer) clearInterval(runtime.classTimer);
  runtime.classTimer = 0;
  runtime.pendingLenses.clear();
  runtime.observer?.disconnect();
  runtime.observer = null;
  runtime.unsubscribeMode?.();
  runtime.unsubscribeMode = null;

  for (const [element] of runtime.entries) cleanupElement(element);
  runtime.entries.clear();
  runtime.lensCount = 0;

  if (typeof document !== 'undefined') delete document.documentElement.dataset.material;
}

import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DEFAULT_CUSTOMIZATION,
  DEFAULT_GLASS_COMPONENTS,
  GLASS_COMPONENT_DEFS,
  THEMES,
  getGlassShapeRadius,
  normalizeCustomization,
} from '../theme/presets.js';
import { buildBaseVars } from '../theme/apply.js';
import { mixHex, relativeLuminance } from '../theme/color.js';

test('mặc định là component thường, đủ cấu hình glass cho mọi nhóm', () => {
  const normalized = normalizeCustomization(null);
  assert.equal(normalized.material, 'standard');
  assert.equal(Object.keys(normalized.glassComponents).length, GLASS_COMPONENT_DEFS.length);
  assert.deepEqual(normalized.glassComponents.header, DEFAULT_GLASS_COMPONENTS.header);
  assert.equal(normalized.glassComponents.chrome.shape, 'pill');
  assert.equal(normalized.glassComponents.chrome.lens, 'off');
});

test('normalize giữ material liquid và parse từng component defensively', () => {
  const normalized = normalizeCustomization({
    material: 'liquid',
    glassComponents: {
      button: {
        enabled: false,
        variant: 'invalid',
        clarity: 4,
        opacity: -2,
        shape: 'pill',
        lens: 'off',
        bezel: 999,
        refraction: -1,
      },
    },
  });

  assert.equal(normalized.material, 'liquid');
  assert.equal(normalized.glassComponents.button.enabled, false);
  assert.equal(normalized.glassComponents.button.variant, 'tinted');
  assert.equal(normalized.glassComponents.button.clarity, 1);
  assert.equal(normalized.glassComponents.button.opacity, 0);
  assert.equal(normalized.glassComponents.button.shape, 'pill');
  assert.equal(normalized.glassComponents.button.lens, 'off');
  assert.equal(normalized.glassComponents.button.bezel, 60);
  assert.equal(normalized.glassComponents.button.refraction, 0);
});

test('shape map trả radius đúng và pill có mặt cho mọi component', () => {
  assert.equal(getGlassShapeRadius('sharp'), '0px');
  assert.equal(getGlassShapeRadius('soft'), '4px');
  assert.equal(getGlassShapeRadius('rounded'), '10px');
  assert.equal(getGlassShapeRadius('pill'), '999px');
  assert.equal(getGlassShapeRadius('circle'), '50%');
  assert.equal(getGlassShapeRadius('unknown'), 'inherit');

  const normalized = normalizeCustomization({
    glassComponents: {
      header: { shape: 'pill' },
      sidebar: { shape: 'pill' },
      card: { shape: 'pill' },
    },
  });
  assert.equal(normalized.glassComponents.header.shape, 'pill');
  assert.equal(normalized.glassComponents.sidebar.shape, 'pill');
  assert.equal(normalized.glassComponents.card.shape, 'pill');
});

test('material lạ quay về standard', () => {
  assert.equal(normalizeCustomization({ material: 'wrong' }).material, 'standard');
  assert.equal(DEFAULT_CUSTOMIZATION.material, 'standard');
});

test('migrate Liquid defaults cũ nhưng giữ field người dùng đã chỉnh', () => {
  const normalized = normalizeCustomization({
    material: 'liquid',
    glassComponents: {
      header: {
        clarity: 0.9,
        opacity: 0.14,
        bezel: 20,
        refraction: 30,
        shape: 'pill',
      },
      bottomNav: { clarity: 0.94, opacity: 0.16 },
      sidebar: { clarity: 0.94, opacity: 0.1 },
      button: { clarity: 0.94, opacity: 0.3 },
      metric: { clarity: 0.95, opacity: 0.08, shape: 'rounded' },
      card: { clarity: 0.5, opacity: 0.2 },
    },
  });

  assert.equal(normalized.glassComponents.header.clarity, 0.82);
  assert.equal(normalized.glassComponents.header.opacity, 0.3);
  assert.equal(normalized.glassComponents.header.bezel, 28);
  assert.equal(normalized.glassComponents.header.refraction, 54);
  assert.equal(normalized.glassComponents.header.shape, 'pill');
  assert.equal(normalized.glassComponents.bottomNav.opacity, 0.6);
  assert.equal(normalized.glassComponents.sidebar.clarity, 0.06);
  assert.equal(normalized.glassComponents.sidebar.opacity, 0.98);
  assert.equal(normalized.glassComponents.button.opacity, 0.55);
  assert.equal(normalized.glassComponents.metric.shape, 'auto');
  assert.equal(normalized.glassComponents.card.clarity, 0.5);
  assert.equal(normalized.glassComponents.card.opacity, 0.2);
});

test('không migrate cấu hình Liquid đã được chỉnh rõ ràng', () => {
  const normalized = normalizeCustomization({
    material: 'liquid',
    glassComponents: {
      header: { clarity: 0.8, opacity: 0.5 },
      sidebar: { clarity: 0.5, opacity: 0.4 },
    },
  });
  assert.equal(normalized.glassComponents.header.clarity, 0.8);
  assert.equal(normalized.glassComponents.header.opacity, 0.5);
  assert.equal(normalized.glassComponents.sidebar.clarity, 0.5);
  assert.equal(normalized.glassComponents.sidebar.opacity, 0.4);
});

test('migrate các default header cũ sang bản trong + khúc xạ mới, giữ field tự chỉnh', () => {
  const previous = [
    { clarity: 0.5, opacity: 0.56, bezel: 20, refraction: 30 },
    { clarity: 0.68, opacity: 0.42, bezel: 22, refraction: 34 },
    { clarity: 0.78, opacity: 0.34, bezel: 22, refraction: 34 },
  ];
  for (const pair of previous) {
    const normalized = normalizeCustomization({
      material: 'liquid',
      glassComponents: { header: pair },
    });
    assert.equal(normalized.glassComponents.header.clarity, 0.82);
    assert.equal(normalized.glassComponents.header.opacity, 0.3);
    assert.equal(normalized.glassComponents.header.bezel, 28);
    assert.equal(normalized.glassComponents.header.refraction, 54);
  }

  // Clarity/opacity đã là default mới nhưng optics còn default cũ: chỉ nâng optics.
  const opticsOnly = normalizeCustomization({
    material: 'liquid',
    glassComponents: { header: { clarity: 0.82, opacity: 0.3, bezel: 22, refraction: 34 } },
  });
  assert.equal(opticsOnly.glassComponents.header.bezel, 28);
  assert.equal(opticsOnly.glassComponents.header.refraction, 54);

  // Chỉ default mới lưu clarity/opacity + optics cũ cũng được nâng optics.
  const olderOptics = normalizeCustomization({
    material: 'liquid',
    glassComponents: { header: { clarity: 0.82, opacity: 0.3, bezel: 20, refraction: 30 } },
  });
  assert.equal(olderOptics.glassComponents.header.bezel, 28);
  assert.equal(olderOptics.glassComponents.header.refraction, 54);

  // Người dùng tự kéo bezel/refraction thì giữ nguyên khi clarity/opacity migrate.
  const customOptics = normalizeCustomization({
    material: 'liquid',
    glassComponents: {
      header: { clarity: 0.78, opacity: 0.34, bezel: 18, refraction: 60 },
    },
  });
  assert.equal(customOptics.glassComponents.header.clarity, 0.82);
  assert.equal(customOptics.glassComponents.header.opacity, 0.3);
  assert.equal(customOptics.glassComponents.header.bezel, 18);
  assert.equal(customOptics.glassComponents.header.refraction, 60);

  const custom = normalizeCustomization({
    material: 'liquid',
    glassComponents: { header: { clarity: 0.7, opacity: 0.4, bezel: 30, refraction: 52 } },
  });
  assert.equal(custom.glassComponents.header.clarity, 0.7);
  assert.equal(custom.glassComponents.header.opacity, 0.4);
  assert.equal(custom.glassComponents.header.bezel, 30);
  assert.equal(custom.glassComponents.header.refraction, 52);
});

function hexFromTriplet(value) {
  const [r, g, b] = String(value).trim().split(/\s+/).map(Number);
  return `#${[r, g, b].map((n) => n.toString(16).padStart(2, '0')).join('')}`;
}

function contrast(a, b) {
  const la = relativeLuminance(a);
  const lb = relativeLuminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

test('Liquid light: ink-400/500 đạt AA trên nền ambient ở mọi theme', () => {
  const baseConfig = {
    ...DEFAULT_CUSTOMIZATION,
    material: 'liquid',
  };
  for (const theme of THEMES) {
    const vars = buildBaseVars({ ...baseConfig, themeId: theme.id }, 'light');
    const paper = hexFromTriplet(vars['--ts-paper']);
    const accent = hexFromTriplet(vars['--ts-accent-500']);
    const warn = hexFromTriplet(vars['--ts-warn-400']);
    const ambient = mixHex(mixHex(paper, accent, 0.16), warn, 0.1);
    const ink400 = hexFromTriplet(vars['--ts-ink-400']);
    const ink500 = hexFromTriplet(vars['--ts-ink-500']);
    assert.ok(
      contrast(ink400, ambient) >= 4.5,
      `${theme.id}: ink-400 trên ambient chỉ ${contrast(ink400, ambient).toFixed(2)}:1`,
    );
    assert.ok(
      contrast(ink500, ambient) >= 4.5,
      `${theme.id}: ink-500 trên ambient chỉ ${contrast(ink500, ambient).toFixed(2)}:1`,
    );
  }
});

test('Liquid light: badge/status giữ tương phản semantic', () => {
  const baseConfig = {
    ...DEFAULT_CUSTOMIZATION,
    material: 'liquid',
  };
  for (const theme of THEMES) {
    const vars = buildBaseVars({ ...baseConfig, themeId: theme.id }, 'light');
    const paper = hexFromTriplet(vars['--ts-paper']);
    const accent = hexFromTriplet(vars['--ts-accent-500']);
    const warn = hexFromTriplet(vars['--ts-warn-400']);
    const ambient = mixHex(mixHex(paper, accent, 0.16), warn, 0.1);
    const checks = [
      [
        'badge-pine',
        hexFromTriplet(vars['--ts-accent-800']),
        mixHex(ambient, hexFromTriplet(vars['--ts-accent-500']), 0.12),
      ],
      [
        'badge-warn',
        hexFromTriplet(vars['--ts-warn-900']),
        mixHex(ambient, hexFromTriplet(vars['--ts-warn-500']), 0.14),
      ],
      [
        'badge-alert',
        hexFromTriplet(vars['--ts-danger-800']),
        mixHex(ambient, hexFromTriplet(vars['--ts-danger-500']), 0.12),
      ],
      [
        'badge-neutral',
        hexFromTriplet(vars['--ts-ink-700']),
        mixHex(ambient, hexFromTriplet(vars['--ts-ink-500']), 0.1),
      ],
      ['studio-status', hexFromTriplet(vars['--ts-accent-800']), ambient],
    ];
    for (const [name, fg, bg] of checks) {
      assert.ok(
        contrast(fg, bg) >= 4.5,
        `${theme.id}: ${name} chỉ ${contrast(fg, bg).toFixed(2)}:1`,
      );
    }
  }
});

test('Standard light: ink-500 vẫn đạt AA trên paper', () => {
  const baseConfig = {
    ...DEFAULT_CUSTOMIZATION,
    material: 'standard',
  };
  for (const theme of THEMES) {
    const vars = buildBaseVars({ ...baseConfig, themeId: theme.id }, 'light');
    const paper = hexFromTriplet(vars['--ts-paper']);
    const ink500 = hexFromTriplet(vars['--ts-ink-500']);
    assert.ok(
      contrast(ink500, paper) >= 4.5,
      `${theme.id}: ink-500 trên paper chỉ ${contrast(ink500, paper).toFixed(2)}:1`,
    );
  }
});

test('Liquid dark: ink-400 đạt AA trên ambient tối', () => {
  const baseConfig = {
    ...DEFAULT_CUSTOMIZATION,
    material: 'liquid',
  };
  for (const theme of THEMES) {
    const vars = buildBaseVars({ ...baseConfig, themeId: theme.id }, 'dark');
    const paper = hexFromTriplet(vars['--ts-paper']);
    const accent = hexFromTriplet(vars['--ts-accent-400']);
    const warn = hexFromTriplet(vars['--ts-warn-400']);
    const ambient = mixHex(mixHex(paper, accent, 0.16), warn, 0.1);
    const ink400 = hexFromTriplet(vars['--ts-ink-400']);
    assert.ok(
      contrast(ink400, ambient) >= 4.5,
      `${theme.id}: ink-400 dark trên ambient chỉ ${contrast(ink400, ambient).toFixed(2)}:1`,
    );
  }
});

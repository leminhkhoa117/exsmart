import { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import clsx from 'clsx';
import { Badge, Icon, PageHeader, Panel } from '../components/ui.jsx';
import Glass from '../glass/Glass.jsx';
import { SMALL_GLASS_OPTICS } from '../glass/config.js';
import { ensureStudioFonts, useTheme } from '../hooks/useTheme.jsx';
import { buildStudioVars } from '../theme/apply.js';
import {
  DEFAULT_CUSTOMIZATION,
  DEFAULT_GLASS_COMPONENTS,
  EFFECT_GROUPS,
  GLASS_COMPONENT_DEFS,
  GLASS_LENS_MODES,
  GLASS_SHAPES,
  GLASS_VARIANTS,
  SHAPES,
  THEMES,
  THEME_FAMILIES,
  TYPE_PAIRS,
  countActiveEffects,
  countComponentChanges,
  getGlassShapeLabel,
  getOptionLabel,
  getShape,
  getTheme,
  getTypePair,
  normalizeCustomization,
} from '../theme/presets.js';
import { effectVars } from '../theme/variants.js';
import ThemeStage from './studio/ThemeStage.jsx';
import OptionGlyph from './studio/OptionGlyph.jsx';
import MotionDemo from './studio/MotionDemo.jsx';
import TransitionDemo from './studio/TransitionDemo.jsx';

const GLASS_SAMPLES = [
  { variant: 'regular', label: 'Regular', note: 'Nav, toolbar, player.' },
  { variant: 'clear', label: 'Clear', note: 'Icon button trên ảnh.' },
  { variant: 'tinted', label: 'Tinted', note: 'Một primary action.' },
  { variant: 'panel', label: 'Panel', note: 'Menu, sheet có text.' },
];

const PAPER_SWATCHES = [
  { value: null, label: 'Theo bảng màu', color: 'linear-gradient(135deg,#fbf7ec 50%,#171410 50%)' },
  { value: '#fbf7ec', label: 'Giấy vàng', color: '#fbf7ec' },
  { value: '#fffdf6', label: 'Kem trắng', color: '#fffdf6' },
  { value: '#e9f2fa', label: 'Giấy trời', color: '#e9f2fa' },
  { value: '#eef5e9', label: 'Giấy lá', color: '#eef5e9' },
  { value: '#fdeedd', label: 'Giấy san hô', color: '#fdeedd' },
  { value: '#f0ebfa', label: 'Giấy nho', color: '#f0ebfa' },
  { value: '#171410', label: 'Than tối', color: '#171410' },
];

const TABS = [
  { id: 'theme', label: 'Bảng màu', icon: 'palette', count: THEMES.length },
  {
    id: 'effects',
    label: 'Hiệu ứng',
    icon: 'sparkles',
    count: EFFECT_GROUPS.reduce((total, group) => total + group.options.length, 0),
  },
  {
    id: 'components',
    label: 'Vật liệu',
    icon: 'layers',
    count: GLASS_COMPONENT_DEFS.length,
  },
];

function clockLabel() {
  return new Date().toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' });
}

function GlassRange({ label, value, onChange, min = 0, max = 1, step = 0.01 }) {
  return (
    <label className="block min-w-0">
      <span className="flex items-center justify-between gap-2 font-mono text-[10.5px] uppercase tracking-[0.08em] text-slate-600 dark:text-slate-300">
        <span>{label}</span>
        <span className="shrink-0 font-semibold tabular-nums text-slate-900 dark:text-slate-100">
          {Number(value).toFixed(step < 1 ? 2 : 0)}
        </span>
      </span>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
        className="mt-1 h-6 w-full cursor-pointer accent-pine-600 dark:accent-pine-400"
      />
    </label>
  );
}

function GlassComponentRow({ definition, value, onChange }) {
  return (
    <details className="studio-glass-row overflow-hidden rounded-[16px] border-2 border-line bg-surface">
      <summary className="flex cursor-pointer list-none items-center justify-between gap-3 px-3.5 py-3">
        <span className="min-w-0">
          <span className="block text-[12.5px] font-bold text-slate-900 dark:text-slate-100">
            {definition.label}
          </span>
          <span className="block text-[11px] text-slate-600 dark:text-slate-300">
            {definition.note}
          </span>
        </span>
        <span className="flex shrink-0 items-center gap-1.5">
          <span className="rounded-full border-2 border-line bg-paper-2 px-2 py-0.5 font-mono text-[10px] font-semibold uppercase tracking-[0.06em] text-slate-700 dark:text-slate-200">
            {getGlassShapeLabel(value.shape)}
          </span>
          <Icon
            name={value.enabled ? 'check' : 'close'}
            className={clsx('h-3.5 w-3.5', value.enabled ? 'text-emerald-600 dark:text-emerald-300' : 'text-slate-400 dark:text-slate-500')}
          />
        </span>
      </summary>

      <div className="grid gap-3 border-t-2 border-dashed border-line/30 p-3.5 sm:grid-cols-2">
        <div className="flex items-center justify-between gap-3 sm:col-span-2">
          <span className="text-[12px] font-semibold text-slate-700 dark:text-slate-200">
            Bật Liquid Glass
          </span>
          <button
            type="button"
            role="switch"
            aria-label={`Bật Liquid Glass cho ${definition.label}`}
            aria-checked={value.enabled}
            onClick={() => onChange('enabled', !value.enabled)}
            className={`relative h-6 w-10 shrink-0 rounded-full border-2 border-line transition-colors ${
              value.enabled ? 'bg-pine-600 dark:bg-pine-400' : 'bg-paper-2'
            }`}
          >
            <span
              className={`absolute top-0.5 h-4 w-4 rounded-full border-2 border-line bg-surface transition-all ${
                value.enabled ? 'left-[18px]' : 'left-0.5'
              }`}
            />
          </button>
        </div>

        <label className="block min-w-0">
          <span className="label !mb-1 !text-[10.5px]">Variant</span>
          <select
            className="select !h-9 w-full !text-[12px]"
            value={value.variant}
            onChange={(event) => onChange('variant', event.target.value)}
          >
            {GLASS_VARIANTS.map((item) => (
              <option key={item.value} value={item.value}>
                {item.label}
              </option>
            ))}
          </select>
        </label>

        <label className="block min-w-0">
          <span className="label !mb-1 !text-[10.5px]">Kiểu dáng</span>
          <select
            className="select !h-9 w-full !text-[12px]"
            value={value.shape}
            onChange={(event) => onChange('shape', event.target.value)}
          >
            {GLASS_SHAPES.map((item) => (
              <option key={item.value} value={item.value}>
                {item.label}
              </option>
            ))}
          </select>
        </label>

        <label className="block min-w-0 sm:col-span-2">
          <span className="label !mb-1 !text-[10.5px]">Lens</span>
          <select
            className="select !h-9 w-full !text-[12px]"
            value={value.lens}
            onChange={(event) => onChange('lens', event.target.value)}
          >
            {GLASS_LENS_MODES.map((item) => (
              <option key={item.value} value={item.value}>
                {item.label}
              </option>
            ))}
          </select>
        </label>

        <GlassRange label="Độ trong" value={value.clarity} onChange={(next) => onChange('clarity', next)} />
        <GlassRange label="Độ đậm tint" value={value.opacity} onChange={(next) => onChange('opacity', next)} />
        <GlassRange label="Bezel" value={value.bezel} min={0} max={60} step={1} onChange={(next) => onChange('bezel', next)} />
        <GlassRange label="Refraction" value={value.refraction} min={0} max={100} step={1} onChange={(next) => onChange('refraction', next)} />
      </div>
    </details>
  );
}

export default function Studio() {
  const { customization, isDark, toggle, applyCustomization } = useTheme();
  const [draft, setDraft] = useState(() => normalizeCustomization(customization));
  const [tab, setTab] = useState('theme');
  const [family, setFamily] = useState('all');
  const [status, setStatus] = useState('');

  // Xem trước các cặp font Studio cần font thật; tải lười khi mở trang này.
  useEffect(() => {
    ensureStudioFonts();
  }, []);

  useEffect(() => {
    setDraft(normalizeCustomization(customization));
  }, [customization]);

  const mode = isDark ? 'dark' : 'light';
  const settled = useMemo(() => normalizeCustomization(customization), [customization]);
  const dirty = useMemo(() => JSON.stringify(draft) !== JSON.stringify(settled), [draft, settled]);
  const previewVars = useMemo(() => buildStudioVars(draft, mode), [draft, mode]);
  const motionVars = useMemo(() => effectVars(draft.effects), [draft.effects]);

  const draftTheme = getTheme(draft.themeId);
  const appliedTheme = getTheme(settled.themeId);
  const draftType = getTypePair(draft.typeId);
  const draftShape = getShape(draft.shapeId);
  const activeEffects = countActiveEffects(settled.effects);
  const changedComponents =
    countComponentChanges(settled.components) + (settled.material === 'liquid' ? 1 : 0);
  const statusText = dirty
    ? status.startsWith('Đã đưa bản nháp')
      ? status
      : 'Có thay đổi chưa áp dụng — bấm “Áp dụng ngay” để ghi lại.'
    : status || 'Chọn một theme rồi bấm Áp dụng. Cấu hình lưu trong trình duyệt này.';

  const visibleThemes = family === 'all' ? THEMES : THEMES.filter((theme) => theme.family === family);

  const patch = (key, value) => setDraft((current) => ({ ...current, [key]: value }));
  const pickTheme = (themeId) =>
    setDraft((current) => ({ ...current, themeId, accentOverride: null }));
  const patchEffect = (key, value) =>
    setDraft((current) => ({
      ...current,
      effects: { ...current.effects, [key]: value },
    }));
  const patchAppearance = (key, value) =>
    setDraft((current) => ({
      ...current,
      appearance: { ...current.appearance, [key]: value },
    }));
  const patchGlass = (key, field, value) =>
    setDraft((current) => ({
      ...current,
      glassComponents: {
        ...current.glassComponents,
        [key]: { ...current.glassComponents[key], [field]: value },
      },
    }));

  const resetGlass = () =>
    setDraft((current) => ({
      ...current,
      glassComponents: Object.fromEntries(
        Object.entries(DEFAULT_GLASS_COMPONENTS).map(([key, value]) => [key, { ...value }]),
      ),
    }));

  const apply = () => {
    const next = normalizeCustomization(draft);
    applyCustomization(next);
    setDraft(next);
    setStatus(`Đã áp dụng lúc ${clockLabel()}. Cấu hình được lưu trên thiết bị này.`);
  };

  const revert = () => {
    setDraft(settled);
    setStatus('Đã hoàn tác về cấu hình đang dùng.');
  };

  const resetAll = () => {
    setDraft(normalizeCustomization(DEFAULT_CUSTOMIZATION));
    setStatus('Đã đưa bản nháp về mặc định. Bấm “Áp dụng ngay” để ghi lại.');
  };

  return (
    <div className="studio-scope">
      <PageHeader
        title="Theme Studio"
        subtitle="Chọn sắc giấy, kiểu chữ và hiệu ứng. Mọi thứ chỉ đổi khi bạn bấm Áp dụng — và đổi ngay lập tức, không cần tải lại."
        meta={
          <>
            <Badge tone={dirty ? 'warn' : 'pine'}>
              {dirty ? 'Có thay đổi chưa áp dụng' : 'Đã đồng bộ'}
            </Badge>
            <span>Đang dùng · {appliedTheme.name}</span>
            <span className="hidden text-line-strong/40 sm:inline">/</span>
            <span>{THEMES.length} theme</span>
            <span className="hidden text-line-strong/40 sm:inline">/</span>
            <span className="hidden sm:inline">Lưu trên thiết bị này</span>
          </>
        }
        actions={
          <>
            <button type="button" className="btn btn-secondary" onClick={revert} disabled={!dirty}>
              <Icon name="refresh" className="h-3.5 w-3.5" />
              Hoàn tác
            </button>
            <button type="button" className="btn btn-primary" onClick={apply} disabled={!dirty}>
              <Icon name="check" className="h-3.5 w-3.5" />
              Áp dụng ngay
            </button>
          </>
        }
      />

      <div className="metric-strip mb-6" aria-label="Cấu hình đang áp dụng">
        <div className="metric">
          <p className="metric-label">Theme</p>
          <p className="metric-value !text-[22px]">{appliedTheme.name}</p>
          <p className="metric-note">
            {settled.accentOverride ? `Accent tùy chỉnh ${settled.accentOverride}` : appliedTheme.note}
          </p>
        </div>
        <div className="metric">
          <p className="metric-label">Chế độ</p>
          <p className="metric-value !text-[22px]">{isDark ? 'Tối' : 'Sáng'}</p>
          <p className="metric-note">{draftType.name} · {draftShape.name}</p>
        </div>
        <div className="metric">
          <p className="metric-label">Hiệu ứng</p>
          <p className="metric-value !text-[22px]">
            {activeEffects}
            <span className="metric-unit">tuỳ chỉnh</span>
          </p>
          <p className="metric-note">
            {getOptionLabel('bg', settled.effects.bg)} · {getOptionLabel('texture', settled.effects.texture)} ·{' '}
            {getOptionLabel('cursor', settled.effects.cursor)}
          </p>
        </div>
        <div className="metric">
          <p className="metric-label">Component</p>
          <p className="metric-value !text-[22px]">
            {changedComponents}
            <span className="metric-unit">đổi</span>
          </p>
          <p className="metric-note">Header luôn dùng Liquid Glass</p>
        </div>
      </div>

      <div className="tabbar studio-tabbar" role="tablist" aria-label="Khu vực chỉnh giao diện">
        {TABS.map((item) => (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={tab === item.id}
            onClick={() => setTab(item.id)}
            className={clsx('tab', tab === item.id && 'tab-active')}
          >
            <Icon name={item.icon} className="h-3.5 w-3.5" />
            {item.label}
            <span className="studio-count">{item.count}</span>
          </button>
        ))}
      </div>

      <div className="studio-layout">
        <div className="min-w-0">
          {tab === 'theme' ? (
            <>
              <Panel
                title="Sáng / tối & nền trang"
                note="Chế độ đồng bộ với nút sáng/tối trên header. Màu nền và độ sáng ghi đè lên giấy của bảng màu đã chọn, áp dụng cho cả bản sáng và tối."
                actions={
                  <Badge tone="neutral">
                    {draft.appearance.mode === 'system'
                      ? 'Theo hệ thống'
                      : draft.appearance.mode === 'dark'
                        ? 'Luôn tối'
                        : 'Luôn sáng'}
                  </Badge>
                }
              >
                <div
                  className="grid grid-cols-3 gap-2 rounded-full border-2 border-[#1e1d1b] bg-[#f4edd9]/60 p-1 dark:border-[#f3ecdb] dark:bg-white/[0.04]"
                  role="group"
                  aria-label="Chế độ sáng tối"
                >
                  {[
                    ['system', 'Hệ thống'],
                    ['light', 'Sáng'],
                    ['dark', 'Tối'],
                  ].map(([value, label]) => {
                    const active = draft.appearance.mode === value;
                    return (
                      <button
                        key={value}
                        type="button"
                        aria-pressed={active}
                        onClick={() => patchAppearance('mode', value)}
                        className={clsx(
                          'min-h-11 rounded-full px-3 py-2 text-[13px] font-bold transition-all',
                          active
                            ? 'bg-[#ffd84d] text-[#1e1d1b] shadow-[2px_2px_0_#1e1d1b]'
                            : 'text-[#1e1d1b]/70 hover:bg-white/70 dark:text-[#f3ecdb]/70 dark:hover:bg-white/[0.08]',
                        )}
                      >
                        {label}
                      </button>
                    );
                  })}
                </div>

                <div className="my-4 border-t-2 border-dashed border-[#1e1d1b]/20 dark:border-[#f3ecdb]/25" />

                <p className="font-mono text-[11px] font-semibold uppercase tracking-[0.08em] text-slate-500 dark:text-slate-400">
                  Màu nền giấy
                </p>
                <div className="mt-2 flex flex-wrap items-center gap-2">
                  {PAPER_SWATCHES.map((swatch) => {
                    const active = draft.appearance.background === swatch.value;
                    return (
                      <button
                        key={swatch.label}
                        type="button"
                        title={swatch.label}
                        aria-label={'Nền ' + swatch.label}
                        aria-pressed={active}
                        onClick={() => patchAppearance('background', swatch.value)}
                        className="h-9 w-9 shrink-0 rounded-full border-2 transition-transform hover:-translate-y-0.5"
                        style={{
                          background: swatch.color,
                          borderColor: '#1e1d1b',
                          boxShadow: active ? '2px 2px 0 #1e1d1b' : 'none',
                          outline: active ? '2px solid #ffd84d' : 'none',
                          outlineOffset: 2,
                        }}
                      />
                    );
                  })}
                  <input
                    type="color"
                    aria-label="Màu nền tùy chỉnh"
                    value={draft.appearance.background || '#fbf7ec'}
                    onChange={(event) => patchAppearance('background', event.target.value)}
                    className="h-9 w-14 shrink-0 cursor-pointer rounded-full border-2 border-[#1e1d1b] bg-transparent p-1 dark:border-[#f3ecdb]"
                  />
                  <span className="font-mono text-[11px] font-semibold uppercase tracking-[0.08em] text-slate-600 dark:text-slate-300">
                    {draft.appearance.background || 'Theo bảng màu'}
                  </span>
                  {draft.appearance.background && (
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      onClick={() => patchAppearance('background', null)}
                    >
                      Bỏ màu nền
                    </button>
                  )}
                </div>

                <div className="my-4 border-t-2 border-dashed border-[#1e1d1b]/20 dark:border-[#f3ecdb]/25" />

                <p className="font-mono text-[11px] font-semibold uppercase tracking-[0.08em] text-slate-500 dark:text-slate-400">
                  Độ sáng giấy
                </p>
                <div className="mt-2 flex items-center gap-3">
                  <input
                    type="range"
                    min={60}
                    max={130}
                    step={5}
                    value={draft.appearance.brightness}
                    onChange={(event) => patchAppearance('brightness', Number(event.target.value))}
                    className="h-6 min-w-0 flex-1 cursor-pointer accent-[#9a7b00]"
                    aria-label="Độ sáng giấy"
                  />
                  <span className="w-12 shrink-0 text-right font-mono text-[12px] font-semibold tabular-nums">
                    {draft.appearance.brightness}%
                  </span>
                  {draft.appearance.brightness !== 100 && (
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm shrink-0"
                      onClick={() => patchAppearance('brightness', 100)}
                    >
                      Về 100%
                    </button>
                  )}
                </div>
                <p className="mt-1 text-[12px] leading-relaxed text-slate-500 dark:text-slate-400">
                  100% là đúng giấy của bảng màu đã chọn. Kéo tối đa 130% để sáng hơn,
                  tối thiểu 60% để đậm hơn — áp cho cả nền trang lẫn mặt panel.
                </p>
              </Panel>

              <Panel
                className="mt-4"
                title="Bảng màu"
                note={`${THEMES.length} theme dựng trên cùng hệ token. Mỗi theme có đủ bản sáng và tối.`}
                actions={<Badge tone="neutral">{visibleThemes.length} theme</Badge>}
              >
                <div className="studio-chip-row mb-3">
                  {THEME_FAMILIES.map((item) => (
                    <button
                      key={item.id}
                      type="button"
                      className="studio-chip"
                      aria-pressed={family === item.id}
                      onClick={() => setFamily(item.id)}
                    >
                      {item.label}
                    </button>
                  ))}
                </div>

                <div className="theme-grid">
                  {visibleThemes.map((theme) => {
                    const active = draft.themeId === theme.id;
                    const inUse = settled.themeId === theme.id && !settled.accentOverride;
                    return (
                      <button
                        key={theme.id}
                        type="button"
                        className="theme-card"
                        data-active={active}
                        aria-pressed={active}
                        onClick={() => pickTheme(theme.id)}
                      >
                        <span className="theme-swatch" aria-hidden="true">
                          <span style={{ background: theme.accent }} />
                          <span style={{ background: theme.surfaces.light.paper }} />
                          <span style={{ background: theme.surfaces.light.surface }} />
                          <span style={{ background: theme.surfaces.dark.paper }} />
                          <span style={{ background: theme.surfaces.dark.surface }} />
                        </span>
                        <span>
                          <span className="theme-name">
                            <span className="truncate">{theme.name}</span>
                            {inUse ? (
                              <span className="shrink-0 font-mono text-[9px] font-semibold uppercase tracking-[0.08em] text-emerald-700 dark:text-emerald-300">
                                Đang dùng
                              </span>
                            ) : null}
                          </span>
                          <span className="theme-note">{theme.note}</span>
                        </span>
                      </button>
                    );
                  })}
                </div>

                <div className="mt-4 border-t-2 border-dashed border-line/30 pt-4">
                  <div className="flex flex-wrap items-end justify-between gap-3">
                    <div>
                      <p className="label !mb-1">Màu nhấn tùy chỉnh</p>
                      <p className="text-[12px] leading-relaxed text-slate-600 dark:text-slate-300">
                        Đổi accent nhưng giữ nguyên bề mặt và mực của theme.
                      </p>
                    </div>
                    <div className="flex items-center gap-2">
                      <label className="grid h-10 w-10 cursor-pointer place-items-center overflow-hidden rounded-full border-2 border-line">
                        <input
                          type="color"
                          value={draft.accentOverride || draftTheme.accent}
                          onChange={(event) => patch('accentOverride', event.target.value)}
                          className="h-12 w-12 cursor-pointer border-0 bg-transparent p-0"
                          aria-label="Chọn màu nhấn"
                        />
                      </label>
                      <span className="font-mono text-[11px] font-semibold tabular-nums text-slate-700 dark:text-slate-200">
                        {draft.accentOverride || draftTheme.accent}
                      </span>
                      {draft.accentOverride ? (
                        <button
                          type="button"
                          className="btn btn-ghost btn-sm"
                          onClick={() => patch('accentOverride', null)}
                        >
                          Bỏ
                        </button>
                      ) : null}
                    </div>
                  </div>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {THEMES.slice(0, 12).map((theme) => (
                      <button
                        key={theme.id}
                        type="button"
                        onClick={() => patch('accentOverride', theme.accent)}
                        className="h-8 w-8 rounded-full border-2 border-line transition-transform hover:-translate-y-0.5 hover:scale-105"
                        style={{ background: theme.accent }}
                        title={`Dùng accent ${theme.name}`}
                        aria-label={`Dùng accent ${theme.name}`}
                      />
                    ))}
                  </div>
                </div>
              </Panel>

              <Panel
                title="Kiểu chữ"
                note="Đổi cặp font hiển thị toàn app: tiêu đề, UI và số liệu."
                className="mt-4"
                actions={<Badge tone="neutral">{draftType.name}</Badge>}
              >
                <div className="opt-grid">
                  {TYPE_PAIRS.map((pair) => (
                    <button
                      key={pair.id}
                      type="button"
                      className="opt-tile"
                      aria-pressed={draft.typeId === pair.id}
                      onClick={() => patch('typeId', pair.id)}
                    >
                      <span className="type-sample">
                        <strong style={{ fontFamily: pair.display }}>{pair.sample}</strong>
                        <em style={{ fontFamily: pair.mono }}>72.4 kg</em>
                      </span>
                      <span>
                        <span className="opt-label">{pair.name}</span>
                        <span className="opt-note block">{pair.note}</span>
                      </span>
                    </button>
                  ))}
                </div>
              </Panel>

              <Panel
                title="Độ bo góc"
                note="Áp dụng cho nút, input, panel, tab và badge cùng lúc."
                className="mt-4"
                actions={<Badge tone="neutral">{draftShape.name}</Badge>}
              >
                <div className="opt-grid">
                  {SHAPES.map((shape) => (
                    <button
                      key={shape.id}
                      type="button"
                      className="opt-tile"
                      aria-pressed={draft.shapeId === shape.id}
                      onClick={() => patch('shapeId', shape.id)}
                    >
                      <span className="shape-sample">
                        <i style={{ borderRadius: `${shape.radius * 8}px` }} />
                      </span>
                      <span>
                        <span className="opt-label">{shape.name}</span>
                        <span className="opt-note block">{shape.note}</span>
                      </span>
                    </button>
                  ))}
                </div>
              </Panel>

              <div className="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-[16px] border-2 border-line bg-paper-2/50 px-3.5 py-3">
                <p className="text-[12px] text-slate-600 dark:text-slate-300">
                  Bản nháp hiện tại: {draftTheme.name} · {draftType.name} · {draftShape.name}
                </p>
                <button type="button" className="btn btn-secondary btn-sm" onClick={resetAll}>
                  Về mặc định
                </button>
              </div>
            </>
          ) : null}

          {tab === 'effects' ? (
            <>
              {EFFECT_GROUPS.map((group) => (
                <Panel
                  key={group.key}
                  title={group.label}
                  note={group.note}
                  className={group.key === 'transition' ? '' : 'mt-4'}
                  actions={
                    <Badge tone="neutral">{getOptionLabel(group.key, draft.effects[group.key])}</Badge>
                  }
                >
                  {group.key === 'motion' ? (
                    <MotionDemo motion={draft.effects.motion} vars={motionVars} />
                  ) : null}
                  {group.key === 'transition' ? (
                    <TransitionDemo transition={draft.effects.transition} vars={motionVars} />
                  ) : null}
                  <div className={clsx('opt-grid', group.key === 'bg' && 'cols-3')}>
                    {group.options.map((option) => (
                      <button
                        key={option.value}
                        type="button"
                        className="opt-tile"
                        aria-pressed={draft.effects[group.key] === option.value}
                        onClick={() => patchEffect(group.key, option.value)}
                      >
                        <OptionGlyph group={group.key} value={option.value} />
                        <span>
                          <span className="opt-label">{option.label}</span>
                          <span className="opt-note block">{option.note}</span>
                        </span>
                      </button>
                    ))}
                  </div>
                </Panel>
              ))}

              <div className="mt-4 rounded-[16px] border-2 border-line bg-paper-2/50 px-3.5 py-3 text-[12px] leading-relaxed text-slate-600 dark:text-slate-300">
                Hiệu ứng nền, texture và con trỏ chỉ là lớp trang trí — không chặn thao tác. Nếu hệ
                điều hành bật <span className="font-mono text-[11px]">prefers-reduced-motion</span>,
                chuyển động tự giảm về gần như đứng yên.
              </div>
            </>
          ) : null}

          {tab === 'components' ? (
            <>
              <Panel
                title="Kiểu component"
                note="Header luôn dùng Liquid Glass. Lớp này chỉ áp thêm material cho bottom nav, drawer và modal khi bật."
                actions={<Badge tone={draft.material === 'liquid' ? 'pine' : 'neutral'}>
                  {draft.material === 'liquid' ? 'Liquid Glass' : 'Thường'}
                </Badge>}
              >
                <div className="grid grid-cols-2 gap-1.5 rounded-full border-2 border-line bg-paper-2 p-1.5">
                  {[
                    ['standard', 'Component thường'],
                    ['liquid', 'Liquid Glass'],
                  ].map(([value, label]) => (
                    <button
                      key={value}
                      type="button"
                      onClick={() => patch('material', value)}
                      aria-pressed={draft.material === value}
                      className={clsx(
                        'rounded-full border-2 px-3 py-1.5 text-[12px] font-bold transition',
                        draft.material === value
                          ? 'border-line bg-[#ffd84d] text-[#1e1d1b] shadow-[2px_2px_0_var(--studio-shadow)]'
                          : 'border-transparent text-slate-600 hover:bg-surface hover:text-slate-900 dark:text-slate-300 dark:hover:text-white',
                      )}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                {draft.material === 'liquid' ? (
                  <div className="mt-4">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <p className="max-w-[46ch] text-[12px] leading-relaxed text-slate-600 dark:text-slate-300">
                        <strong className="text-slate-900 dark:text-slate-100">Độ đậm</strong> là
                        cường độ tint; <strong className="text-slate-900 dark:text-slate-100">Độ trong</strong>{' '}
                        điều khiển blur/lens. Mỗi nhóm có bezel/refraction riêng.
                      </p>
                      <button type="button" className="btn btn-ghost btn-sm" onClick={resetGlass}>
                        Về mặc định
                      </button>
                    </div>
                    <div className="mt-3 space-y-2.5">
                      {GLASS_COMPONENT_DEFS.map((definition) => (
                        <GlassComponentRow
                          key={definition.key}
                          definition={definition}
                          value={draft.glassComponents[definition.key]}
                          onChange={(field, value) =>
                            patchGlass(definition.key, field, value)
                          }
                        />
                      ))}
                    </div>
                  </div>
                ) : (
                  <p className="mt-3 text-[12px] leading-relaxed text-slate-600 dark:text-slate-300">
                    Đang tắt material cho chrome phụ. Bật <strong className="text-slate-900 dark:text-slate-100">Liquid Glass</strong>{' '}
                    để bottom nav, drawer và modal dùng chung ngôn ngữ kính với header.
                  </p>
                )}
              </Panel>

              <Panel
                title="Liquid Glass preview"
                note="4 variant trên nền ảnh. Cấu hình clarity/opacity/shape áp dụng sau khi bấm Áp dụng."
                className="mt-4"
                actions={
                  <Link to="/glass-lab" className="btn btn-secondary btn-sm">
                    <Icon name="sparkles" className="h-3.5 w-3.5" />
                    Mở Lab
                  </Link>
                }
              >
                <div className="relative overflow-hidden rounded-[16px] border-2 border-line text-white">
                  <div
                    aria-hidden="true"
                    className="absolute inset-0 bg-[url('/curriculum/images/anat-2-1-chest.png')] bg-cover bg-center"
                  />
                  <div
                    aria-hidden="true"
                    className="absolute inset-0 bg-[linear-gradient(105deg,rgba(6,24,19,0.86),rgba(10,32,24,0.32)_48%,rgba(80,48,10,0.58))]"
                  />
                  <div className="relative flex flex-wrap items-stretch gap-2.5 p-3.5">
                    {GLASS_SAMPLES.map((sample) => (
                      <Glass
                        key={sample.variant}
                        as="div"
                        variant={sample.variant}
                        optics={SMALL_GLASS_OPTICS}
                        className="min-w-[132px] flex-1 rounded-[14px] px-3 py-2.5"
                      >
                        <p className="font-mono text-[11px] uppercase tracking-[0.14em] opacity-70">
                          {sample.label}
                        </p>
                        <p className="mt-1 text-[12px] font-semibold">{sample.note}</p>
                      </Glass>
                    ))}
                  </div>
                </div>
              </Panel>
            </>
          ) : null}
        </div>

        <div className="studio-preview min-w-0">
          <Panel
            title="Xem trước trực tiếp"
            note={dirty ? 'Bản nháp — chưa áp dụng lên trang.' : 'Đang khớp với cấu hình áp dụng.'}
            actions={
              <button type="button" className="btn btn-secondary btn-sm" onClick={toggle}>
                <Icon name={isDark ? 'sun' : 'moon'} className="h-3.5 w-3.5" />
                {isDark ? 'Xem bản sáng' : 'Xem bản tối'}
              </button>
            }
          >
            <ThemeStage vars={previewVars} config={draft} isDark={isDark} />

            <div className="studio-summary">
              <Badge tone="pine">{draftTheme.name}</Badge>
              <Badge tone="neutral">{draftType.name}</Badge>
              <Badge tone="neutral">{draftShape.name}</Badge>
              <Badge tone="neutral">{countActiveEffects(draft.effects)} hiệu ứng</Badge>
              <Badge tone="neutral">
                {countComponentChanges(draft.components) + (draft.material === 'liquid' ? 1 : 0)}{' '}
                component đổi
              </Badge>
              {draft.material === 'liquid' ? <Badge tone="pine">Liquid Glass</Badge> : null}
            </div>

            <button
              type="button"
              className="btn btn-primary mt-4 w-full"
              onClick={apply}
              disabled={!dirty}
            >
              <Icon name="check" className="h-4 w-4" />
              Áp dụng ngay
            </button>

            <div className="mt-2 grid grid-cols-2 gap-2">
              <button type="button" className="btn btn-secondary" onClick={revert} disabled={!dirty}>
                <Icon name="refresh" className="h-3.5 w-3.5" />
                Hoàn tác
              </button>
              <button type="button" className="btn btn-ghost" onClick={resetAll}>
                Mặc định
              </button>
            </div>

            <p
              className="studio-status"
              data-state={dirty ? 'dirty' : status ? 'clean' : 'idle'}
              role="status"
              aria-live="polite"
            >
              {statusText}
            </p>
          </Panel>
        </div>
      </div>
    </div>
  );
}

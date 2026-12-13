import { useEffect, useRef, useState } from 'react';
import { PageHeader } from '../components/ui.jsx';
import Glass from '../glass/Glass.jsx';
import {
  clearGlassTrial,
  getGlassTrial,
  resetGlassTrial,
  setGlassTrial,
} from '../glass/trial.js';

const CONTROLS = [
  { key: 'bezel', label: 'Bezel', min: 0, max: 48, step: 1, suffix: 'px' },
  { key: 'refraction', label: 'Refraction', min: 0, max: 90, step: 1, suffix: 'px' },
  { key: 'dispersion', label: 'Dispersion', min: 0, max: 0.4, step: 0.01 },
  { key: 'specular', label: 'Specular', min: 0, max: 1, step: 0.01 },
  { key: 'lightAngle', label: 'Light angle', min: -180, max: 180, step: 1, suffix: '°' },
  { key: 'ior', label: 'IOR', min: 1, max: 2.2, step: 0.01 },
  { key: 'clarity', label: 'Clarity', min: 0, max: 1, step: 0.01 },
];

function RangeControl({ item, value, onChange }) {
  return (
    <label className="block">
      <span className="flex items-baseline justify-between gap-2">
        <span className="text-[12px] font-medium text-slate-700 dark:text-slate-200">
          {item.label}
        </span>
        <span className="font-mono text-[11px] text-slate-500 dark:text-slate-400">
          {Number(value).toFixed(item.step < 1 ? 2 : 0)}
          {item.suffix || ''}
        </span>
      </span>
      <input
        type="range"
        min={item.min}
        max={item.max}
        step={item.step}
        value={value}
        onChange={(event) => onChange(item.key, Number(event.target.value))}
        className="mt-1 w-full accent-pine-600 dark:accent-pine-400"
      />
    </label>
  );
}

export default function GlassLab() {
  const initial = getGlassTrial();
  const [params, setParams] = useState({
    bezel: initial.bezel,
    refraction: initial.refraction,
    dispersion: initial.dispersion,
    specular: initial.specular,
    lightAngle: initial.lightAngle,
    profile: initial.profile,
    ior: initial.ior,
    clarity: initial.clarity,
    forceFrost: initial.forceFrost,
  });
  const [copied, setCopied] = useState(false);
  const copyTimer = useRef(0);

  useEffect(() => {
    setGlassTrial(params);
    return () => {
      clearTimeout(copyTimer.current);
      clearGlassTrial();
    };
    // Chỉ kích hoạt trial khi vào lab; các thay đổi sau đi qua updateParams.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function update(key, value) {
    setParams((current) => {
      const next = { ...current, [key]: value };
      setGlassTrial(next);
      return next;
    });
  }

  function reset() {
    const next = resetGlassTrial();
    setParams({
      bezel: next.bezel,
      refraction: next.refraction,
      dispersion: next.dispersion,
      specular: next.specular,
      lightAngle: next.lightAngle,
      profile: next.profile,
      ior: next.ior,
      clarity: next.clarity,
      forceFrost: next.forceFrost,
    });
    setCopied(false);
  }

  async function copyValues() {
    const text = JSON.stringify(params, null, 2);
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      clearTimeout(copyTimer.current);
      copyTimer.current = setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Liquid Glass Lab"
        subtitle="Kéo slider để thử vật liệu trên nền ảnh, chữ và gradient đang chuyển động. Mọi surface trong app theo trial này ngay lập tức; đóng trang là trả về mặc định."
        meta={
          <>
            <span>Session-only trial</span>
            <span className="text-slate-300 dark:text-slate-600">/</span>
            <span>{params.forceFrost ? 'Frosted override' : 'Theo mode hiện tại'}</span>
          </>
        }
        actions={
          <>
            <button type="button" className="btn-secondary" onClick={reset}>
              Đặt lại
            </button>
            <button type="button" className="btn-primary" onClick={copyValues}>
              {copied ? 'Đã copy' : 'Copy values'}
            </button>
          </>
        }
      />

      <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_300px]">
        <section
          aria-label="Khu thử vật liệu"
          className="relative h-[440px] overflow-hidden rounded-lg border border-line bg-slate-900 sm:h-[560px] dark:border-white/10"
        >
          <div aria-hidden="true" className="absolute inset-0">
            <div className="lg-lab-bg absolute -inset-[12%] bg-[url('/curriculum/images/anat-2-2-back.png')] bg-cover bg-center" />
            <div className="lg-lab-aurora absolute -left-[15%] top-[8%] h-[70%] w-[65%] rounded-full bg-[radial-gradient(circle_at_center,rgba(54,211,153,0.7),rgba(14,107,82,0.16)_48%,transparent_72%)]" />
            <div className="lg-lab-aurora absolute -right-[10%] bottom-[-12%] h-[80%] w-[70%] rounded-full bg-[radial-gradient(circle_at_center,rgba(251,191,36,0.55),rgba(184,67,44,0.16)_50%,transparent_74%)] [animation-delay:-7s]" />
            <div className="absolute inset-0 bg-[linear-gradient(180deg,rgba(8,15,13,0.1),rgba(8,15,13,0.62))]" />
            <div className="absolute inset-0 flex select-none flex-col justify-between overflow-hidden p-6 font-display text-[clamp(36px,7vw,84px)] font-semibold leading-[0.88] text-white/[0.13]">
              <span>BEND THE / LIGHT</span>
              <span className="self-end text-right">SEE THROUGH / THE RIM</span>
            </div>
            <div className="absolute inset-x-0 top-[42%] -rotate-6 whitespace-nowrap font-mono text-[11px] uppercase tracking-[0.32em] text-white/30">
              refraction · specular · frost · solid · refraction · specular · frost · solid ·
            </div>
          </div>

          <div className="absolute left-5 top-5 right-5 flex flex-wrap items-start justify-between gap-3">
            <Glass
              as="div"
              variant="regular"
              optics={{ bezel: 18, refraction: 26, dispersion: 0, specular: 0.6 }}
              className="max-w-[290px] rounded-xl p-4 text-white"
            >
              <p className="font-mono text-[11px] uppercase tracking-[0.18em] text-white/70">
                floating toolbar
              </p>
              <p className="mt-1 font-display text-xl font-semibold">Liquid Glass</p>
              <p className="mt-2 text-[12px] leading-relaxed text-white/80">
                Mép cong bẻ ánh sáng từ phía sau; highlight chạy theo hướng đèn.
              </p>
            </Glass>

            <Glass
              as="div"
              variant="clear"
              optics={{ bezel: 12, refraction: 16, dispersion: 0, specular: 0.7 }}
              className="grid h-11 w-11 place-items-center rounded-full text-[18px] text-white"
              aria-hidden="true"
            >
              +
            </Glass>
          </div>

          <Glass
            as="div"
            variant="panel"
            optics={{ bezel: 24, refraction: 42, dispersion: 0, specular: 0.5 }}
            className="absolute bottom-24 left-5 right-5 rounded-xl p-4 text-white md:bottom-5 md:right-auto md:w-[min(460px,calc(100%-2.5rem))]"
          >
            <div className="flex items-start justify-between gap-4">
              <div>
                <p className="font-mono text-[11px] uppercase tracking-[0.16em] text-white/60">
                  panel · content over glass
                </p>
                <p className="mt-1 font-display text-lg font-semibold">
                  Nội dung chảy bên dưới
                </p>
              </div>
              <span className="rounded-full border border-white/25 px-2 py-0.5 font-mono text-[11px] text-white/75">
                {params.profile}
              </span>
            </div>
            <p className="mt-2 text-[12px] leading-relaxed text-white/75">
              Giữ blur thấp ở clarity cao: độ dễ đọc đến từ tint và viền sáng, không phải
              từ việc tăng blur. Đây là panel giả lập menu/sheet.
            </p>
          </Glass>

          <Glass
            as="button"
            type="button"
            variant="tinted"
            optics={{ bezel: 10, refraction: 14, dispersion: 0, specular: 0.65 }}
            className="absolute bottom-5 right-5 rounded-lg px-4 py-2.5 text-[12px] font-semibold text-white shadow-lg"
          >
            Primary action
          </Glass>
        </section>

        <aside className="panel order-first h-fit p-4 xl:order-none">
          <div className="flex items-center justify-between gap-3">
            <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Trial optics</h2>
            <span className="font-mono text-[11px] uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400">
              live
            </span>
          </div>
          <div className="mt-3 space-y-3">
            {CONTROLS.map((item) => (
              <RangeControl
                key={item.key}
                item={item}
                value={params[item.key]}
                onChange={update}
              />
            ))}
          </div>

          <label className="mt-4 flex items-center justify-between gap-3 border-t border-line pt-3 text-[12px] font-medium text-slate-700 dark:border-white/[0.08] dark:text-slate-200">
            <span>
              Fixed frost override
              <span className="mt-0.5 block text-[11px] font-normal text-slate-500 dark:text-slate-400">
                Tắt lens để so sánh fallback.
              </span>
            </span>
            <input
              type="checkbox"
              checked={params.forceFrost}
              onChange={(event) => update('forceFrost', event.target.checked)}
              className="h-4 w-4"
            />
          </label>

          <label className="mt-3 block">
            <span className="text-[12px] font-medium text-slate-700 dark:text-slate-200">
              Profile
            </span>
            <select
              className="select mt-1"
              value={params.profile}
              onChange={(event) => update('profile', event.target.value)}
            >
              <option value="squircle">Squircle</option>
              <option value="circle">Circle</option>
            </select>
          </label>

          <p className="mt-4 text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">
            Copy JSON rồi hard-code vào <code>DEFAULT_GLASS_OPTICS</code> hoặc optics của
            từng surface. Slider không lưu vào localStorage.
          </p>
        </aside>
      </div>
    </div>
  );
}

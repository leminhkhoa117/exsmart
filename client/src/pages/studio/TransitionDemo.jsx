import { useState } from 'react';
import { Icon } from '../../components/ui.jsx';
import { EFFECT_GROUPS } from '../../theme/presets.js';
import { TRANSITIONS } from '../../theme/variants.js';

/**
 * Xem trước kiểu chuyển trang đang chọn trong Studio: khung mẫu chạy đúng
 * keyframes + nhịp của preset (qua vars từ effectVars và data-ts-transition
 * trên wrapper, giống hệt cách Layout áp cho trang thật). Đổi lựa chọn
 * hoặc bấm Chạy lại để phát lại; tôn trọng prefers-reduced-motion.
 */
export default function TransitionDemo({ transition, vars }) {
  const [run, setRun] = useState(0);
  const reduced =
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  const preset = TRANSITIONS[transition] || TRANSITIONS.settle;
  const option = EFFECT_GROUPS.find((group) => group.key === 'transition')?.options.find(
    (item) => item.value === transition,
  );
  const label = option?.label || transition;
  const nhip = preset.duration || 'theo nhịp Chuyển động';

  return (
    <div className="transition-demo" style={vars} data-ts-transition={transition}>
      <div className="transition-demo-head">
        <div className="min-w-0">
          <p className="transition-demo-kicker">Xem trước chuyển trang</p>
          <p className="transition-demo-meta">
            {label} · {nhip}
          </p>
        </div>
        <button
          type="button"
          className="btn btn-ghost btn-sm shrink-0"
          onClick={() => setRun((current) => current + 1)}
          disabled={transition === 'none'}
        >
          <Icon name="refresh" className="h-3.5 w-3.5" />
          Chạy lại
        </button>
      </div>

      <div className="transition-demo-stage">
        <div key={transition + '-' + run} className="animate-fade-up transition-demo-card" aria-hidden="true">
          <div className="transition-demo-bar transition-demo-bar--title" />
          <div className="transition-demo-bar" />
          <div className="transition-demo-bar transition-demo-bar--short" />
        </div>
      </div>

      <p className="transition-demo-note" role="status" aria-live="polite">
        {transition === 'none'
          ? 'Không hiệu ứng: trang hiện ngay khi đổi mục.'
          : reduced
            ? 'Hệ điều hành đang bật giảm chuyển động, nên bản xem trước đứng yên.'
            : 'Khung mẫu chạy đúng keyframes của lựa chọn này. Áp dụng rồi đổi mục để xem trên trang thật.'}
      </p>
    </div>
  );
}

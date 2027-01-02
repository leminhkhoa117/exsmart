import { useEffect, useId, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../components/ui.jsx';

export default function ExerciseDialog({ title, children, onClose, busy }) {
  const ref = useRef(null);
  const heading = useId();
  useEffect(() => {
    const dialog = ref.current;
    dialog.showModal();
    return () => dialog.close();
  }, []);

  return createPortal(
    <dialog
      ref={ref}
      aria-labelledby={heading}
      className="m-auto max-h-[90dvh] w-[min(30rem,94vw)] overflow-y-auto rounded-xl border border-line bg-surface p-5 text-sm text-slate-900 shadow-overlay backdrop:bg-slate-950/70 dark:text-slate-100"
      onKeyDown={(event) => event.stopPropagation()}
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
    >
      <div className="mb-4 flex items-start justify-between gap-3">
        <h2 id={heading} className="font-display text-xl font-semibold">
          {title}
        </h2>
        <button
          type="button"
          className="btn-ghost !p-2"
          disabled={busy}
          onClick={onClose}
          aria-label="Đóng"
        >
          <Icon name="close" className="h-4 w-4" />
        </button>
      </div>
      {children}
    </dialog>,
    document.body,
  );
}

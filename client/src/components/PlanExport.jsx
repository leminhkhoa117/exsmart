import { useState } from 'react';
import { planCsv, planReport } from '../lib/planExport.js';
import { printPlan } from '../lib/printPlan.js';

function download(report) {
  const link = document.createElement('a');
  link.download = `${report.filename}.csv`;
  link.href = URL.createObjectURL(new Blob([planCsv(report)], { type: 'text/csv;charset=utf-8' }));
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(link.href), 30000);
}

export default function PlanExport({ kind, plan }) {
  const [error, setError] = useState('');
  if (!kind || !plan) return null;
  function run(action) {
    setError('');
    try {
      action(planReport(kind, plan));
    } catch {
      setError(
        action === printPlan
          ? 'Không mở được bản in. Hãy cho phép cửa sổ bật lên và thử lại.'
          : 'Không tải được tệp CSV. Vui lòng thử lại.',
      );
    }
  }
  return (
    <div
      role="group"
      aria-label={`Xuất ${plan.name}`}
      className="flex flex-wrap items-center gap-1.5"
    >
      <button type="button" className="btn-secondary btn-sm" onClick={() => run(download)}>
        Tải CSV
      </button>
      <button type="button" className="btn-secondary btn-sm" onClick={() => run(printPlan)}>
        In / Lưu PDF
      </button>
      {error && (
        <p role="alert" className="basis-full text-xs text-vermilion-600 dark:text-vermilion-300">
          {error}
        </p>
      )}
    </div>
  );
}

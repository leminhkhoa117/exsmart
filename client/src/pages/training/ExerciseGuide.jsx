import { useState } from 'react';
import { Link } from 'react-router-dom';
import { exerciseUrl } from '../muscles/studioRoute.js';
import AddToProgramButton from './AddToProgramButton.jsx';
import ExerciseDialog from './ExerciseDialog.jsx';
import { exerciseGuides } from './exerciseGuides.js';

export default function ExerciseGuide({ exercise, roles, newTab = false }) {
  const [open, setOpen] = useState(false);
  const label = `Xem cách tập: ${exercise.nameVi}`;
  if (roles?.aptId) {
    return (
      <Link
        className="btn-ghost btn-sm"
        to={exerciseUrl(roles.aptId)}
        target={newTab ? '_blank' : undefined}
        rel={newTab ? 'noopener noreferrer' : undefined}
        aria-label={newTab ? `${label} (mở tab mới)` : label}
      >
        Xem cách tập
      </Link>
    );
  }
  const steps =
    exerciseGuides[exercise.slug] || (exercise.instructions ? [exercise.instructions] : []);
  return (
    <>
      <button
        type="button"
        className="btn-ghost btn-sm"
        aria-label={label}
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        Xem cách tập
      </button>
      {open && (
        <ExerciseDialog title={exercise.nameVi} onClose={() => setOpen(false)}>
          <p className="mb-3 text-slate-500 dark:text-slate-400">{exercise.nameEn}</p>
          {steps?.length ? (
            <ol className="mb-5 list-decimal space-y-3 pl-5 leading-relaxed marker:font-semibold">
              {steps.map((step, index) => (
                <li key={index}>{step}</li>
              ))}
            </ol>
          ) : (
            <p className="mb-4">Chưa có hướng dẫn cho bài này.</p>
          )}
          <AddToProgramButton exercise={exercise} />
        </ExerciseDialog>
      )}
    </>
  );
}

import { useRef, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { MUSCLE_LABELS_VI } from '@shared/training/planner.js';
import { getProgram, listExercises, listPrograms, updateProgram } from '../../api/training.js';
import { getErrorMessage } from '../../api/client.js';
import { loadSeedRoles } from '../muscles/movementData.js';
import { appendExercise, containsExercise, programExercise } from './programExercise.js';
import ExerciseDialog from './ExerciseDialog.jsx';

const fields = [
  ['sets', 'Số hiệp', 3, 1, 20],
  ['min', 'Lần tối thiểu', 8, 1, 100],
  ['max', 'Lần tối đa', 12, 1, 100],
  ['targetRir', 'RIR (lần dự trữ)', 2, 0, 5],
  ['restSec', 'Nghỉ (giây)', 120, 0, 900],
];

function message(error) {
  return error?.isAxiosError ? getErrorMessage(error) : error.message;
}

function AddDialog({ item, exercise, onClose }) {
  const client = useQueryClient();
  const [selected, setSelected] = useState('');
  const [index, setIndex] = useState(0);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState('');
  const [busy, setBusy] = useState(false);
  const lock = useRef(false);
  const list = useQuery({
    queryKey: ['programs'],
    queryFn: listPrograms,
    refetchOnWindowFocus: false,
  });
  const programs = list.data?.programs || [];
  const id = selected || (programs.find((p) => p.status === 'active') || programs[0])?._id;
  const detail = useQuery({
    queryKey: ['program', id],
    queryFn: () => getProgram(id),
    enabled: Boolean(id),
    refetchOnWindowFocus: false,
  });
  const seeds = useQuery({
    queryKey: ['exercises'],
    queryFn: () => listExercises(),
    enabled: Boolean(item),
  });
  const roles = useQuery({
    queryKey: ['anatomy', 'exercise-seed-roles'],
    queryFn: loadSeedRoles,
    enabled: Boolean(item),
    staleTime: Infinity,
  });
  const failed = [list, detail, ...(item ? [seeds, roles] : [])].find((query) => query.isError);
  const program = detail.data?.program;
  const days = program?.days || [];
  const entry =
    exercise || (roles.data && seeds.data)
      ? programExercise({ item, exercise, exercises: seeds.data?.exercises, roles: roles.data })
      : null;
  const duplicate = entry && days[index] && containsExercise(days[index], entry);

  async function submit(event) {
    event.preventDefault();
    event.stopPropagation();
    if (lock.current || duplicate || !days[index] || !entry) return;
    const data = new FormData(event.currentTarget);
    const number = (key) => Number(data.get(key));
    lock.current = true;
    setBusy(true);
    setError('');
    try {
      const payload = appendExercise(days, index, {
        ...entry,
        sets: number('sets'),
        repRange: { min: number('min'), max: number('max') },
        targetRir: number('targetRir'),
        restSec: number('restSec'),
      });
      // PATCH replaces the entire days array. Don't overwrite edits made while this dialog was open.
      const latest = await getProgram(id);
      if (JSON.stringify(latest.program.days) !== JSON.stringify(days)) {
        client.setQueryData(['program', id], latest);
        setIndex(0);
        throw new Error('Giáo án đã thay đổi. Vui lòng kiểm tra lại buổi tập.');
      }
      await updateProgram(id, payload);
      setSuccess(`Đã thêm ${entry.name} vào ${program.name} · ${days[index].name}.`);
      for (const queryKey of [['programs'], ['program', id], ['suggestions', id]]) {
        client.invalidateQueries({ queryKey });
      }
    } catch (err) {
      setError(message(err));
      lock.current = false;
    } finally {
      setBusy(false);
    }
  }

  return (
    <ExerciseDialog title="Thêm vào giáo án" onClose={onClose} busy={busy}>
      {success ? (
        <>
          <p role="status">{success}</p>
          <button type="button" className="btn-primary mt-4" onClick={onClose}>
            Xong
          </button>
        </>
      ) : list.isLoading ? (
        <p role="status">Đang tải giáo án…</p>
      ) : !list.isError && !programs.length ? (
        <>
          <p>Bạn chưa có giáo án.</p>
          <Link
            className="btn-primary mt-4"
            to="/training"
            target="_blank"
            rel="noopener noreferrer"
          >
            Tạo giáo án trong tab mới
          </Link>
          <button type="button" className="btn-ghost" onClick={() => list.refetch()}>
            Tải lại
          </button>
        </>
      ) : (
        <form onSubmit={submit} onChange={() => setError('')}>
          <fieldset disabled={busy} className="min-w-0 space-y-4">
            <p className="font-semibold">
              {entry?.name || item?.ten}{' '}
              {entry && `· ${MUSCLE_LABELS_VI[entry.muscleGroup] || entry.muscleGroup}`}
            </p>
            {programs.length > 0 && (
              <label className="block">
                Giáo án
                <select
                  className="select mt-1"
                  value={id}
                  onChange={(event) => {
                    setSelected(event.target.value);
                    setIndex(0);
                  }}
                >
                  {programs.map((p) => (
                    <option key={p._id} value={p._id}>
                      {p.name} · {p.status === 'active' ? 'Đang dùng' : 'Lưu trữ'}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {failed ? (
              <div role="alert">
                {message(failed.error)}
                <button type="button" className="btn-ghost" onClick={() => failed.refetch()}>
                  Thử lại
                </button>
              </div>
            ) : !program || !entry ? (
              <p role="status">Đang tải…</p>
            ) : !days.length ? (
              <p>Giáo án này chưa có buổi tập.</p>
            ) : (
              <>
                <label className="block">
                  Buổi tập
                  <select
                    className="select mt-1"
                    value={index}
                    onChange={(event) => setIndex(Number(event.target.value))}
                  >
                    {days.map((day, i) => (
                      <option key={i} value={i}>
                        {i + 1}. {day.name}
                      </option>
                    ))}
                  </select>
                </label>
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                  {fields.map(([name, label, value, min, max]) => (
                    <label key={name}>
                      {label}
                      <input
                        className="input mt-1"
                        type="number"
                        name={name}
                        min={min}
                        max={max}
                        step={name === 'targetRir' ? 0.5 : 1}
                        required
                        defaultValue={value}
                      />
                    </label>
                  ))}
                </div>
                {duplicate && (
                  <p role="status">Bài này đã có trong buổi tập. Hãy chọn buổi khác.</p>
                )}
                {error && (
                  <p role="alert" className="text-red-700 dark:text-red-300">
                    {error}
                  </p>
                )}
                <button
                  className="btn-primary w-full"
                  type="submit"
                  disabled={duplicate || busy || !days[index]}
                >
                  {busy ? 'Đang lưu…' : 'Thêm vào buổi tập'}
                </button>
              </>
            )}
          </fieldset>
        </form>
      )}
    </ExerciseDialog>
  );
}

export default function AddToProgramButton({ item, exercise }) {
  const [open, setOpen] = useState(false);
  if (!item && !exercise) return null;
  return (
    <>
      <button
        type="button"
        className="btn-primary btn-sm"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        Thêm vào giáo án
      </button>
      {open && <AddDialog item={item} exercise={exercise} onClose={() => setOpen(false)} />}
    </>
  );
}

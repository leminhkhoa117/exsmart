import { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  CartesianGrid,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import { Alert, Card, EmptyState, Field, Icon, InfoTip, PageHeader, Spinner } from '../../components/ui.jsx';
import {
  createWorkout,
  getProgram,
  getProgression,
  getSuggestions,
  listPrograms,
  listWorkouts,
} from '../../api/training.js';
import { getErrorMessage } from '../../api/client.js';
import { fetchSummary } from '../../api/metrics.js';
import { useAuth } from '../../hooks/useAuth.jsx';
import { formatDateKey, todayKey } from '../../lib/date.js';
import { formatNumber } from '../../lib/format.js';
import { MUSCLE_LABELS_VI } from '@shared/training/planner.js';
import { MUSCLE_GROUP_TO_SLUG } from '@shared/learning/contexts.js';
import ContextLessonCard from '../../learning/ContextLessonCard.jsx';
import {
  CARDIO_ACTIVITIES,
  CARDIO_BY_KEY,
  CARDIO_INTENSITY_LABELS,
  estimateCardioCalories,
} from '@shared/training/cardio.js';

const SUGGESTION_TONE = {
  increase: 'success',
  add_reps: 'info',
  no_data: 'info',
};

function ExerciseLogger({ item, rows, onChange, onAdd, onRemove }) {
  const suggestion = item.suggestion;
  const tone = SUGGESTION_TONE[suggestion.action] || 'info';
  return (
    <Card>
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <h3 className="text-sm font-bold text-slate-900 dark:text-white">{item.name}</h3>
          <p className="text-xs text-slate-500 dark:text-slate-400">
            {MUSCLE_LABELS_VI[item.muscleGroup] || item.muscleGroup} · {item.sets} ×{' '}
            {item.repRange.min}-{item.repRange.max} · RIR {item.targetRir}
          </p>
        </div>
        <span className="badge bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400">
          {item.lastDate ? `Buổi trước ${formatDateKey(item.lastDate)}` : 'Chưa có dữ liệu'}
        </span>
      </div>

      <Alert tone={tone} className="mt-3 !py-2">
        {suggestion.message}
      </Alert>

      {item.lastSets?.length ? (
        <p className="mt-2 text-[11px] text-slate-500 dark:text-slate-400">
          Buổi trước:{' '}
          {item.lastSets
            .map(
              (s) =>
                `${formatNumber(s.weightKg, 1)}kg × ${s.reps}${
                  s.rir !== undefined && s.rir !== null ? ` @RIR${s.rir}` : ''
                }`,
            )
            .join(' · ')}
        </p>
      ) : null}

      {(item.equipment || []).includes('bodyweight') && (
        <p className="mt-1 text-[11px] text-slate-500 dark:text-slate-400">
          Bài bodyweight: có thể để tạ trống hoặc 0, hệ thống vẫn tính set và rep.
        </p>
      )}

      <div className="mt-3 space-y-1.5">
        <div className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,0.8fr)_auto] gap-2 px-1 text-[11px] font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
          <span>Tạ (kg)</span>
          <span>Rep</span>
          <span>RIR</span>
          <span />
        </div>
        {rows.map((row, index) => (
          <div key={index} className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,0.8fr)_auto] items-center gap-2">
            <input
              className="input !py-1.5 text-sm"
              type="number"
              step="0.5"
              min="0"
              placeholder={(item.equipment || []).includes('bodyweight') ? '0' : '40'}
              value={row.weightKg}
              onChange={(e) => onChange(index, 'weightKg', e.target.value)}
            />
            <input
              className="input !py-1.5 text-sm"
              type="number"
              step="1"
              min="0"
              placeholder={String(item.repRange.min)}
              value={row.reps}
              onChange={(e) => onChange(index, 'reps', e.target.value)}
            />
            <input
              className="input !py-1.5 text-sm"
              type="number"
              step="1"
              min="0"
              max="10"
              placeholder={String(item.targetRir)}
              value={row.rir}
              onChange={(e) => onChange(index, 'rir', e.target.value)}
            />
            <button
              type="button"
              onClick={() => onRemove(index)}
              className="rounded-lg p-1.5 text-slate-500 dark:text-slate-400 transition hover:bg-rose-50 hover:text-rose-500 dark:hover:bg-rose-950/40"
              aria-label="Xóa set"
            >
              <Icon name="close" className="h-4 w-4" />
            </button>
          </div>
        ))}
      </div>

      <button
        type="button"
        onClick={onAdd}
        className="mt-2 inline-flex items-center gap-1 text-xs font-semibold text-brand-600 hover:underline dark:text-brand-400"
      >
        <Icon name="plus" className="h-3.5 w-3.5" />
        Thêm set
      </button>
    </Card>
  );
}

const isBodyweightMeta = (meta) => (meta?.equipment || []).includes('bodyweight');
const isValidSetRow = (row, meta) =>
  Number(row.reps) > 0 && (isBodyweightMeta(meta) || Number(row.weightKg) > 0);

export default function WorkoutPage() {
  const queryClient = useQueryClient();
  const { user } = useAuth();
  const [programId, setProgramId] = useState('');
  const [dayName, setDayName] = useState('');
  const [date, setDate] = useState(todayKey());
  const [durationMin, setDurationMin] = useState('60');
  const [mode, setMode] = useState('strength');
  const [cardio, setCardio] = useState({
    activity: 'running',
    durationMin: '30',
    distanceKm: '',
    intensity: 'moderate',
    caloriesBurned: '',
    notes: '',
  });
  const [logs, setLogs] = useState({});
  const [notice, setNotice] = useState(null);
  const [error, setError] = useState(null);
  const [result, setResult] = useState(null);
  const [selectedExercise, setSelectedExercise] = useState('');

  const programsQuery = useQuery({ queryKey: ['programs'], queryFn: listPrograms });
  const programs = useMemo(() => programsQuery.data?.programs || [], [programsQuery.data]);

  useEffect(() => {
    if (!programId && programs.length) {
      const active = programs.find((p) => p.status === 'active') || programs[0];
      setProgramId(active._id);
    }
  }, [programs, programId]);

  const programQuery = useQuery({
    queryKey: ['program', programId],
    queryFn: () => getProgram(programId),
    enabled: Boolean(programId),
  });
  const program = programQuery.data?.program;

  useEffect(() => {
    if (program && !program.days.some((d) => d.name === dayName)) {
      setDayName(program.days[0]?.name || '');
    }
  }, [program, dayName]);

  const suggestionsQuery = useQuery({
    queryKey: ['suggestions', programId, dayName],
    queryFn: () => getSuggestions(programId, dayName),
    enabled: Boolean(programId && dayName),
  });

  useEffect(() => {
    setLogs({});
    setResult(null);
    setError(null);
  }, [programId, dayName]);

  useEffect(() => {
    const data = suggestionsQuery.data;
    if (!data) return;
    setLogs((prev) => {
      if (Object.keys(prev).length) return prev;
      const next = {};
      for (const item of data.suggestions) {
        const lastWeight = item.lastSets?.length
          ? Math.max(...item.lastSets.map((s) => Number(s.weightKg) || 0))
          : '';
        next[item.name] = Array.from({ length: item.sets }, () => ({
          weightKg: lastWeight || '',
          reps: item.repRange.min,
          rir: item.targetRir,
        }));
      }
      return next;
    });
    setSelectedExercise((prev) => prev || data.suggestions[0]?.name || '');
  }, [suggestionsQuery.data]);

  const save = useMutation({
    mutationFn: (payload) => createWorkout(payload),
    onSuccess: (data) => {
      setResult(data.workout);
      setNotice(
        data.workout.kind === 'cardio' ? 'Đã lưu buổi vận động.' : 'Đã lưu buổi tập.',
      );
      setError(null);
      queryClient.invalidateQueries({ queryKey: ['suggestions', programId, dayName] });
      queryClient.invalidateQueries({ queryKey: ['workouts'] });
      queryClient.invalidateQueries({ queryKey: ['progression'] });
    },
    onError: (err) => setError(getErrorMessage(err)),
  });

  const historyQuery = useQuery({
    queryKey: ['workouts'],
    queryFn: () => listWorkouts({ limit: 20 }),
  });

  const workoutMuscles = useMemo(
    () => [
      ...new Set(
        (suggestionsQuery.data?.suggestions || [])
          .map((item) => MUSCLE_GROUP_TO_SLUG[item.muscleGroup])
          .filter(Boolean),
      ),
    ],
    [suggestionsQuery.data],
  );

  const metricsQuery = useQuery({
    queryKey: ['metrics-summary', 30],
    queryFn: () => fetchSummary(30),
  });
  const weightKg =
    Number(metricsQuery.data?.latest?.weightKg || user?.profile?.weightKg) || 0;
  const cardioEstimate = useMemo(() => {
    if (!weightKg) return null;
    try {
      return estimateCardioCalories({
        activity: cardio.activity,
        durationMin: Number(cardio.durationMin),
        distanceKm: cardio.distanceKm === '' ? undefined : Number(cardio.distanceKm),
        weightKg,
        intensity: cardio.intensity,
      });
    } catch {
      return null;
    }
  }, [cardio.activity, cardio.durationMin, cardio.distanceKm, cardio.intensity, weightKg]);
  const plannedCardio = suggestionsQuery.data?.cardio || [];

  const progressionQuery = useQuery({
    queryKey: ['progression', selectedExercise],
    queryFn: () => getProgression(selectedExercise),
    enabled: Boolean(selectedExercise),
  });

  const suggestions = useMemo(
    () => suggestionsQuery.data?.suggestions || [],
    [suggestionsQuery.data],
  );
  const suggestionsByName = useMemo(
    () => new Map(suggestions.map((item) => [item.name, item])),
    [suggestions],
  );

  const updateRow = (name, index, key, value) =>
    setLogs((prev) => ({
      ...prev,
      [name]: prev[name].map((row, i) => (i === index ? { ...row, [key]: value } : row)),
    }));

  const addRow = (name) =>
    setLogs((prev) => {
      const rows = prev[name] || [];
      const last = rows.at(-1);
      return {
        ...prev,
        [name]: [
          ...rows,
          { weightKg: last?.weightKg || '', reps: last?.reps || '', rir: last?.rir ?? '' },
        ],
      };
    });

  const removeRow = (name, index) =>
    setLogs((prev) => ({
      ...prev,
      [name]: prev[name].filter((_, i) => i !== index),
    }));

  const submit = () => {
    setError(null);
    const sets = [];
    for (const [name, rows] of Object.entries(logs)) {
      const meta = suggestionsByName.get(name);
      for (const row of rows) {
        if (!isValidSetRow(row, meta)) continue;
        sets.push({
          exercise: name,
          muscleGroup: meta?.muscleGroup || 'other',
          weightKg: Number(row.weightKg) || 0,
          reps: Number(row.reps),
          rir: row.rir === '' || row.rir === null ? undefined : Number(row.rir),
        });
      }
    }
    if (!sets.length) {
      setError('Nhập ít nhất một set có số rep và mức tạ phù hợp trước khi lưu.');
      return;
    }
    save.mutate({
      date,
      programId: programId || undefined,
      dayName,
      sets,
      durationMin: Number(durationMin) || undefined,
    });
  };

  const submitCardio = () => {
    setError(null);
    if (!Number(cardio.durationMin)) {
      setError('Nhập thời gian vận động (phút) trước khi lưu.');
      return;
    }
    save.mutate({
      kind: 'cardio',
      date,
      programId: programId || undefined,
      dayName,
      activity: cardio.activity,
      durationMin: Number(cardio.durationMin),
      distanceKm: cardio.distanceKm === '' ? undefined : Number(cardio.distanceKm),
      intensity: cardio.intensity,
      caloriesBurned:
        cardio.caloriesBurned === '' ? undefined : Number(cardio.caloriesBurned),
      notes: cardio.notes,
    });
  };

  const applyPlannedCardio = (item) =>
    setCardio((prev) => ({
      ...prev,
      activity: item.activity,
      durationMin: String(item.durationMin),
      distanceKm: item.distanceKm ?? '',
      intensity: item.intensity || 'moderate',
      notes: item.notes || '',
    }));

  const chartData = (progressionQuery.data?.points || []).map((p) => ({
    ...p,
    label: formatDateKey(p.dateKey),
  }));

  const dayNames = program?.days.map((d) => d.name) || [];
  const totalInputSets = useMemo(
    () =>
      Object.entries(logs).reduce((sum, [name, rows]) => {
        const meta = suggestionsByName.get(name);
        return sum + rows.filter((row) => isValidSetRow(row, meta)).length;
      }, 0),
    [logs, suggestionsByName],
  );

  return (
    <div>
      <PageHeader
        subtitle="Ghi tạ hoặc cardio (chạy bộ, bơi, đạp xe...). Hệ thống so với buổi trước, gợi ý tăng tạ và ước tính calo theo MET."
      />

      <div className="mb-4">
        <ContextLessonCard
          surface="training.workout"
          context={{
            goal: user?.profile?.goal,
            experience: user?.profile?.experience,
            conditions: user?.profile?.healthConditions || [],
            muscles: workoutMuscles,
          }}
          title="Kỹ thuật cho buổi tập hôm nay"
          variant="inline"
        />
      </div>

      {notice && (
        <Alert tone="success" className="mb-4">
          {notice}
        </Alert>
      )}
      {error && (
        <Alert tone="danger" className="mb-4">
          {error}
        </Alert>
      )}

      <div className="mb-4 inline-flex gap-0.5 rounded-md border border-line bg-surface p-0.5 dark:border-white/10 dark:bg-transparent">
        <button
          type="button"
          onClick={() => setMode('strength')}
          className={`h-8 rounded px-3 text-xs font-semibold transition-colors ${
            mode === 'strength'
              ? 'bg-pine-700 text-white dark:bg-pine-400 dark:text-pine-950'
              : 'text-slate-600 hover:bg-paper-2 dark:text-slate-400 dark:hover:bg-white/[0.06]'
          }`}
        >
          Tập tạ
        </button>
        <button
          type="button"
          onClick={() => setMode('cardio')}
          className={`h-8 rounded px-3 text-xs font-semibold transition-colors ${
            mode === 'cardio'
              ? 'bg-pine-700 text-white dark:bg-pine-400 dark:text-pine-950'
              : 'text-slate-600 hover:bg-paper-2 dark:text-slate-400 dark:hover:bg-white/[0.06]'
          }`}
        >
          Cardio / vận động
        </button>
      </div>

      {mode === 'cardio' ? (
        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          <Card className="xl:col-span-2">
            <h2 className="text-base font-semibold text-slate-900 dark:text-white">
              Ghi buổi vận động
            </h2>
            <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
              Chạy bộ, bơi, đạp xe, đi bộ... Hệ thống ước tính calo theo MET và cân nặng; bạn có thể
              nhập calo thủ công nếu có đồng hồ theo dõi nhịp tim.
            </p>

            {plannedCardio.length > 0 && (
              <div className="mt-3 rounded-lg bg-brand-50/60 p-2.5 dark:bg-brand-950/30">
                <p className="text-[11px] font-semibold uppercase tracking-wide text-brand-700 dark:text-brand-300">
                  Cardio trong plan hôm nay
                </p>
                <div className="mt-1.5 flex flex-wrap gap-1.5">
                  {plannedCardio.map((item, index) => (
                    <button
                      key={`${item.activity}-${index}`}
                      type="button"
                      className="btn-secondary !px-2 !py-1 text-xs"
                      onClick={() => applyPlannedCardio(item)}
                    >
                      {CARDIO_BY_KEY[item.activity]?.label || item.activity} · {item.durationMin} phút
                    </button>
                  ))}
                </div>
              </div>
            )}

            <div className="mt-4 grid gap-3 sm:grid-cols-2">
              <Field label="Ngày">
                <input
                  className="input"
                  type="date"
                  value={date}
                  max={todayKey()}
                  onChange={(e) => setDate(e.target.value || todayKey())}
                />
              </Field>
              <Field label="Hoạt động">
                <select
                  className="select"
                  value={cardio.activity}
                  onChange={(e) => setCardio((prev) => ({ ...prev, activity: e.target.value }))}
                >
                  {CARDIO_ACTIVITIES.map((item) => (
                    <option key={item.key} value={item.key}>
                      {item.label}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Thời gian (phút)">
                <input
                  className="input"
                  type="number"
                  min="1"
                  max="600"
                  value={cardio.durationMin}
                  onChange={(e) =>
                    setCardio((prev) => ({ ...prev, durationMin: e.target.value }))
                  }
                />
              </Field>
              <Field
                label="Quãng đường (km, tùy chọn)"
                hint="Càng có quãng đường, ước tính chạy bộ càng sát theo pace."
              >
                <input
                  className="input"
                  type="number"
                  min="0"
                  max="1000"
                  step="0.1"
                  value={cardio.distanceKm}
                  onChange={(e) =>
                    setCardio((prev) => ({ ...prev, distanceKm: e.target.value }))
                  }
                />
              </Field>
              <Field label="Cường độ">
                <select
                  className="select"
                  value={cardio.intensity}
                  onChange={(e) => setCardio((prev) => ({ ...prev, intensity: e.target.value }))}
                >
                  {Object.entries(CARDIO_INTENSITY_LABELS).map(([value, label]) => (
                    <option key={value} value={value}>
                      {label}
                    </option>
                  ))}
                </select>
              </Field>
              <Field
                label="Calo thủ công (tùy chọn)"
                hint="Để trống để dùng ước tính MET; nhập số từ đồng hồ nếu có."
              >
                <input
                  className="input"
                  type="number"
                  min="0"
                  max="20000"
                  placeholder={cardioEstimate ? `Ước tính ${cardioEstimate.calories}` : ''}
                  value={cardio.caloriesBurned}
                  onChange={(e) =>
                    setCardio((prev) => ({ ...prev, caloriesBurned: e.target.value }))
                  }
                />
              </Field>
            </div>

            <Field label="Ghi chú" className="mt-3">
              <input
                className="input"
                placeholder="Cảm giác, thời tiết, lộ trình..."
                value={cardio.notes}
                onChange={(e) => setCardio((prev) => ({ ...prev, notes: e.target.value }))}
              />
            </Field>

            <div className="mt-3 rounded-lg border border-slate-200 p-3 text-xs dark:border-slate-800">
              {cardioEstimate ? (
                <p className="text-slate-600 dark:text-slate-300">
                  Ước tính: <strong>{cardioEstimate.calories} kcal</strong> · MET{' '}
                  {cardioEstimate.met}
                  {cardioEstimate.paceMinPerKm
                    ? ` · pace ${cardioEstimate.paceMinPerKm} phút/km`
                    : ''}
                  {weightKg ? ` · cân nặng ${formatNumber(weightKg, 1)} kg` : ''}
                </p>
              ) : (
                <p className="text-amber-600 dark:text-amber-400">
                  Chưa có cân nặng trong BodyLog/hồ sơ. Nhập calo thủ công để lưu buổi vận động.
                </p>
              )}
              <p className="mt-1 text-[11px] text-slate-500 dark:text-slate-400">
                Đây là ước lượng theo MET, không phải phép đo chính xác.
              </p>
            </div>

            <button
              type="button"
              className="btn-primary mt-4"
              disabled={save.isPending}
              onClick={submitCardio}
            >
              {save.isPending ? <Spinner className="h-4 w-4 text-white" /> : <Icon name="check" className="h-4 w-4" />}
              {save.isPending ? 'Đang lưu...' : 'Lưu buổi vận động'}
            </button>
          </Card>

          <div className="space-y-4">
            <Card>
              <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                Buổi vận động gần đây
              </h3>
              <div className="mt-2 divide-y divide-slate-100 dark:divide-slate-800">
                {(historyQuery.data?.workouts || [])
                  .filter((workout) => workout.kind === 'cardio')
                  .slice(0, 10)
                  .map((workout) => (
                    <div key={workout._id} className="py-2 text-xs">
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-semibold text-slate-700 dark:text-slate-200">
                          {CARDIO_BY_KEY[workout.activity]?.label || workout.activity}
                        </span>
                        <span className="text-slate-500 dark:text-slate-400">
                          {formatDateKey(workout.dateKey, true)}
                        </span>
                      </div>
                      <p className="mt-0.5 text-slate-500 dark:text-slate-400">
                        {workout.durationMin || 0} phút
                        {workout.distanceKm ? ` · ${formatNumber(workout.distanceKm, 1)} km` : ''}
                        {' · '}
                        {formatNumber(workout.caloriesBurned, 0)} kcal
                        {workout.caloriesSource === 'manual' ? ' · thủ công' : ' · ước tính'}
                      </p>
                    </div>
                  ))}
                {!(historyQuery.data?.workouts || []).some((workout) => workout.kind === 'cardio') && (
                  <p className="py-3 text-xs text-slate-500 dark:text-slate-400">
                    Chưa có buổi cardio nào.
                  </p>
                )}
              </div>
            </Card>

            {result?.kind === 'cardio' && (
              <Card>
                <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                  Đã lưu buổi vận động
                </h3>
                <p className="mt-2 text-sm font-semibold text-brand-700 dark:text-brand-300">
                  {CARDIO_BY_KEY[result.activity]?.label || result.activity} ·{' '}
                  {result.durationMin} phút
                </p>
                <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
                  {formatNumber(result.caloriesBurned, 0)} kcal ·{' '}
                  {result.caloriesSource === 'manual' ? 'nhập thủ công' : 'ước tính MET'}
                  {result.distanceKm
                    ? ` · ${formatNumber(result.distanceKm, 1)} km`
                    : ''}
                </p>
              </Card>
            )}
          </div>
        </div>
      ) : !programs.length ? (
        <div className="panel">
          <EmptyState
            icon="dumbbell"
            title="Chưa có giáo án"
            note="Tạo giáo án trước khi log buổi tập. Hệ thống sẽ so sánh với buổi trước và gợi ý tăng tạ theo quy tắc."
            action={
              <Link to="/training" className="btn-primary btn-sm">
                <Icon name="plus" className="h-3.5 w-3.5" />
                Tạo giáo án
              </Link>
            }
          />
        </div>
      ) : (
        <>
          <Card className="mb-4">
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
              <Field label="Giáo án">
                <select
                  className="select"
                  value={programId}
                  onChange={(e) => {
                    setProgramId(e.target.value);
                    setDayName('');
                  }}
                >
                  {programs.map((p) => (
                    <option key={p._id} value={p._id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Buổi tập">
                <select
                  className="select"
                  value={dayName}
                  onChange={(e) => setDayName(e.target.value)}
                >
                  {dayNames.map((name) => (
                    <option key={name} value={name}>
                      {name}
                    </option>
                  ))}
                </select>
              </Field>
              <Field label="Ngày">
                <input
                  className="input"
                  type="date"
                  value={date}
                  max={todayKey()}
                  onChange={(e) => setDate(e.target.value || todayKey())}
                />
              </Field>
              <Field label="Thời lượng (phút)">
                <input
                  className="input"
                  type="number"
                  min="0"
                  max="600"
                  value={durationMin}
                  onChange={(e) => setDurationMin(e.target.value)}
                />
              </Field>
            </div>
          </Card>

          {suggestionsQuery.data?.deload && (
            <Alert
              tone={suggestionsQuery.data.deload.suggested ? 'warning' : 'info'}
              className="mb-4"
            >
              {suggestionsQuery.data.deload.message}
            </Alert>
          )}

          {suggestionsQuery.isLoading ? (
            <Card>
              <Spinner />
            </Card>
          ) : (
            <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
              <div className="space-y-3 xl:col-span-2">
                {suggestions.map((item) => (
                  <ExerciseLogger
                    key={item.name}
                    item={item}
                    rows={logs[item.name] || []}
                    onChange={(index, key, value) => updateRow(item.name, index, key, value)}
                    onAdd={() => addRow(item.name)}
                    onRemove={(index) => removeRow(item.name, index)}
                  />
                ))}
              </div>

              <div className="space-y-4">
                <Card>
                  <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                    Lưu buổi tập
                  </h3>
                  <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">{totalInputSets} set hợp lệ đã nhập</p>
                  <button
                    type="button"
                    className="btn-primary mt-3 w-full"
                    disabled={save.isPending}
                    onClick={submit}
                  >
                    {save.isPending ? 'Đang lưu...' : 'Lưu buổi tập'}
                  </button>

                  {result && (
                    <div className="mt-3 rounded-xl bg-slate-50 p-3 text-xs dark:bg-slate-800/50">
                      <p className="flex items-center gap-1 font-semibold text-slate-700 dark:text-slate-200">
                        Đã lưu · tonnage {formatNumber(result.computed?.tonnage, 0)} kg
                        <InfoTip label="Tonnage">
                          Tổng khối lượng đã nâng trong buổi = Σ (tạ × rep) của mọi set.
                        </InfoTip>
                      </p>
                      <ul className="mt-1 space-y-0.5 text-slate-500 dark:text-slate-400">
                        {Object.entries(result.computed?.estimated1RMs || {}).map(
                          ([name, value]) => (
                            <li key={name}>
                              {name}:{' '}
                              <span className="inline-flex items-center gap-0.5">
                                1RM ~{formatNumber(value, 1)} kg
                                <InfoTip label="1RM ước tính">
                                  Mức tạ tối đa ước tính cho 1 lần lặp, suy ra từ set vừa tập bằng
                                  công thức Epley/Brzycki.
                                </InfoTip>
                              </span>
                            </li>
                          ),
                        )}
                      </ul>
                    </div>
                  )}
                </Card>

                <Card>
                  <h3 className="flex items-center gap-1 text-sm font-semibold text-slate-900 dark:text-white">
                    Tiến trình 1RM
                    <InfoTip label="1RM">
                      Mức tạ tối đa ước tính cho 1 lần lặp của bài đang chọn, theo thời gian.
                    </InfoTip>
                  </h3>
                  <select
                    className="select mt-2 !py-1.5 text-xs"
                    value={selectedExercise}
                    onChange={(e) => setSelectedExercise(e.target.value)}
                  >
                    {suggestions.map((s) => (
                      <option key={s.name} value={s.name}>
                        {s.name}
                      </option>
                    ))}
                  </select>
                  <div className="mt-2 h-40">
                    {chartData.length ? (
                      <ResponsiveContainer width="100%" height="100%">
                        <LineChart
                          data={chartData}
                          margin={{ top: 5, right: 5, left: -25, bottom: 0 }}
                        >
                          <CartesianGrid
                            strokeDasharray="3 3"
                            stroke="currentColor"
                            className="text-slate-200 dark:text-slate-800"
                            vertical={false}
                          />
                          <XAxis
                            dataKey="label"
                            tick={{ fontSize: 10 }}
                            tickLine={false}
                            axisLine={false}
                          />
                          <YAxis
                            domain={['dataMin - 2', 'dataMax + 2']}
                            tick={{ fontSize: 10 }}
                            tickLine={false}
                            axisLine={false}
                          />
                          <Tooltip
                            formatter={(value) => [`${formatNumber(value, 1)} kg`, '1RM']}
                            labelFormatter={(label) => `Ngày ${label}`}
                          />
                          <Line
                            type="monotone"
                            dataKey="estimated1RM"
                            className="chart-accent"
                            stroke="currentColor"
                            strokeWidth={2}
                            dot={{ r: 3, fill: 'currentColor', strokeWidth: 0 }}
                          />
                        </LineChart>
                      </ResponsiveContainer>
                    ) : (
                      <p className="pt-12 text-center text-xs text-slate-500 dark:text-slate-400">
                        Chưa có dữ liệu cho bài này.
                      </p>
                    )}
                  </div>
                </Card>

                <Card>
                  <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                    20 buổi gần nhất
                  </h3>
                  <div className="mt-2 divide-y divide-slate-100 dark:divide-slate-800">
                    {(historyQuery.data?.workouts || []).map((workout) => (
                      <div
                        key={workout._id}
                        className="flex items-center justify-between py-2 text-xs"
                      >
                        <div>
                          <p className="font-semibold text-slate-700 dark:text-slate-200">
                            {formatDateKey(workout.dateKey, true)}
                          </p>
                          <p className="text-slate-500 dark:text-slate-400">{workout.dayName || 'Buổi tập'}</p>
                        </div>
                        <span className="text-slate-500 dark:text-slate-400">
                          {formatNumber(workout.computed?.tonnage, 0)} kg
                        </span>
                      </div>
                    ))}
                    {!historyQuery.data?.workouts?.length && (
                      <p className="py-3 text-xs text-slate-500 dark:text-slate-400">Chưa có buổi tập nào.</p>
                    )}
                  </div>
                </Card>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}

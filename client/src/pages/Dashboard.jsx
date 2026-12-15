import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../styles/tokens.stylex.js';
import { Alert, Badge, Button, Field, Icon, Input, LoadingBlock, Panel, PageHeader, Stat } from '../components/ui.jsx';
import WeightChart from '../components/WeightChart.jsx';
import Heatmap from '../components/Heatmap.jsx';
import { fetchSummary, saveMetric } from '../api/metrics.js';
import { getCurriculum } from '../api/curriculum.js';
import LearningTodayCard from '../learning/LearningTodayCard.jsx';
import { getErrorMessage } from '../api/client.js';
import { useAuth } from '../hooks/useAuth.jsx';
import { calorieTarget } from '@shared/calculators/index.js';
import { formatLongDate, todayKey } from '../lib/date.js';
import { formatNumber, formatSigned, GOAL_LABELS } from '../lib/format.js';

const styles = stylex.create({
  alertWrap: { marginBottom: 16 },
  warnings: { display: 'flex', flexDirection: 'column', gap: 6, marginBottom: 16 },
  metaSlash: { color: sketch.inkMuted },
  metricSection: {
    backgroundColor: sketch.surface,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: `5px 5px 0 ${sketch.shadow}`,
    overflow: 'hidden',
  },
  metricGrid: {
    display: 'grid',
    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
    gap: 2,
    backgroundColor: sketch.lineSoft,
    '@media (min-width: 768px)': { gridTemplateColumns: 'repeat(4, minmax(0, 1fr))' },
  },
  metricCell: { backgroundColor: sketch.surface },
  metricCellFirst: { boxShadow: `inset 0 3px 0 ${sketch.yellow}` },
  learnWrap: { marginTop: 16 },
  mainGrid: {
    display: 'grid',
    gridTemplateColumns: 'minmax(0, 1fr)',
    alignItems: 'start',
    gap: 16,
    marginTop: 16,
    '@media (min-width: 768px)': { gridTemplateColumns: 'repeat(2, minmax(0, 1fr))' },
    '@media (min-width: 1280px)': { gridTemplateColumns: 'repeat(3, minmax(0, 1fr))' },
  },
  chartSpan: {
    '@media (min-width: 1280px)': { gridColumn: 'span 2' },
  },
  sideStack: { display: 'flex', flexDirection: 'column', gap: 16 },
  quickRow: { display: 'flex', alignItems: 'flex-end', gap: 8 },
  quickField: { flexGrow: 1, minWidth: 0 },
  quickInput: {
    fontFamily: sketch.fontMono,
    fontSize: 15,
    '@media (max-width: 767px)': { minHeight: 44 },
  },
  goalList: { margin: 0 },
  goalRow: {
    display: 'flex',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    gap: 16,
    paddingTop: 10,
    paddingBottom: 10,
    paddingLeft: 16,
    paddingRight: 16,
    borderBottomWidth: 1,
    borderBottomStyle: 'dashed',
    borderBottomColor: sketch.lineSoft,
    fontSize: 12.5,
    '@media (min-width: 640px)': { paddingLeft: 20, paddingRight: 20 },
  },
  goalRowLast: { borderBottomWidth: 0 },
  goalTerm: { color: sketch.inkSoft, margin: 0 },
  goalValue: { fontWeight: 600, color: sketch.ink, margin: 0 },
  goalValueNum: { fontWeight: 600, color: sketch.ink, margin: 0, fontFamily: sketch.fontMono, fontVariantNumeric: 'tabular-nums' },
  bottomGrid: {
    display: 'grid',
    gridTemplateColumns: 'minmax(0, 1fr)',
    gap: 16,
    marginTop: 16,
    '@media (min-width: 1024px)': { gridTemplateColumns: 'repeat(2, minmax(0, 1fr))' },
  },
  stepsList: { listStyle: 'none', margin: 0, padding: 0 },
  stepRow: {
    display: 'flex',
    alignItems: 'flex-start',
    gap: 12,
    paddingTop: 12,
    paddingBottom: 12,
    paddingLeft: 16,
    paddingRight: 16,
    borderBottomWidth: 1,
    borderBottomStyle: 'solid',
    borderBottomColor: sketch.lineSoft,
    ':hover': { backgroundColor: sketch.surface2 },
    '@media (min-width: 640px)': { paddingLeft: 20, paddingRight: 20 },
  },
  stepRowLast: { borderBottomWidth: 0 },
  stepNum: {
    marginTop: 2,
    minWidth: 28,
    textAlign: 'center',
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: 8,
    backgroundColor: sketch.yellowSoft,
    color: sketch.ink,
    paddingTop: 2,
    paddingBottom: 2,
    paddingLeft: 6,
    paddingRight: 6,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    fontVariantNumeric: 'tabular-nums',
    flexShrink: 0,
  },
  stepBody: {
    flexGrow: 1,
    minWidth: 0,
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'flex-start',
    gap: 2,
    '@media (min-width: 640px)': {
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'space-between',
      gap: 12,
    },
  },
  stepText: {
    margin: 0,
    fontSize: 12.5,
    lineHeight: 1.6,
    color: sketch.inkSoft,
  },
  stepLink: {
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'flex-start',
    gap: 4,
    minHeight: 44,
    flexShrink: 0,
    paddingLeft: 0,
    paddingRight: 0,
    fontFamily: sketch.fontMono,
    fontSize: 11,
    fontWeight: 600,
    textTransform: 'uppercase',
    letterSpacing: '0.08em',
    color: sketch.successText,
    textDecoration: 'none',
    ':hover': { textDecoration: 'underline' },
    '@media (min-width: 640px)': { minHeight: 36, paddingLeft: 8, paddingRight: 8 },
  },
  stepsFoot: {
    display: 'flex',
    flexWrap: 'wrap',
    gap: 8,
    borderTopWidth: 2,
    borderTopStyle: 'dashed',
    borderTopColor: sketch.lineSoft,
    paddingTop: 12,
    paddingBottom: 12,
    paddingLeft: 16,
    paddingRight: 16,
    '@media (min-width: 640px)': { paddingLeft: 20, paddingRight: 20 },
  },
});

export default function Dashboard() {
  const { user } = useAuth();
  const queryClient = useQueryClient();
  const [weight, setWeight] = useState('');
  const [notice, setNotice] = useState(null);

  const { data, isLoading, error, refetch, isFetching } = useQuery({
    queryKey: ['summary', 90],
    queryFn: () => fetchSummary(90),
  });

  // Tiếp tục học: bài gần nhất đang đọc trong giáo trình PT (nếu có).
  const curriculumQuery = useQuery({
    queryKey: ['curriculum'],
    queryFn: getCurriculum,
    staleTime: 5 * 60 * 1000,
    retry: false,
  });
  const curriculum = curriculumQuery.data;
  const continueLesson = curriculum?.continueLesson
    ? (curriculum.modules || [])
        .flatMap((mod) => mod.chapters)
        .flatMap((chapter) => chapter.lessons)
        .find((lesson) => lesson.slug === curriculum.continueLesson)
    : null;

  const quickSave = useMutation({
    mutationFn: (body) => saveMetric(todayKey(), body),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['summary'] });
      queryClient.invalidateQueries({ queryKey: ['metrics'] });
      queryClient.invalidateQueries({ queryKey: ['metric'] });
      setWeight('');
      setNotice({ tone: 'success', text: 'Đã lưu cân nặng hôm nay.' });
    },
    onError: (err) => setNotice({ tone: 'danger', text: getErrorMessage(err) }),
  });

  if (isLoading) {
    return (
      <div>
        <PageHeader title="Hôm nay" />
        <LoadingBlock />
      </div>
    );
  }

  if (error) {
    return (
      <div>
        <PageHeader
          title="Hôm nay"
          subtitle="Chưa tải được dữ liệu tổng quan. Kiểm tra máy chủ rồi thử lại — các trang khác vẫn mở bình thường."
        />
        <div {...stylex.props(styles.alertWrap)}>
          <Alert tone="danger" title="Không tải được dữ liệu">
            {getErrorMessage(error)}
          </Alert>
        </div>
        <Button variant="secondary" onClick={() => refetch()} disabled={isFetching}>
          <Icon name="refresh" className="h-3.5 w-3.5" />
          {isFetching ? 'Đang thử lại…' : 'Thử tải lại'}
        </Button>
      </div>
    );
  }

  const latest = data?.latest;
  const previous = data?.previous;
  const trend = data?.trend || [];
  const rate = data?.rate;
  const warnings = data?.warnings || [];
  const goal = data?.profile?.goal || user?.profile?.goal || 'maintain';
  const tdee = latest?.computed?.tdee;
  const targets = tdee ? calorieTarget(tdee, goal) : null;
  const bodyFat = latest?.computed?.bodyFatNavy ?? latest?.bodyFatPct;
  const delta = latest && previous ? Number(latest.weightKg) - Number(previous.weightKg) : null;
  const profileMissing = !user?.profile?.heightCm || !user?.profile?.sex || !user?.profile?.birthDate;

  const onQuickSave = (e) => {
    e.preventDefault();
    setNotice(null);
    const value = Number(weight);
    if (!value || value < 20 || value > 400) {
      setNotice({ tone: 'danger', text: 'Cân nặng phải trong khoảng 20–400 kg.' });
      return;
    }
    quickSave.mutate({ weightKg: value });
  };

  const nextSteps = [
    ...(continueLesson
      ? [
          {
            text: `Tiếp tục học giáo trình PT: ${continueLesson.title} (${continueLesson.minutes} phút).`,
            to: `/learn?lesson=${continueLesson.slug}`,
            action: 'Mở bài học',
          },
        ]
      : []),
    {
      text: 'Cân mỗi sáng sau khi thức dậy, cùng điều kiện để giảm nhiễu.',
      to: '/body-log',
      action: 'Ghi cân nặng',
    },
    {
      text: 'Đo vòng bụng / cổ 1–2 lần mỗi tuần để theo dõi % mỡ và FFMI.',
      to: '/body-log',
      action: 'Nhập số đo',
    },
    {
      text: 'Chốt calo mục tiêu và macro trước khi lên giáo án.',
      to: '/calculators',
      action: 'Máy tính TDEE',
    },
  ];

  return (
    <div>
      <PageHeader
        title="Hôm nay"
        subtitle={
          data?.count
            ? `Bạn đã ghi ${data.count} ngày dữ liệu. Đọc xu hướng, không đọc dao động từng ngày.`
            : 'Bắt đầu bằng một con số hôm nay: cân nặng, số đo hoặc một buổi tập.'
        }
        meta={
          <>
            <span>{formatLongDate(todayKey())}</span>
            <span {...stylex.props(styles.metaSlash)}>/</span>
            <span>Mục tiêu: {GOAL_LABELS[goal] || 'Duy trì'}</span>
          </>
        }
        actions={
          <>
            <Button as={Link} to="/body-log" variant="primary">
              <Icon name="plus" className="h-3.5 w-3.5" />
              Ghi số đo
            </Button>
            <Button as={Link} to="/training?tab=workout" variant="secondary">
              <Icon name="dumbbell" className="h-3.5 w-3.5" />
              Log buổi tập
            </Button>
          </>
        }
      />

      {profileMissing && (
        <div {...stylex.props(styles.alertWrap)}>
          <Alert tone="warning" title="Hồ sơ chưa đủ để tính chỉ số">
            Cần giới tính, ngày sinh và chiều cao để tính BMR, TDEE, % mỡ và FFMI.{' '}
            <Link to="/settings" className="link">
              Cập nhật hồ sơ
            </Link>
          </Alert>
        </div>
      )}

      {warnings.length > 0 && (
        <div {...stylex.props(styles.warnings)}>
          {warnings.map((w) => (
            <Alert
              key={w.code}
              tone={w.severity === 'danger' ? 'danger' : w.severity === 'warning' ? 'warning' : 'info'}
            >
              {w.message}
            </Alert>
          ))}
        </div>
      )}

      {/* Dải chỉ số mới nhất */}
      <section {...stylex.props(styles.metricSection)} aria-label="Chỉ số mới nhất">
        <div {...stylex.props(styles.metricGrid)}>
          <div {...stylex.props(styles.metricCell, styles.metricCellFirst)}>
            <Stat
              label="Cân nặng"
              value={latest ? formatNumber(latest.weightKg, 1) : '—'}
              unit={latest ? 'kg' : ''}
              info="Cân nặng của bản ghi mới nhất trong Theo dõi cơ thể. Nên cân cùng thời điểm mỗi ngày để giảm nhiễu."
              hint={
                delta === null
                  ? 'Chưa có dữ liệu hôm trước'
                  : `So với lần nhập trước: ${formatSigned(delta, 1, ' kg')}`
              }
              icon="scale"
            />
          </div>
          <div {...stylex.props(styles.metricCell)}>
            <Stat
              label="TB 7 ngày"
              value={trend.length ? formatNumber(trend.at(-1).ma7, 1) : '—'}
              unit={trend.length ? 'kg' : ''}
              info="MA7 – trung bình trượt 7 ngày của cân nặng. Đường này làm mượt dao động nước, muối và thời điểm cân để thấy xu hướng thật."
              hint="Đã làm mượt biến động hằng ngày"
              icon="activity"
            />
          </div>
          <div {...stylex.props(styles.metricCell)}>
            <Stat
              label="Tốc độ đổi"
              value={rate ? formatNumber(rate.weeklyRatePct, 2) : '—'}
              unit={rate ? '%/tuần' : ''}
              info="Phần trăm thay đổi cân nặng mỗi tuần, tính từ trung bình 7 ngày gần nhất so với 7 ngày trước đó. Tăng/giảm 0,25–1%/tuần thường là mức hợp lý."
              tone={rate && Math.abs(rate.weeklyRatePct) > 1 ? 'warning' : rate ? 'brand' : 'default'}
              hint={
                rate
                  ? `TB 7 ngày ${formatNumber(rate.recentAvg, 1)} kg · trước đó ${formatNumber(rate.previousAvg, 1)} kg`
                  : 'Cần tối thiểu 2 tuần dữ liệu'
              }
              icon="flame"
            />
          </div>
          <div {...stylex.props(styles.metricCell)}>
            <Stat
              label="% mỡ cơ thể"
              value={bodyFat ? formatNumber(bodyFat, 1) : '—'}
              unit={bodyFat ? '%' : ''}
              info="Tỷ lệ khối lượng mỡ trên tổng cân nặng. Ước tính bằng công thức US Navy từ số đo cổ/bụng (và mông với nữ), hoặc số bạn tự nhập."
              hint={
                bodyFat
                  ? latest?.computed?.bodyFatNavy
                    ? 'US Navy · từ số đo cổ / bụng'
                    : 'Số bạn nhập tay'
                  : 'Nhập số đo cổ / bụng để tính'
              }
              icon="target"
            />
          </div>
        </div>
      </section>

      <div {...stylex.props(styles.learnWrap)}>
        <LearningTodayCard />
      </div>

      <div {...stylex.props(styles.mainGrid)}>
        <Panel
          className={stylex.props(styles.chartSpan).className}
          title="Xu hướng cân nặng"
          note="Đường liền là cân nặng; đường nét đứt là trung bình trượt 7 ngày."
          actions={<Badge>90 ngày</Badge>}
        >
          <WeightChart data={trend} height={280} />
        </Panel>

        <div {...stylex.props(styles.sideStack)}>
          <Panel title="Ghi nhanh" note="Chỉ cân nặng là bắt buộc. Số đo khác nằm ở trang Theo dõi cơ thể.">
            <form onSubmit={onQuickSave}>
              <div {...stylex.props(styles.quickRow)}>
                <div {...stylex.props(styles.quickField)}>
                  <Field label="Cân nặng hôm nay (kg)">
                    <Input
                      className={stylex.props(styles.quickInput).className}
                      type="number"
                      inputMode="decimal"
                      step="0.1"
                      min="20"
                      max="400"
                      placeholder={latest ? String(latest.weightKg) : '72.5'}
                      value={weight}
                      onChange={(e) => setWeight(e.target.value)}
                    />
                  </Field>
                </div>
                <Button type="submit" variant="primary" disabled={quickSave.isPending}>
                  {quickSave.isPending ? 'Đang lưu…' : 'Lưu'}
                </Button>
              </div>
            </form>
            {notice && (
              <Alert tone={notice.tone} className="mt-3">
                {notice.text}
              </Alert>
            )}
          </Panel>

          <Panel title="Mục tiêu hiện tại" flush>
            <dl {...stylex.props(styles.goalList)}>
              <div {...stylex.props(styles.goalRow)}>
                <dt {...stylex.props(styles.goalTerm)}>Mục tiêu</dt>
                <dd {...stylex.props(styles.goalValue)}>{GOAL_LABELS[goal] || 'Duy trì'}</dd>
              </div>
              <div {...stylex.props(styles.goalRow)}>
                <dt {...stylex.props(styles.goalTerm)}>TDEE ước tính</dt>
                <dd {...stylex.props(styles.goalValueNum)}>
                  {tdee ? `${formatNumber(tdee, 0)} kcal` : '—'}
                </dd>
              </div>
              <div {...stylex.props(styles.goalRow, styles.goalRowLast)}>
                <dt {...stylex.props(styles.goalTerm)}>Calo mục tiêu</dt>
                <dd {...stylex.props(styles.goalValueNum)}>
                  {targets ? `${formatNumber(targets.min, 0)}–${formatNumber(targets.max, 0)}` : '—'}
                </dd>
              </div>
            </dl>
          </Panel>
        </div>
      </div>

      <div {...stylex.props(styles.bottomGrid)}>
        <Panel
          title="Lịch nhập liệu"
          note={`${data?.count || 0} ngày đã lưu trong 8 tuần gần nhất`}
          actions={
            <Button as={Link} to="/body-log" variant="ghost" size="sm">
              Mở nhật ký
              <Icon name="arrowRight" className="h-3.5 w-3.5" />
            </Button>
          }
        >
          <Heatmap logs={trend} />
        </Panel>

        <Panel title="Việc nên làm tiếp" note="Theo thứ tự ưu tiên cho tuần này." flush>
          <ol {...stylex.props(styles.stepsList)}>
            {nextSteps.map((step, index) => (
              <li
                key={step.text}
                {...stylex.props(styles.stepRow, index === nextSteps.length - 1 && styles.stepRowLast)}
              >
                <span {...stylex.props(styles.stepNum)}>
                  {String(index + 1).padStart(2, '0')}
                </span>
                <div {...stylex.props(styles.stepBody)}>
                  <p {...stylex.props(styles.stepText)}>{step.text}</p>
                  <Link to={step.to} {...stylex.props(styles.stepLink)}>
                    {step.action}
                    <Icon name="arrowRight" className="h-3.5 w-3.5" />
                  </Link>
                </div>
              </li>
            ))}
          </ol>
          <div {...stylex.props(styles.stepsFoot)}>
            <Button as={Link} to="/calculators" variant="secondary" size="sm">
              Máy tính chỉ số
            </Button>
            <Button as={Link} to="/muscles" variant="ghost" size="sm">
              <Icon name="target" className="h-3.5 w-3.5" />
              Cơ bắp 3D
            </Button>
            <Button
              as="a"
              href={`${import.meta.env.VITE_API_BASE || '/api'}/metrics/export.csv`}
              variant="ghost"
              size="sm"
            >
              <Icon name="download" className="h-3.5 w-3.5" />
              Xuất CSV
            </Button>
          </div>
        </Panel>
      </div>
    </div>
  );
}

import { CARDIO_BY_KEY } from '../../../shared/training/cardio.js';
import { MUSCLE_LABELS_VI, SPLIT_LABELS } from '../../../shared/training/planner.js';
import { GOAL_LABELS } from './format.js';

export const DIET_LABELS = {
  omnivore: 'Ăn đa dạng',
  high_protein: 'Ưu tiên đạm cao',
  vegetarian: 'Ăn chay (có trứng/sữa)',
  vegan: 'Thuần chay',
  pescatarian: 'Cá/hải sản',
};
export const BUDGET_LABELS = { low: 'Tiết kiệm', medium: 'Trung bình', high: 'Thoải mái' };
export const SOURCE_LABELS = {
  ai: 'AI đề xuất',
  fallback: 'Phương án dự phòng',
  manual: 'Bạn tự tạo',
};
export const MEAL_LABELS = { breakfast: 'Sáng', lunch: 'Trưa', dinner: 'Tối', snack: 'Phụ' };

const intensity = { light: 'Nhẹ', moderate: 'Vừa', vigorous: 'Mạnh' };
const statuses = {
  active: 'Đang chọn',
  inactive: 'Không áp dụng',
  archived: 'Đã lưu trữ',
  draft: 'Bản nháp',
};
const equipment = {
  barbell: 'Tạ đòn',
  dumbbell: 'Tạ đơn',
  machine: 'Máy',
  cable: 'Cáp',
  bodyweight: 'Trọng lượng cơ thể',
  kettlebell: 'Tạ ấm',
  bands: 'Dây kháng lực',
};
const label = (labels, key) => (Object.hasOwn(labels, key) ? labels[key] : key);
const present = (value) => value != null && value !== '';
const join = (...parts) => parts.filter(present).join(' · ');

function training(plan) {
  return {
    title: 'Giáo án tập luyện',
    info: [
      ['Lịch tập', label(SPLIT_LABELS, plan.split)],
      ['Buổi/tuần', plan.daysPerWeek],
      ['Giảm tải sau mỗi (tuần)', plan.deloadEveryWeeks],
      ['Dụng cụ', plan.equipment?.map((key) => label(equipment, key)).join(', ')],
      ['Ghi chú', plan.notes],
    ],
    sections: (plan.days || []).map((day, index) => ({
      title: join(`Buổi ${index + 1}`, day.name, day.notes),
      tables: [
        {
          headers: ['Bài tập', 'Nhóm cơ', 'Hiệp', 'Lần/hiệp', 'RIR', 'Nghỉ (giây)'],
          rows: (day.exercises || []).map((ex) => {
            const { min, max } = ex.repRange || {};
            const reps = min === max ? min : [min, max].filter(present).join('–');
            return [
              ex.name,
              label(MUSCLE_LABELS_VI, ex.muscleGroup),
              ex.sets,
              reps,
              ex.targetRir,
              ex.restSec,
            ];
          }),
        },
        {
          headers: ['Cardio', 'Phút', 'Km', 'Cường độ', 'Ghi chú'],
          rows: (day.cardio || []).map((item) => [
            CARDIO_BY_KEY[item.activity]?.label || item.activity,
            item.durationMin,
            item.distanceKm,
            label(intensity, item.intensity),
            item.notes,
          ]),
        },
      ],
    })),
  };
}

const macros = (item) => [item?.calories, item?.proteinG, item?.carbsG, item?.fatG];
const macroLabels = ['kcal', 'Đạm (g)', 'Carb (g)', 'Béo (g)'];

function nutrition(plan) {
  const prefs = plan.preferences || {};
  const days = plan.cycleDays || [];
  return {
    title: 'Kế hoạch ăn uống',
    info: [
      ['Từ ngày', plan.startDate],
      ['Đến ngày', plan.endDate],
      ['Số ngày', plan.durationDays],
      ['Chu kỳ', days.length ? `Lặp lại mỗi ${days.length} ngày` : ''],
      ...macros(plan.dailyTargets).map((value, i) => [`Mục tiêu/ngày · ${macroLabels[i]}`, value]),
      ['Chế độ ăn', label(DIET_LABELS, prefs.dietStyle)],
      ['Bữa/ngày', prefs.mealsPerDay],
      ['Ngân sách', label(BUDGET_LABELS, prefs.budget)],
      ['Nấu ăn (phút)', prefs.cookingMinutes],
      ['Dị ứng', prefs.allergies?.join(', ')],
      ['Không thích', prefs.dislikes],
      ['Ghi chú', prefs.notes],
      ['Lưu ý', plan.cautions?.join('\n')],
      ['Nguồn', join(label(SOURCE_LABELS, plan.source), plan.model)],
    ],
    sections: days.map((day, index) => {
      const title = `Ngày ${index + 1}`;
      const rows = [];
      for (const meal of day.meals || []) {
        const name = join(label(MEAL_LABELS, meal.type), meal.name);
        for (const food of meal.foods || []) {
          rows.push([name, food.name, food.portion, ...macros(food)]);
        }
        rows.push([name, 'Tổng bữa', '', ...macros(meal.totals)]);
      }
      rows.push(['Tổng ngày', '', '', ...macros(day.totals)]);
      return {
        title: join(title, day.label === title ? '' : day.label),
        tables: [{ headers: ['Bữa', 'Món ăn', 'Khẩu phần', ...macroLabels], rows }],
      };
    }),
    appendix: [
      ['Giải thích', plan.rationale],
      ...(plan.evidence || []).map((ref) => [
        `Tài liệu [${ref.id}]`,
        join(ref.title, ref.year, ref.doi),
      ]),
    ],
  };
}

export function planReport(kind, plan) {
  const report = kind === 'training' ? training(plan) : nutrition(plan);
  const slug = String(plan.name || '')
    .normalize('NFC')
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .slice(0, 64)
    .replace(/^-|-$/g, '');
  const prefix = kind === 'training' ? 'giao-an' : 'thuc-don';
  report.filename = slug ? `${prefix}-${slug}` : prefix;
  report.name = plan.name || report.title;
  report.info = [
    ['Mục tiêu', label(GOAL_LABELS, plan.goal)],
    ['Trạng thái', label(statuses, plan.status)],
    ...report.info,
  ].filter(([, value]) => present(value));
  report.appendix = (report.appendix || []).filter(([, value]) => present(value));
  return report;
}

function csvCell(value) {
  let text = String(value ?? '').replaceAll('\0', '');
  // Quoting handles delimiters, but spreadsheets still evaluate formulas in quoted cells.
  if (/^[\s\p{Cf}]*[=+\-@＝＋－＠]/u.test(text) || /^[\t\r\n]/.test(text)) text = `'${text}`;
  return `"${text.replaceAll('"', '""')}"`;
}

export function planCsv(report) {
  const rows = [[report.title, report.name], ...report.info];
  for (const { title, tables } of report.sections) {
    if (!tables.some((table) => table.rows.length)) rows.push([title, 'Không có bài tập']);
    for (const { headers, rows: entries } of tables) {
      if (!entries.length) continue;
      rows.push(['Lịch', ...headers]);
      for (const entry of entries) rows.push([title, ...entry]);
    }
  }
  rows.push(...report.appendix);
  const width = Math.max(...rows.map((row) => row.length));
  return (
    '\uFEFF' +
    rows
      .map((row) => Array.from({ length: width }, (_, index) => csvCell(row[index])).join(','))
      .join('\r\n') +
    '\r\n'
  );
}

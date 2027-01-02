import test from 'node:test';
import assert from 'node:assert/strict';
import { planReport, planCsv } from './planExport.js';
import { printPlan } from './printPlan.js';

test('inactive program preserves ordering, rep ranges, zero values, rest and cardio notes', () => {
  const report = planReport('training', {
    name: 'Tập tại nhà',
    userId: 'private-id',
    status: 'inactive',
    notes: 'Khởi động kỹ',
    goal: 'maintain',
    daysPerWeek: 2,
    deloadEveryWeeks: 4,
    equipment: ['dumbbell'],
    days: [
      {
        name: 'Thân trên',
        exercises: [
          { name: 'Đẩy', sets: 3, repRange: { min: 8, max: 12 }, targetRir: 0, restSec: 90 },
          { name: 'Kéo', sets: 4, repRange: { min: 5, max: 5 }, targetRir: 1.5, restSec: 0 },
        ],
        cardio: [
          {
            activity: 'Đi bộ',
            durationMin: 30,
            distanceKm: 2.5,
            intensity: 'light',
            notes: 'Dốc 5%',
          },
        ],
      },
      { name: 'Nghỉ' },
    ],
  });
  const csv = planCsv(report);
  assert.ok(csv.startsWith('\uFEFF"Giáo án tập luyện","Tập tại nhà"'));
  assert.ok(csv.includes('"Buổi 1 · Thân trên","Đẩy","","3","8–12","0","90"'));
  assert.ok(csv.includes('"Kéo","","4","5","1.5","0"'));
  assert.ok(csv.includes('"Đi bộ","30","2.5","Nhẹ","Dốc 5%"'));
  assert.match(csv, /Khởi động kỹ/);
  assert.match(csv, /Buổi 2 · Nghỉ/);
  assert.doesNotMatch(csv, /private-id|undefined|null/);
});

test('meal cycle keeps serving text, missing versus zero macros, targets, meal/day totals and preferences', () => {
  const report = planReport('nutrition', {
    name: 'Ăn chay',
    status: 'archived',
    startDate: '2025-01-01',
    endDate: '2025-01-14',
    dailyTargets: { calories: 2000 },
    preferences: { allergies: ['Lạc'], notes: 'Ít muối' },
    cautions: ['Uống nước'],
    rationale: 'Bổ sung đạm',
    cycleDays: Array.from({ length: 7 }, (_, i) => ({
      label: `Mẫu ${i + 1}`,
      totals: { calories: 1800 },
      meals: [
        {
          type: 'breakfast',
          name: 'Bữa nhẹ',
          totals: { calories: 350 },
          foods: [{ name: 'Đậu', portion: '1 bát (120 g)', calories: 120, proteinG: 8.5, fatG: 0 }],
        },
      ],
    })),
  });
  const csv = planCsv(report);
  assert.equal(report.sections.length, 7);
  assert.ok(
    csv.includes('"Ngày 7 · Mẫu 7","Sáng · Bữa nhẹ","Đậu","1 bát (120 g)","120","8.5","","0"'),
  );
  for (const value of [
    '2025-01-14',
    '2000',
    '350',
    '1800',
    'Lạc',
    'Ít muối',
    'Uống nước',
    'Bổ sung đạm',
  ]) {
    assert.ok(csv.includes(value));
  }
  assert.ok(
    csv
      .trimEnd()
      .split('\r\n')
      .every((line) => line.split(',').length === 8),
  );
});

test('safe filenames and Excel escaping apply to all cells', () => {
  for (const formula of ['=1+1', '+1', ' -2', '\t@x', '\u200b＝A1']) {
    const csv = planCsv(planReport('training', { name: formula, notes: 'A, "B"\nC' }));
    assert.ok(csv.includes(`"'${formula}"`));
    assert.ok(csv.includes('"A, ""B""\nC"'));
  }
  assert.equal(planReport('nutrition', { name: '../Đậu: / đỏ?.' }).filename, 'thuc-don-Đậu-đỏ');
  assert.equal(planReport('training', { name: '...' }).filename, 'giao-an');
});

test('print preview inserts untrusted values only as text and has a safe PDF title', (t) => {
  const nodes = [];
  const createElement = (tag) => {
    const node = { tag, append() {} };
    nodes.push(node);
    return node;
  };
  const document = {
    createElement,
    documentElement: {},
    head: createElement('head'),
    body: createElement('body'),
  };
  const print = t.mock.fn();
  globalThis.window = { open: () => ({ document, print, focus() {} }) };
  t.after(() => {
    delete globalThis.window;
  });
  const unsafe = '<img src=x onerror=alert(1)>';
  printPlan(planReport('training', { name: '../Tập', days: [{ exercises: [{ name: unsafe }] }] }));
  assert.equal(document.title, 'giao-an-Tập');
  assert.ok(nodes.some((node) => node.tag === 'td' && node.textContent === unsafe));
  assert.equal(print.mock.callCount(), 1);
});

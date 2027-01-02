#!/usr/bin/env node
// Sinh server/src/learning/lessons.json từ nguồn chuẩn shared/curriculum/lessons/*.js.
// Rust nhúng JSON này bằng include_str!; chạy lại sau mỗi lần sửa nội dung sách.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { LESSONS } from '../shared/curriculum/lessons/index.js';
import { MUSCLES } from '../shared/muscles/index.js';
import { HEALTH_CONDITIONS } from '../shared/health/conditions.js';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const outPath = path.join(ROOT, 'server', 'src', 'learning', 'lessons.json');
const payload = {
  lessons: LESSONS,
  muscleSlugs: Object.keys(MUSCLES),
  conditionKeys: HEALTH_CONDITIONS.map((c) => c.key),
};
const text = JSON.stringify(payload, null, 2);
const prev = fs.existsSync(outPath) ? fs.readFileSync(outPath, 'utf8') : '';
if (prev === text) {
  console.log(`Không đổi: ${path.relative(ROOT, outPath)} (${text.length} ký tự, ${LESSONS.length} bài)`);
} else {
  fs.writeFileSync(outPath, text, 'utf8');
  console.log(`Đã ghi ${path.relative(ROOT, outPath)}: ${LESSONS.length} bài, ${text.length} ký tự.`);
}

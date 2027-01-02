#!/usr/bin/env node
// Kiểm duyệt nội dung 6 cuốn sách (shared/curriculum/lessons/*.js).
// Phản ánh data_validate.rs (độ dài field, related refs, ảnh, quiz...) + các chuẩn chất lượng mới:
// văn giải thích đủ dài, thuật ngữ có def/example/aliases và mọi thuật ngữ đều khớp văn bản bài.
// Usage: node scripts/validate-book-content.mjs [anat phys nutr fit rehab case] [--slug=anat-1-1] [--quiet]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { LESSONS } from '../shared/curriculum/lessons/index.js';
import { MUSCLES } from '../shared/muscles/index.js';
import { HEALTH_CONDITIONS } from '../shared/health/conditions.js';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const IMAGES_DIR = path.join(ROOT, 'client', 'public', 'curriculum', 'images');
const MODULES = ['anat', 'phys', 'nutr', 'fit', 'rehab', 'case'];

const argv = process.argv.slice(2);
const slugFilter = (argv.find((a) => a.startsWith('--slug=')) || '').slice(7);
const quiet = argv.includes('--quiet');
const wanted = argv.filter((a) => MODULES.includes(a));
const mods = wanted.length ? wanted : MODULES;

const lens = (s) => [...String(s ?? '').trim()].length;
const words = (s) => String(s ?? '').trim().split(/\s+/).filter(Boolean).length;
const slugValid = (s) => {
  const p = String(s).split('-');
  return p.length === 3 && /^[a-z]+$/.test(p[0]) && /^\d+$/.test(p[1]) && /^\d+$/.test(p[2]);
};
const imageFileValid = (f) => {
  const m = /^([A-Za-z0-9_-]+)\.(png|jpe?g|svg|webp)$/i.exec(String(f || ''));
  return Boolean(m);
};
const urlLike = (s) => /^https?:\/\//.test(String(s || '')) && String(s).length <= 500;

const WORD = '[\\p{L}\\p{M}\\p{N}_]';
const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const normText = (s) =>
  String(s || '')
    .replace(/[–—]/g, '-')
    .replace(/[“”]/g, '"')
    .replace(/[‘’]/g, "'");

/** Các khoá tra cứu của một thuật ngữ: en, vi, aliases + biến thể tách "/" và trong ngoặc. */
export function termLookupKeys(term) {
  const out = [];
  const push = (k) => {
    const s = String(k || '').trim().replace(/\s+/g, ' ');
    if (s && !out.some((x) => x.toLowerCase() === s.toLowerCase())) out.push(s);
  };
  // Biến thể tự suy ra phải >= 5 ký tự hoặc có khoảng trắng (khớp bookTermKeys phía client).
  const auto = (k) => {
    const s = String(k || '').trim().replace(/\s+/g, ' ');
    if (s.length < 5 && !s.includes(' ')) return;
    push(s);
  };
  for (const raw of [term.en, term.vi, ...(Array.isArray(term.aliases) ? term.aliases : [])]) {
    const s = String(raw || '').trim();
    if (!s) continue;
    push(s);
    for (const part of s.split(/\s*[/;]\s*/)) auto(part);
    const open = s.indexOf('(');
    const close = s.indexOf(')', open + 1);
    if (open > 0) auto(s.slice(0, open));
    if (open >= 0 && close > open + 1) auto(s.slice(open + 1, close));
  }
  return out;
}

function countKey(normalizedText, key) {
  if (key.length < 3 && key !== 'i²' && key.toLowerCase() !== 'md') return 0;
  const re = new RegExp(`(?<!${WORD})${escapeRe(key)}(?!${WORD})`, 'giu');
  const m = normalizedText.match(re);
  return m ? m.length : 0;
}

function checkLesson(lesson, ctx) {
  const errors = [];
  const warnings = [];
  const err = (m) => errors.push(m);
  const warn = (m) => warnings.push(m);
  const slug = lesson.slug;

  if (!slugValid(slug)) err('slug không theo dạng module-chương-bài');
  if (ctx.seen.has(slug)) err('slug bị trùng');
  ctx.seen.add(slug);
  if (!MODULES.includes(lesson.module)) err(`module không hợp lệ: ${lesson.module}`);
  if (!(lesson.chapter >= 1 && lesson.chapter <= 20)) err('chapter ngoài 1-20');
  if (!Number.isInteger(lesson.chapter)) err('chapter phải là số nguyên');
  if (!(lens(lesson.chapterTitle) >= 1 && lens(lesson.chapterTitle) <= 160)) err('chapterTitle phải 1-160 ký tự');
  if (!(lesson.order >= 0 && lesson.order <= 99)) err('order ngoài 0-99');
  if (!(lens(lesson.title) >= 1 && lens(lesson.title) <= 200)) err('title phải 1-200 ký tự');
  if (!(lens(lesson.subtitle) >= 1 && lens(lesson.subtitle) <= 300)) err('subtitle phải 1-300 ký tự');
  if (!Number.isInteger(lesson.minutes) || !(lesson.minutes >= 2 && lesson.minutes <= 45)) err('minutes phải số nguyên 2-45');

  // Objectives
  if (!(lesson.objectives?.length >= 3 && lesson.objectives.length <= 6)) err('objectives phải 3-6 mục');
  (lesson.objectives || []).forEach((o, i) => {
    const n = lens(o);
    if (n < 4 || n > 300) err(`objectives[${i}] phải 4-300 ký tự (hiện ${n})`);
  });
  if ((lesson.objectives || []).length === 3) warn('objectives mới có 3 mục — nên 4-6 mục đo được');

  // Sections
  if (!(lesson.sections?.length >= 2 && lesson.sections.length <= 8)) err('sections phải 2-8 phần');
  if ((lesson.sections || []).length < 4) err(`chỉ có ${lesson.sections?.length} phần — cần tối thiểu 4 phần giải thích`);
  const declaredFiles = new Set((lesson.images || []).map((img) => img.file));
  let bodyWords = 0;
  (lesson.sections || []).forEach((sec, i) => {
    const tag = `section[${i + 1}] "${String(sec.heading || '').slice(0, 40)}"`;
    if (lens(sec.heading) < 1 || lens(sec.heading) > 160) err(`${tag}: heading phải 1-160 ký tự`);
    if (lens(sec.body) < 40) err(`${tag}: body quá ngắn`);
    const w = words(sec.body);
    bodyWords += w;
    if (w < 120) err(`${tag}: chỉ ${w} từ — mỗi phần cần >= 120 từ giải thích (mục tiêu 150-350)`);
    else if (w < 150) warn(`${tag}: ${w} từ — nên >= 150 từ`);
    if (w > 650) warn(`${tag}: ${w} từ — khá dài, cân nhắc tách phần`);
    if (sec.image) {
      if (!imageFileValid(sec.image)) err(`${tag}: tên file ảnh không hợp lệ`);
      if (!declaredFiles.has(sec.image)) err(`${tag}: dùng ảnh "${sec.image}" chưa khai báo trong images[]`);
    }
  });

  // Apply box / safety box
  const applyW = words(lesson.applyBox);
  if (lens(lesson.applyBox) < 40 || lens(lesson.applyBox) > 3000) err(`applyBox phải 40-3000 ký tự (hiện ${lens(lesson.applyBox)})`);
  if (applyW < 80) err(`applyBox chỉ ${applyW} từ — cần >= 100 từ hướng dẫn áp dụng (mục tiêu 140-260)`);
  else if (applyW < 110) warn(`applyBox ${applyW} từ — nên >= 130 từ`);
  if (lesson.safetyBox !== undefined && lesson.safetyBox !== null) {
    if (lens(lesson.safetyBox) < 20 || lens(lesson.safetyBox) > 3000) err(`safetyBox phải 20-3000 ký tự (hiện ${lens(lesson.safetyBox)})`);
  }
  bodyWords += applyW + words(lesson.safetyBox || '');

  if (bodyWords < 1200) err(`tổng thân bài + applyBox + safetyBox chỉ ${bodyWords} từ — cần >= 1200 (mục tiêu 1500-2400)`);
  else if (bodyWords < 1500) warn(`tổng ${bodyWords} từ — dưới mục tiêu 1500-2400 từ giải thích`);
  if (bodyWords > 3400) warn(`tổng ${bodyWords} từ — vượt 3400, cân nhắc gọn lại`);

  // Minutes
  const expectMin = Math.max(2, Math.round(bodyWords / 90));
  if (Math.abs(lesson.minutes - expectMin) > 7) err(`minutes=${lesson.minutes} lệch quá xa độ dài (~${bodyWords} từ → nên ~${expectMin} phút, ~90 từ/phút)`);
  else if (Math.abs(lesson.minutes - expectMin) > 4) warn(`minutes=${lesson.minutes}, ước tính ~${expectMin} phút cho ${bodyWords} từ`);

  // Terms
  const terms = lesson.terms || [];
  if (!(terms.length >= 3 && terms.length <= 16)) err(`terms phải 3-16 mục (hiện ${terms.length})`);
  if (terms.length < 8) err(`chỉ có ${terms.length} thuật ngữ — cần >= 8 thuật ngữ chuyên ngành có hover giải thích`);
  if (terms.length > 14) warn(`${terms.length} thuật ngữ — nhiều, cân nhắc gộp hoặc bỏ bớt cho gọn (tối đa 16)`);

  const plainText = normText(
    [
      lesson.title,
      lesson.subtitle,
      ...(lesson.objectives || []),
      ...(lesson.sections || []).flatMap((s) => [s.heading, s.body]),
      lesson.applyBox,
      lesson.safetyBox || '',
    ]
      .join('\n')
      .replace(/\*\*|\*|__|`|\[|\]|\(|\)/g, ' '),
  );
  const keyOwner = new Map();
  const termStats = [];
  terms.forEach((t, i) => {
    const tag = `terms[${i}] "${String(t.en || '?').slice(0, 32)}"`;
    if (lens(t.en) < 1 || lens(t.en) > 120) err(`${tag}: en phải 1-120 ký tự`);
    if (lens(t.vi) < 1 || lens(t.vi) > 160) err(`${tag}: vi phải 1-160 ký tự`);
    if (lens(t.def) < 80) err(`${tag}: def chỉ ${lens(t.def)} ký tự — cần >= 80 ký tự (2-3 câu giải thích)`);
    if (lens(t.def) > 800) err(`${tag}: def ${lens(t.def)} ký tự — tối đa 800`);
    if (t.example === undefined || lens(t.example) < 20) err(`${tag}: thiếu example (cần 1 câu ví dụ cụ thể >= 20 ký tự)`);
    if (lens(t.example) > 400) err(`${tag}: example ${lens(t.example)} ký tự — tối đa 400`);
    if (!Array.isArray(t.aliases) || t.aliases.length < 1) err(`${tag}: cần aliases (>= 1 cách viết khác xuất hiện trong bài)`);
    if (Array.isArray(t.aliases)) {
      if (t.aliases.length > 8) err(`${tag}: aliases tối đa 8 mục`);
      const seenAlias = new Set();
      t.aliases.forEach((a, j) => {
        const n = lens(a);
        if (n < 3) err(`${tag}: aliases[${j}] "${a}" quá ngắn (< 3 ký tự, matcher sẽ bỏ qua)`);
        if (n > 80) err(`${tag}: aliases[${j}] quá dài (> 80 ký tự)`);
        const lo = String(a).trim().toLowerCase();
        if (seenAlias.has(lo)) warn(`${tag}: alias "${a}" bị lặp`);
        seenAlias.add(lo);
      });
    }
    const keys = termLookupKeys(t);
    let hits = 0;
    let bestKey = '';
    for (const k of keys) {
      const c = countKey(plainText, normText(k));
      if (c > 0) {
        hits += c;
        if (!bestKey || k.length > bestKey.length) bestKey = k;
      }
      if (k.length >= 3) {
        const lo = k.toLowerCase();
        const prev = keyOwner.get(lo);
        if (prev !== undefined && prev !== i) {
          err(`${tag}: khoá "${k}" trùng với terms[${prev}] "${terms[prev].en}" — đổi alias/vi để tránh nhầm`);
        } else keyOwner.set(lo, i);
      }
    }
    if (hits === 0) {
      err(`${tag}: KHÔNG khớp chỗ nào trong văn bản bài (en/vi/aliases phải xuất hiện đúng cụm trong bài). Khoá đang có: ${keys.join(' | ')}`);
    }
    termStats.push({ en: t.en, hits, keys: keys.length });
  });

  // Quiz
  if (!(lesson.quiz?.length >= 4 && lesson.quiz.length <= 8)) err(`quiz phải 4-8 câu (hiện ${lesson.quiz?.length})`);
  (lesson.quiz || []).forEach((q, i) => {
    if (lens(q.q) < 8 || lens(q.q) > 500) err(`quiz[${i}].q phải 8-500 ký tự`);
    if (!Array.isArray(q.choices) || q.choices.length !== 4) err(`quiz[${i}] phải có đúng 4 lựa chọn`);
    else q.choices.forEach((c, j) => {
      if (lens(c) < 1 || lens(c) > 300) err(`quiz[${i}].choices[${j}] phải 1-300 ký tự`);
    });
    if (!Number.isInteger(q.answer) || q.answer < 0 || q.answer > 3) err(`quiz[${i}].answer phải số nguyên 0-3`);
    if (lens(q.explain) < 10 || lens(q.explain) > 800) err(`quiz[${i}].explain phải 10-800 ký tự`);
    else if (words(q.explain) < 14) warn(`quiz[${i}].explain ngắn (${words(q.explain)} từ) — nên giải thích vì sao đúng/sai`);
  });

  // Images
  if ((lesson.images || []).length > 8) err('images tối đa 8 ảnh');
  const usedImages = new Set((lesson.sections || []).map((s) => s.image).filter(Boolean));
  (lesson.images || []).forEach((img, i) => {
    const tag = `images[${i}] "${img.file}"`;
    if (!imageFileValid(img.file)) err(`${tag}: tên file không hợp lệ (chỉ a-z A-Z 0-9 _ - + đuôi png/jpg/jpeg/svg/webp)`);
    else if (!fs.existsSync(path.join(IMAGES_DIR, img.file))) err(`${tag}: thiếu file trong client/public/curriculum/images/${img.file}`);
    if (lens(img.caption) > 400) err(`${tag}: caption tối đa 400 ký tự`);
    if (lens(img.source) > 200) err(`${tag}: source tối đa 200 ký tự`);
    if (!urlLike(img.sourceUrl)) err(`${tag}: sourceUrl phải là URL http(s) hợp lệ (<=500 ký tự)`);
    if (lens(img.license) > 120) err(`${tag}: license tối đa 120 ký tự`);
    if (!usedImages.has(img.file)) warn(`${tag}: ảnh khai báo nhưng chưa gắn vào section nào (sẽ không hiển thị)`);
  });
  if (lesson.images?.length === 0) {
    // Không chặn cứng: chỉ nhắc ở cấp module.
  }

  // Sources
  if (!(lesson.sources?.length >= 1 && lesson.sources.length <= 8)) err(`sources phải 1-8 nguồn (hiện ${lesson.sources?.length})`);
  (lesson.sources || []).forEach((s, i) => {
    if (lens(s.label) < 1 || lens(s.label) > 200) err(`sources[${i}].label phải 1-200 ký tự`);
    if (!urlLike(s.url)) err(`sources[${i}].url phải http(s) <= 500 ký tự`);
    if (lens(s.license) > 120) err(`sources[${i}].license tối đa 120 ký tự`);
  });

  // Related refs
  for (const m of lesson.related?.muscles || []) {
    if (!MUSCLES[m]) err(`related.muscles chứa cơ không tồn tại: ${m}`);
  }
  for (const c of lesson.related?.conditions || []) {
    if (!HEALTH_CONDITIONS.some((x) => x.key === c)) err(`related.conditions chứa key không tồn tại: ${c}`);
  }

  return { errors, warnings, stats: { bodyWords, sections: lesson.sections?.length || 0, terms: terms.length, images: lesson.images?.length || 0, minutes: lesson.minutes, applyW } };
}

// ---------- run ----------
const seen = new Set();
let errCount = 0;
let warnCount = 0;
const perModule = {};
for (const mod of mods) {
  const lessons = LESSONS.filter((l) => l.module === mod && (!slugFilter || l.slug === slugFilter)).sort(
    (a, b) => a.chapter - b.chapter || a.order - b.order,
  );
  if (!lessons.length) {
    console.log(`[${mod}] không có bài nào${slugFilter ? ` khớp ${slugFilter}` : ''}`);
    continue;
  }
  perModule[mod] = { lessons: 0, words: [], terms: [], noImg: 0, pass: 0, total: lessons.length };
  for (const lesson of lessons) {
    const r = checkLesson(lesson, { seen });
    perModule[mod].lessons += 1;
    perModule[mod].words.push(r.stats.bodyWords);
    perModule[mod].terms.push(r.stats.terms);
    if (!r.stats.images) perModule[mod].noImg += 1;
    errCount += r.errors.length;
    warnCount += r.warnings.length;
    if (r.errors.length) {
      console.log(`\n✗ ${lesson.slug} — ${lesson.title} (${r.stats.bodyWords} từ, ${r.stats.terms} thuật ngữ, ${r.stats.images} ảnh, ${r.stats.minutes}′)`);
      r.errors.forEach((e) => console.log('   LỖI : ' + e));
      if (!quiet) r.warnings.forEach((w) => console.log('   CẢNH: ' + w));
    } else {
      perModule[mod].pass += 1;
      if (!quiet) {
        const warns = r.warnings.length ? ` | ${r.warnings.length} cảnh báo` : '';
        console.log(`✓ ${lesson.slug} — ${r.stats.bodyWords} từ, ${r.stats.sections} phần, ${r.stats.terms} thuật ngữ, ${r.stats.images} ảnh, ${r.stats.minutes}′ (ước ~${Math.round(r.stats.bodyWords / 90)}′), apply ${r.stats.applyW} từ${warns}`);
        r.warnings.forEach((w) => console.log('   CẢNH: ' + w));
      }
    }
  }
}

console.log('\n=== TỔNG HỢP ===');
for (const mod of mods) {
  const s = perModule[mod];
  if (!s) continue;
  const avg = (arr) => (arr.length ? Math.round(arr.reduce((a, b) => a + b, 0) / arr.length) : 0);
  console.log(
    `${mod.padEnd(5)} | đạt ${s.pass}/${s.total} bài | từ/bài TB ${avg(s.words)} (min ${Math.min(...s.words)}, max ${Math.max(...s.words)}) | thuật ngữ/bài TB ${(s.terms.reduce((a, b) => a + b, 0) / Math.max(1, s.terms.length)).toFixed(1)} | bài chưa có ảnh ${s.noImg}`,
  );
}
console.log(`\nTổng: ${errCount} lỗi, ${warnCount} cảnh báo.`);
if (errCount > 0) {
  console.log('=> CHƯA ĐẠT. Sửa hết lỗi (LỖI) rồi chạy lại.');
  process.exitCode = 1;
} else {
  console.log('=> ĐẠT YÊU CẦU KIỂM DUYỆT.');
}

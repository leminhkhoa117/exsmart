import assert from 'node:assert/strict';
import test from 'node:test';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { buildBookGlossary, bookTermKeys, createBookMatcher } from './bookGlossary.js';
import { remarkBookGlossary } from './remarkBookGlossary.js';

const TERMS = [
  {
    en: 'Flexion / Extension',
    vi: 'Gấp / duỗi',
    def: 'Gấp làm nhỏ góc khớp, duỗi mở góc khớp.',
    example: 'Bicep curl gồm gấp rồi duỗi khuỷu.',
    aliases: ['gấp khuỷu', 'duỗi khuỷu'],
  },
  {
    en: 'Sagittal plane',
    vi: 'Mặt phẳng mũi tên',
    def: 'Mặt phẳng dọc chia cơ thể thành trái và phải.',
    example: 'Squat diễn ra trên mặt phẳng này.',
    aliases: ['mặt phẳng dọc'],
  },
];

function render(md, glossary) {
  const plugins = [remarkGfm, [remarkBookGlossary, { match: createBookMatcher(glossary) }]];
  return renderToStaticMarkup(React.createElement(ReactMarkdown, { remarkPlugins: plugins }, md));
}

test('bookTermKeys tách biến thể dài, bỏ mảnh ngắn đơn lẻ', () => {
  const keys = bookTermKeys(TERMS[0]);
  assert.ok(keys.includes('Flexion'));
  assert.ok(keys.includes('Extension'));
  assert.ok(keys.includes('gấp khuỷu'));
  assert.ok(!keys.includes('gấp'), 'không tự tách "Gấp / duỗi" thành "gấp"');
  assert.ok(!keys.includes('duỗi'));
});

test('buildBookGlossary tạo key theo slug và đúng định dạng GlossaryText', () => {
  const glossary = buildBookGlossary('anat-1-1', TERMS);
  assert.deepEqual(
    glossary.map((g) => g.key),
    ['anat-1-1:0', 'anat-1-1:1'],
  );
  assert.equal(glossary[0].explanation, TERMS[0].def);
  assert.equal(glossary[0].example, TERMS[0].example);
  assert.ok(glossary[0].aliases.includes('gấp khuỷu'));
});

test('remarkBookGlossary chỉ bọc thuật ngữ, bỏ qua code/link và không bọc lặp lại', () => {
  const glossary = buildBookGlossary('demo-1-1', TERMS);
  const md = [
    'Mặt phẳng **Sagittal plane** chia cơ thể; `Sagittal plane` trong code và [Sagittal plane](https://example.test) thì không bọc.',
    '',
    '| Cột | Ý |',
    '| --- | --- |',
    '| **Flexion / Extension** | Gấp khuỷu rồi duỗi khuỷu |',
  ].join('\n');
  const html = render(md, glossary);
  assert.match(
    html,
    /<strong><span class="book-term" data-glossary-term="demo-1-1:1" role="button" tabindex="0">Sagittal plane<\/span><\/strong>/,
  );
  assert.equal((html.match(/data-glossary-term="demo-1-1:1"/g) || []).length, 1);
  assert.match(html, /<code>Sagittal plane<\/code>/);
  assert.match(html, /<a href="https:\/\/example\.test">Sagittal plane<\/a>/);
  // Mỗi thuật ngữ chỉ bọc 1 lần trong một khối markdown: cụm đầy đủ được bọc,
  // các lần nhắc lại bằng alias ("gấp khuỷu", "duỗi khuỷu") giữ nguyên chữ thường.
  assert.match(html, /data-glossary-term="demo-1-1:0"[^>]*>Flexion \/ Extension<\/span>/);
  assert.equal((html.match(/data-glossary-term="demo-1-1:0"/g) || []).length, 1);
  assert.match(html, /<td>Gấp khuỷu rồi duỗi khuỷu<\/td>/);
});

test('nội dung thuật ngữ được escape, không chèn HTML thô', () => {
  const glossary = buildBookGlossary('x-1-1', [
    { en: 'Bad <b>term</b>', vi: 'x', def: 'y', example: 'z', aliases: [] },
  ]);
  const html = render('Bad <b>term</b> xuất hiện ở đây.', glossary);
  assert.ok(!html.includes('<b>term</b>'));
  assert.ok(html.includes('&lt;b&gt;term&lt;/b&gt;'));
});

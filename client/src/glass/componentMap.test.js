import test from 'node:test';
import assert from 'node:assert/strict';
import { buttonVariant } from './componentMap.js';

function element(classes = [], closest = {}) {
  return {
    classList: { contains: (name) => classes.includes(name) },
    closest: (selector) => closest[selector] || null,
  };
}

test('nút primary giữ tinted kể cả khi nằm trong chrome', () => {
  const el = element(['btn-primary'], { '.app-header, .app-drawer': {} });
  assert.equal(buttonVariant(el, 'clear'), 'tinted');
});

test('nút icon trong top bar / drawer dùng clear thay vì tinted', () => {
  const el = element([], { '.app-header, .app-drawer': {} });
  assert.equal(buttonVariant(el, 'tinted'), 'clear');
});

test('nút ngoài chrome vẫn theo fallback của nhóm', () => {
  assert.equal(buttonVariant(element(), 'tinted'), 'tinted');
  assert.equal(buttonVariant(element(['btn-secondary']), 'tinted'), 'regular');
  assert.equal(buttonVariant(element(['btn-ghost']), 'tinted'), 'clear');
  assert.equal(buttonVariant(element(['btn-danger']), 'tinted'), 'tinted');
});

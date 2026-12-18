import test from 'node:test';
import assert from 'node:assert/strict';
import { LIQUID_COMPONENT_SELECTORS, buttonVariant } from './componentMap.js';

function element(classes = [], closest = {}) {
  return {
    classList: { contains: (name) => classes.includes(name) },
    closest: (selector) => closest[selector] || null,
  };
}

test('header của app và landing dùng chung nhóm kính, nút landing không bị coi là chrome', () => {
  const byKey = (key) => LIQUID_COMPONENT_SELECTORS.find((item) => item.key === key);
  assert.match(byKey('header').selector, /\.app-header/);
  assert.match(byKey('header').selector, /\.landing-header/);
  assert.doesNotMatch(byKey('chrome').selector, /\.landing-header/);
  assert.doesNotMatch(byKey('button').selector, /\.landing-header/);
  assert.match(byKey('button').selector, /\.app-header button/);
});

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

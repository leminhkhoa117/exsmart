import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import {
  normalizeGtin,
  validateGtin,
  isValidGtinChecksum,
  defaultGramsForProduct,
  scaleNutrients,
} from './barcode.js';

describe('normalizeGtin', () => {
  it('bỏ dấu gạch và khoảng trắng', () => {
    assert.equal(normalizeGtin('3017-6204 22003'), '3017620422003');
  });
});

describe('kiểm tra số kiểm tra GTIN', () => {
  it('chấp nhận EAN-13 đúng chuẩn (Nutella)', () => {
    assert.equal(isValidGtinChecksum('3017620422003'), true);
    assert.deepEqual(validateGtin('3017620422003').ok, true);
  });
  it('chấp nhận UPC-A đúng chuẩn (Coca-Cola)', () => {
    assert.equal(isValidGtinChecksum('049000050103'), true);
  });
  it('loại mã sai chữ số cuối', () => {
    assert.equal(isValidGtinChecksum('3017620422004'), false);
    assert.equal(validateGtin('3017620422004').ok, false);
  });
  it('loại mã quá ngắn/rỗng kèm thông điệp', () => {
    assert.match(validateGtin('123').message, /8, 12, 13 hoặc 14/);
    assert.match(validateGtin('').message, /Chưa có mã vạch/);
  });
});

describe('defaultGramsForProduct', () => {
  it('ưu tiên 1 khẩu phần', () => {
    assert.equal(defaultGramsForProduct({ serving: { amount: 30, unit: 'g' }, quantityGrams: 400 }), 30);
  });
  it('fallback 100 g khi không rõ khẩu phần (không mặc định cả gói)', () => {
    assert.equal(defaultGramsForProduct({ serving: null, quantityGrams: 400 }), 100);
    assert.equal(defaultGramsForProduct({ serving: null }), 100);
  });
});

describe('scaleNutrients', () => {
  it('quy đổi theo gam đã ăn và làm tròn 1 chữ số', () => {
    const scaled = scaleNutrients({ kcal: 539, proteinG: 6.3, carbsG: 57.5, fatG: 30.9 }, 15);
    assert.equal(scaled.calories, 80.9);
    assert.equal(scaled.proteinG, 0.9);
    assert.equal(scaled.carbsG, 8.6);
    assert.equal(scaled.fatG, 4.6);
  });
  it('gam trống/rỗng cho kết quả 0', () => {
    assert.equal(scaleNutrients({ kcal: 539 }, '').calories, 0);
  });
});

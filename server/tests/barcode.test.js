import { describe, it, expect } from 'vitest';
import {
  normalizeGtin,
  validateGtin,
  isValidGtinChecksum,
  parseQuantity,
  parseServing,
  normalizeOpenFoodFactsProduct,
} from '../src/services/foods/gtin.js';
import { foodFavoriteSchema } from '../src/validation/foods.js';

describe('GTIN', () => {
  it('chuẩn hoá bỏ ký tự không phải chữ số', () => {
    expect(normalizeGtin('3017-6204 22003')).toBe('3017620422003');
  });

  it('chấp nhận EAN-13 / UPC-A / GTIN-14 đúng check digit', () => {
    expect(isValidGtinChecksum('3017620422003')).toBe(true);
    expect(isValidGtinChecksum('049000050103')).toBe(true);
    expect(isValidGtinChecksum('00049000050103')).toBe(true);
  });

  it('loại mã sai check digit và độ dài lạ', () => {
    expect(isValidGtinChecksum('3017620422004')).toBe(false);
    expect(validateGtin('123').ok).toBe(false);
    expect(validateGtin('').ok).toBe(false);
  });
});

describe('parse khối lượng/khẩu phần', () => {
  it('đọc "400 g e" và đổi kg/cl/l', () => {
    expect(parseQuantity('400 g e')).toEqual({ amount: 400, unit: 'g' });
    expect(parseQuantity('1,5 kg')).toEqual({ amount: 1500, unit: 'g' });
    expect(parseQuantity('33 cl')).toEqual({ amount: 330, unit: 'ml' });
  });

  it('ưu tiên serving_size dạng text, fallback serving_quantity', () => {
    expect(parseServing({ serving_size: '30 g' })).toEqual({ amount: 30, unit: 'g' });
    expect(parseServing({ serving_quantity: 45 })).toEqual({ amount: 45, unit: 'g' });
    expect(parseServing({ serving_size_imported: '15 g (15)' })).toEqual({ amount: 15, unit: 'g' });
    expect(parseServing({})).toBeNull();
  });
});

describe('normalizeOpenFoodFactsProduct', () => {
  it('chuẩn hoá theo 100 g với energy-kcal_100g', () => {
    const product = normalizeOpenFoodFactsProduct(
      {
        product_name: 'Nutella',
        brands: 'Ferrero, Nutella',
        quantity: '400 g e',
        image_front_url: 'https://example.test/nutella.jpg',
        nutriments: {
          'energy-kcal_100g': 539,
          proteins_100g: 6.3,
          carbohydrates_100g: 57.5,
          fat_100g: 30.9,
        },
      },
      '3017620422003',
    );
    expect(product).toMatchObject({
      found: true,
      source: 'openfoodfacts',
      name: 'Nutella',
      brand: 'Ferrero',
      quantityGrams: 400,
      per100g: { kcal: 539, proteinG: 6.3, carbsG: 57.5, fatG: 30.9 },
    });
  });

  it('quy đổi kJ sang kcal khi thiếu energy-kcal_100g', () => {
    const product = normalizeOpenFoodFactsProduct(
      { product_name: 'X', nutriments: { energy_100g: 2252 } },
      '3017620422003',
    );
    expect(product.per100g.kcal).toBe(538.2);
  });

  it('thiếu tên hoặc thiếu năng lượng thì coi như chưa sẵn sàng (null)', () => {
    expect(normalizeOpenFoodFactsProduct({ nutriments: { energy_100g: 100 } }, '1')).toBeNull();
    expect(normalizeOpenFoodFactsProduct({ product_name: 'X', nutriments: {} }, '1')).toBeNull();
  });
});

describe('foodFavoriteSchema', () => {
  it('nhận món thường dùng hợp lệ kèm nguồn ai/barcode', () => {
    const parsed = foodFavoriteSchema.parse({
      name: 'Cơm gà xối mỡ',
      portion: '1 bát',
      calories: 650,
      proteinG: 35,
      source: 'ai',
    });
    expect(parsed.name).toBe('Cơm gà xối mỡ');
    expect(parsed.portion).toBe('1 bát');
    expect(parsed.source).toBe('ai');
  });

  it('mặc định portion rỗng, grams null, source manual', () => {
    const parsed = foodFavoriteSchema.parse({ name: 'Trứng luộc' });
    expect(parsed.portion).toBe('');
    expect(parsed.grams).toBeNull();
    expect(parsed.source).toBe('manual');
    expect(parsed.calories).toBe(0);
  });

  it('chặn tên rỗng, field lạ và số âm', () => {
    expect(() => foodFavoriteSchema.parse({ name: '  ' })).toThrow();
    expect(() => foodFavoriteSchema.parse({ name: 'X', calories: -1 })).toThrow();
    expect(() => foodFavoriteSchema.parse({ name: 'X', unknownField: 1 })).toThrow();
  });
});

describe('foodFavoriteSchema — bữa mẫu (kind=meal)', () => {
  it('nhận cả bữa gồm nhiều món', () => {
    const parsed = foodFavoriteSchema.parse({
      name: 'Mì cay + xúc xích',
      kind: 'meal',
      portion: '',
      source: 'ai',
      items: [
        { name: 'Mì ăn liền', portion: '1 vắt vừa', calories: 380, proteinG: 8, carbsG: 58, fatG: 13 },
        { name: 'Xúc xích tiệt trùng', portion: '2 miếng (35g)', grams: 35, calories: 95, proteinG: 4 },
      ],
    });
    expect(parsed.kind).toBe('meal');
    expect(parsed.items).toHaveLength(2);
    expect(parsed.items[1].grams).toBe(35);
  });

  it('bữa mẫu không có món con thì bị chặn', () => {
    expect(() => foodFavoriteSchema.parse({ name: 'Bữa trống', kind: 'meal', items: [] })).toThrow();
  });
});

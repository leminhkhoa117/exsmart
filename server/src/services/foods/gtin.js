/**
 * Tiền tố GTIN dùng chung cho tra cứu mã vạch thực phẩm.
 * Thuần hàm (không I/O) để test độc lập: chuẩn hoá mã, kiểm tra số kiểm tra
 * (check digit mod-10 của EAN-8/UPC-A/EAN-13/GTIN-14), parse khối lượng gói
 * và chuẩn hoá sản phẩm Open Food Facts về một shape duy nhất cho client.
 */

/** Giữ lại chữ số, bỏ dấu gạch/khoảng trắng mà máy quét/bàn phím hay chèn. */
export function normalizeGtin(input) {
  return String(input ?? '').replace(/\D/g, '');
}

/**
 * Kiểm tra check digit theo chuẩn GTIN: từ phải sang, nhân lần lượt 3,1,3,1…
 * cho các chữ số trước chữ số kiểm tra; tổng cộng phải chia hết cho 10.
 * Áp dụng chung cho EAN-8 (8), UPC-A (12), EAN-13 (13) và GTIN-14 (14).
 */
export function isValidGtinChecksum(code) {
  const digits = normalizeGtin(code);
  if (![8, 12, 13, 14].includes(digits.length)) return false;
  let sum = 0;
  for (let i = 0; i < digits.length - 1; i += 1) {
    const d = Number(digits[digits.length - 2 - i]);
    sum += d * (i % 2 === 0 ? 3 : 1);
  }
  const expected = (10 - (sum % 10)) % 10;
  return expected === Number(digits[digits.length - 1]);
}

/** Diễn giải kết quả validate kèm thông điệp tiếng Việt cho người dùng. */
export function validateGtin(input) {
  const code = normalizeGtin(input);
  if (!code) return { ok: false, code, message: 'Chưa có mã vạch.' };
  if (![8, 12, 13, 14].includes(code.length)) {
    return { ok: false, code, message: 'Mã vạch thường có 8, 12, 13 hoặc 14 chữ số.' };
  }
  if (!isValidGtinChecksum(code)) {
    return { ok: false, code, message: 'Mã vạch không đúng số kiểm tra — thử quét lại hoặc gõ kỹ hơn.' };
  }
  return { ok: true, code, message: '' };
}

const round1 = (v) => (Number.isFinite(v) ? Math.round(v * 10) / 10 : null);

function parseAmountUnit(text) {
  if (typeof text !== 'string') return null;
  // Ưu tiên mẫu "30 g", "1.5 kg", "330 ml"; chuỗi "6 x 33 cl" giữ nguyên null
  // vì khối lượng từng chai không suy ra được một cách chắc chắn.
  const m = text.toLowerCase().match(/(\d+(?:[.,]\d+)?)\s*(kg|g|ml|cl|l)\b/);
  if (!m) return null;
  const amount = Number(m[1].replace(',', '.'));
  if (!Number.isFinite(amount) || amount <= 0) return null;
  const unit = m[2];
  if (unit === 'kg') return { amount: amount * 1000, unit: 'g' };
  if (unit === 'cl') return { amount: amount * 10, unit: 'ml' };
  if (unit === 'l') return { amount: amount * 1000, unit: 'ml' };
  return { amount, unit };
}

/** Khối lượng toàn gói (g hoặc ml) từ chuỗi quantity kiểu "400 g e". */
export function parseQuantity(text) {
  return parseAmountUnit(text);
}

/** Khẩu phần mặc định; OFF v3 hay để ở serving_size_imported ("15 g (15)"). */
export function parseServing(product) {
  const fromText =
    parseAmountUnit(product?.serving_size) ||
    parseAmountUnit(product?.serving_size_imported);
  if (fromText) return fromText;
  const grams = Number(product?.serving_quantity);
  if (Number.isFinite(grams) && grams > 0) return { amount: grams, unit: 'g' };
  return null;
}

function energyKcalPer100g(nutriments) {
  const kcal = Number(nutriments?.['energy-kcal_100g']);
  if (Number.isFinite(kcal) && kcal >= 0) return round1(kcal);
  const kj = Number(nutriments?.energy_100g);
  if (Number.isFinite(kj) && kj >= 0) return round1(kj / 4.184);
  const value = Number(nutriments?.energy_value);
  const unit = String(nutriments?.energy_unit || '').toLowerCase();
  if (Number.isFinite(value) && value >= 0 && unit === 'kj') return round1(value / 4.184);
  if (Number.isFinite(value) && value >= 0 && unit === 'kcal') return round1(value);
  return null;
}

/**
 * Chuẩn hoá một sản phẩm Open Food Facts về shape dùng chung cho client.
 * Trả null khi thiếu tên hoặc thiếu năng lượng/100g — coi như chưa sẵn sàng
 * để nạp kcal và rơi sang luồng fallback ở client.
 */
export function normalizeOpenFoodFactsProduct(product, gtin) {
  if (!product || typeof product !== 'object') return null;
  const nutriments = product.nutriments || {};
  const kcal = energyKcalPer100g(nutriments);
  const name = String(product.product_name || product.generic_name || '').trim();
  if (!name || kcal === null) return null;
  const quantity = parseQuantity(product.quantity);
  return {
    found: true,
    source: 'openfoodfacts',
    gtin,
    name,
    brand: String(product.brands || '').split(',')[0]?.trim() || '',
    imageUrl: product.image_front_url || product.image_small_url || '',
    quantityText: String(product.quantity || '').trim(),
    quantityGrams: quantity && quantity.unit === 'g' ? quantity.amount : null,
    serving: parseServing(product),
    per100g: {
      kcal,
      proteinG: round1(Number(nutriments.proteins_100g)) ?? 0,
      carbsG: round1(Number(nutriments.carbohydrates_100g)) ?? 0,
      fatG: round1(Number(nutriments.fat_100g)) ?? 0,
    },
  };
}

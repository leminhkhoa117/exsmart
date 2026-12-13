/**
 * Hàm thuần cho luồng mã vạch phía client: chuẩn hoá GTIN người dùng quét/gõ,
 * kiểm tra số kiểm tra mod-10 và quy đổi dinh dưỡng theo 100 g sang lượng đã ăn.
 * Logic checksum khớp với server (services/foods/gtin.js).
 */

export function normalizeGtin(input) {
  return String(input ?? '').replace(/\D/g, '');
}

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

const round1 = (v) => Math.round((Number(v) || 0) * 10) / 10;

/**
 * Số gam mặc định nên điền sẵn: 1 khẩu phần nếu nhà sản xuất ghi (g/ml),
 * còn lại về 100 g — không mặc định cả gói vì hiếm khi ăn hết một gói/lọ.
 */
export function defaultGramsForProduct(product) {
  const serving = product?.serving;
  if (serving && Number(serving.amount) > 0 && (serving.unit === 'g' || serving.unit === 'ml')) {
    return Number(serving.amount);
  }
  return 100;
}

/** Quy đổi dinh dưỡng trên 100 g sang lượng đã ăn (gam), làm tròn 1 chữ số. */
export function scaleNutrients(per100g, grams) {
  const factor = (Number(grams) || 0) / 100;
  return {
    calories: round1((Number(per100g?.kcal) || 0) * factor),
    proteinG: round1((Number(per100g?.proteinG) || 0) * factor),
    carbsG: round1((Number(per100g?.carbsG) || 0) * factor),
    fatG: round1((Number(per100g?.fatG) || 0) * factor),
  };
}

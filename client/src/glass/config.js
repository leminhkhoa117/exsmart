/**
 * Thông số mặc định của vật liệu Liquid Glass.
 * Chỉnh ở đây sau khi đã thử bằng /glass-lab — không hard-code trong component.
 */
export const DEFAULT_GLASS_OPTICS = Object.freeze({
  bezel: 27,
  refraction: 50,
  dispersion: 0.1,
  ior: 1.5,
  profile: 'squircle',
  specular: 0.65,
  lightAngle: 0,
});

/** Nút nhỏ, icon button, chip: viền mỏng và lực khúc xạ nhẹ hơn. */
export const SMALL_GLASS_OPTICS = Object.freeze({
  bezel: 12,
  refraction: 16,
  dispersion: 0,
  specular: 0.6,
});

const HEADER_DISPERSION = 0.18;

/**
 * Thanh điều hướng ngang / header dính trên cùng: lens dày gần hết chiều cao
 * pill, khúc xạ mạnh, viền specular gắt và tán sắc RGB rõ ở mép kính.
 */
export const BAR_GLASS_OPTICS = Object.freeze({
  bezel: 28,
  refraction: 54,
  dispersion: HEADER_DISPERSION,
  specular: 1,
});

/**
 * Độ tán sắc RGB khi runtime Liquid cấu hình lại lens theo từng component.
 * Các nhóm khác giữ 0 để không tốn thêm filter; riêng header có viền cầu vồng
 * mảnh ở mép kính như kính lỏng.
 */
export const LENS_DISPERSION = Object.freeze({
  header: HEADER_DISPERSION,
});

/** Bottom navigation trên mobile. */
export const BOTTOM_NAV_GLASS_OPTICS = Object.freeze({
  bezel: 14,
  refraction: 20,
  dispersion: 0,
  specular: 0.5,
});

export const GLASS_PROFILES = Object.freeze(['squircle', 'circle']);

import { api, unwrap } from './client.js';

/** Tra cứu sản phẩm đóng gói theo mã vạch (GTIN/EAN/UPC) qua backend PT Brain. */
export const getBarcodeProduct = (gtin) =>
  api.get(`/foods/barcode/${encodeURIComponent(gtin)}`).then(unwrap);

// Món thường dùng: lưu món kèm khẩu phần để chọn lại nhanh ở các ngày sau.
export const listFavorites = () => api.get('/foods/favorites').then(unwrap);
export const saveFavorite = (payload) => api.post('/foods/favorites', payload).then(unwrap);
export const deleteFavorite = (id) => api.delete(`/foods/favorites/${id}`).then(unwrap);
export const markFavoriteUsed = (id) => api.post(`/foods/favorites/${id}/use`).then(unwrap);

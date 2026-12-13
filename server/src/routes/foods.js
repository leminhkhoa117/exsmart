import { Router } from 'express';
import { requireAuth } from '../middleware/auth.js';
import { barcodeLimiter } from '../middleware/rateLimit.js';
import { asyncHandler } from '../utils/asyncHandler.js';
import * as foods from '../controllers/foodController.js';

const router = Router();
router.use(requireAuth);

router.get('/barcode/:code', barcodeLimiter, asyncHandler(foods.getBarcode));
router.get('/favorites', asyncHandler(foods.listFavorites));
router.post('/favorites', barcodeLimiter, asyncHandler(foods.createFavorite));
router.post('/favorites/:id/use', asyncHandler(foods.useFavorite));
router.delete('/favorites/:id', asyncHandler(foods.deleteFavorite));

export default router;

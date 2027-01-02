import { SYSTEMS } from '../atlas/atlasData.js';

export const movementColors = {
  muscle: SYSTEMS.find(({ id }) => id === 'muscular').color,
  bone: SYSTEMS.find(({ id }) => id === 'skeletal').color,
  chinh: '#175de0',
  phu: '#ef9409',
};

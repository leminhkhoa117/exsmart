/**
 * Doodle art cho landing "sổ tay huấn luyện": mực đen run tay, tô màu phẳng,
 * sticker giấy, sparkles. Mỗi illustration là một module riêng trong ./art/
 * để dễ nâng cấp và kiểm chứng độc lập; file này giữ API công khai cũ.
 */

import { memo } from 'react';
import GymSceneImpl from './art/GymScene.jsx';
import StationDoc from './art/StationDoc.jsx';
import StationTinh from './art/StationTinh.jsx';
import StationDo from './art/StationDo.jsx';
import StationPlan from './art/StationPlan.jsx';
import FeatureReader from './art/FeatureReader.jsx';
import FeatureCalc from './art/FeatureCalc.jsx';
import FeatureNutrition from './art/FeatureNutrition.jsx';
import FeatureAtlas from './art/FeatureAtlas.jsx';
import FeatureLearn from './art/FeatureLearn.jsx';
import CurlArmDoodle from './art/CurlArmDoodle.jsx';
import StepShoeDoodle from './art/StepShoeDoodle.jsx';

const STATION_ART = {
  doc: StationDoc,
  tinh: StationTinh,
  do: StationDo,
  plan: StationPlan,
};

const FEATURE_ART = {
  reader: FeatureReader,
  calc: FeatureCalc,
  nutrition: FeatureNutrition,
  atlas: FeatureAtlas,
  learn: FeatureLearn,
  curlArm: CurlArmDoodle,
  stepShoe: StepShoeDoodle,
};

function StationArtBase({ type }) {
  const Art = STATION_ART[type] || StationPlan;
  return <Art />;
}

function FeatureArtGymBase({ type }) {
  const Art = FEATURE_ART[type] || FeatureLearn;
  return <Art />;
}

export const GymScene = memo(GymSceneImpl);
export const StationArt = memo(StationArtBase);
export const FeatureArtGym = memo(FeatureArtGymBase);

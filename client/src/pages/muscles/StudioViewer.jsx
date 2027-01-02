import { lazy, Suspense } from 'react';
import AddToProgramButton from '../training/AddToProgramButton.jsx';

const MovementLabPage = lazy(() => import('../movements/MovementLabPage.jsx'));

function exerciseAction(item) {
  return <AddToProgramButton key={item.id} item={item} />;
}

export default function StudioViewer({ tab, id, onSelect, onShowInAtlas }) {
  return (
    <Suspense fallback={<p role="status">Đang tải mô phỏng 3D…</p>}>
      <MovementLabPage
        kind={tab === 'movements' ? 'movement' : 'exercise'}
        urlId={id}
        onSelect={onSelect}
        onShowInAtlas={onShowInAtlas}
        renderExerciseAction={exerciseAction}
      />
    </Suspense>
  );
}

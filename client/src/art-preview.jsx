/**
 * Art Preview — sân kiểm chứng hình ảnh (chỉ dùng khi phát triển).
 *   /src/art-preview.html?id=<art-id>        một illustration lớn để chụp close-up
 *   /src/art-preview.html?view=icons&group=  bảng icon theo nhóm (nav|actions|domain)
 *   /src/art-preview.html?view=buttons       bảng nút StyleX + CSS bridge (sáng/tối)
 * File nằm trong src/ để container Vite (chỉ mount client/src) phục vụ được.
 */
import { createRoot } from 'react-dom/client';
import * as stylex from '@stylexjs/stylex';
import { sketchDark } from './styles/tokens.stylex.js';
import './index.css';
import { Button, Icon } from './components/ui.jsx';
import { ICON_GROUPS } from './components/uiIcons.jsx';
import { FeatureArtGym, GymScene, StationArt } from './pages/welcome/gymArt.jsx';
import ResearchDoodle from './components/research/ResearchDoodle.jsx';
import MasteryRing from './learning/MasteryRing.jsx';

const params = new URLSearchParams(window.location.search);
const view = params.get('view') || 'art';
const artId = params.get('id');
const groupId = params.get('group') || 'nav';
const INK = '#1e1d1b';
const PAPER = '#fbf7ec';
const CREAM = '#fffdf6';
const darkClass = stylex.props(sketchDark).className;

const ART = [
  { id: 'gym-scene', label: 'GymScene (hero 4 trạm)', width: 960, height: 330, node: <GymScene /> },
  { id: 'station-doc', label: 'StationArt · doc', width: 480, height: 240, node: <StationArt type="doc" /> },
  { id: 'station-tinh', label: 'StationArt · tinh', width: 480, height: 240, node: <StationArt type="tinh" /> },
  { id: 'station-do', label: 'StationArt · do', width: 480, height: 240, node: <StationArt type="do" /> },
  { id: 'station-plan', label: 'StationArt · plan', width: 480, height: 240, node: <StationArt type="plan" /> },
  { id: 'feature-reader', label: 'FeatureArtGym · reader', width: 480, height: 300, node: <FeatureArtGym type="reader" /> },
  { id: 'feature-calc', label: 'FeatureArtGym · calc', width: 480, height: 300, node: <FeatureArtGym type="calc" /> },
  { id: 'feature-nutrition', label: 'FeatureArtGym · nutrition', width: 480, height: 300, node: <FeatureArtGym type="nutrition" /> },
  { id: 'feature-atlas', label: 'FeatureArtGym · atlas', width: 480, height: 300, node: <FeatureArtGym type="atlas" /> },
  { id: 'feature-learn', label: 'FeatureArtGym · learn', width: 480, height: 300, node: <FeatureArtGym type="learn" /> },
  { id: 'feature-curl-arm', label: 'FeatureArtGym · curlArm', width: 480, height: 300, node: <FeatureArtGym type="curlArm" /> },
  { id: 'feature-step-shoe', label: 'FeatureArtGym · stepShoe', width: 480, height: 300, node: <FeatureArtGym type="stepShoe" /> },
];

function Stage({ children, width, height, bg = PAPER, style }) {
  return (
    <div
      id="art-stage"
      data-idle="run"
      style={{ width, height, background: bg, position: 'relative', overflow: 'hidden', ...style }}
    >
      {children}
    </div>
  );
}

function ArtSingle({ id }) {
  if (id === 'research-doodle') {
    return (
      <Stage width={760} height={320} style={{ padding: 24 }}>
        <div className="font-mono text-[11px] font-bold uppercase tracking-[0.14em] text-[#1e1d1b]/55">ResearchDoodle · 56 / 112 / 200 px</div>
        <div className="mt-5 flex items-end gap-8">
          <div className="grid h-[150px] w-[170px] place-items-center rounded-2xl border-2 border-[#1e1d1b] bg-[#fffdf6] text-[#1e1d1b]">
            <ResearchDoodle size={56} />
          </div>
          <div className="grid h-[190px] w-[230px] place-items-center rounded-2xl border-2 border-[#1e1d1b] bg-[#fffdf6] text-[#1e1d1b]">
            <ResearchDoodle size={112} />
          </div>
          <div className="grid h-[250px] w-[250px] place-items-center rounded-2xl border-2 border-[#1e1d1b] bg-[#ffd84d] text-[#1e1d1b]">
            <ResearchDoodle size={200} />
          </div>
        </div>
      </Stage>
    );
  }
  if (id === 'mastery-ring') {
    const rows = [
      ['Sáng', ''],
      ['Tối', 'dark ' + darkClass],
    ];
    return (
      <Stage width={920} height={760} style={{ padding: 24 }}>
        {rows.map(([title, cls]) => (
          <div
            key={title}
            className={cls + ' mb-4 rounded-2xl border-2 border-[#1e1d1b] p-4'}
            style={{ background: title === 'Tối' ? '#23201a' : CREAM, color: title === 'Tối' ? '#f3ecdb' : INK }}
          >
            <div className="mb-3 font-mono text-[11px] font-bold uppercase tracking-[0.14em] opacity-60">{title} · 46px (Curriculum)</div>
            <div className="flex flex-wrap items-center gap-x-7 gap-y-4">
              {[0, 34, 72, 100].map((v) => (
                <MasteryRing key={'s46-' + v} value={v} size={46} label={'Mastery ' + v} />
              ))}
            </div>
            <div className="mb-3 mt-5 font-mono text-[11px] font-bold uppercase tracking-[0.14em] opacity-60">{title} · 48px (Today) / 52px / 84px</div>
            <div className="flex flex-wrap items-center gap-x-7 gap-y-4">
              {[28, 48, 80].map((v) => (
                <MasteryRing key={'s52-' + v} value={v} size={v === 28 ? 48 : 52} label={'Mastery ' + v} />
              ))}
              <MasteryRing value={64} size={84} label="Mastery lớn" />
            </div>
          </div>
        ))}
      </Stage>
    );
  }
  const art = ART.find((a) => a.id === id);
  if (!art) {
    return (
      <Stage width={720} height={200} style={{ padding: 24 }}>
        <p className="font-mono text-sm">Không có art id: {String(id)}</p>
      </Stage>
    );
  }
  return (
    <Stage width={art.width} height={art.height}>
      {art.node}
    </Stage>
  );
}

function ArtGallery() {
  return (
    <div id="art-stage" data-idle="run" style={{ width: 1520, padding: 28, background: PAPER, color: INK }}>
      <h1 className="mb-5 text-2xl font-black uppercase">Art gallery</h1>
      <div className="mb-6 rounded-[22px] border-2 border-[#1e1d1b] bg-[#fffdf6] p-4 shadow-[5px_5px_0_#1e1d1b]">
        <div className="mb-3 font-mono text-[11px] font-bold uppercase tracking-[0.14em] opacity-60">gym-scene</div>
        <div className="relative" style={{ width: 960, height: 330 }}>
          <GymScene />
        </div>
      </div>
      <div className="grid grid-cols-3 gap-5">
        {ART.slice(1).map((art) => (
          <div key={art.id} className="rounded-[18px] border-2 border-[#1e1d1b] bg-[#fffdf6] p-3 shadow-[4px_4px_0_#1e1d1b]">
            <div className="mb-2 font-mono text-[10.5px] font-bold uppercase tracking-[0.12em] opacity-60">{art.label}</div>
            <div className="relative mx-auto" style={{ width: 440, height: art.height * (440 / art.width) }}>
              {art.node}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

function IconCell({ name }) {
  return (
    <div className="flex items-center gap-3 rounded-2xl border-2 border-[#1e1d1b]/15 bg-[#fffdf6] px-3 py-3">
      <div
        className="grid h-[86px] w-[86px] shrink-0 place-items-center rounded-2xl border-2 border-[#1e1d1b] bg-[#ffd84d] text-[#1e1d1b]"
        style={{ boxShadow: '3px 3px 0 #1e1d1b' }}
      >
        <Icon name={name} className="h-14 w-14" />
      </div>
      <div className="min-w-0 flex-1">
        <div className="truncate font-mono text-[11px] font-bold">{name}</div>
        <div className="mt-2 flex items-center gap-4 text-[#1e1d1b]">
          <Icon name={name} className="h-7 w-7" />
          <Icon name={name} className="h-5 w-5" />
          <Icon name={name} className="h-4 w-4" />
          <Icon name={name} className="h-3.5 w-3.5" />
          <span className={'dark ' + darkClass}>
            <span className="grid h-9 w-9 place-items-center rounded-lg border-2 border-[#f3ecdb] bg-[#23201a] text-[#f3ecdb]">
              <Icon name={name} className="h-5 w-5" />
            </span>
          </span>
        </div>
      </div>
    </div>
  );
}

function IconSheet({ group }) {
  const groups = group === 'all' ? ICON_GROUPS : ICON_GROUPS.filter((g) => g.id === group);
  const missing = groups.length === 0;
  if (missing) return <div id="art-stage">Unknown group {group}</div>;
  const sectionWidth = groups.length > 1 || group === 'all' ? 1480 : 980;
  return (
    <div id="art-stage" style={{ width: sectionWidth, padding: 26, background: PAPER, color: INK }}>
      {groups.map((g) => (
        <section key={g.id} id={'icons-' + g.id} className={groups.length > 1 && g.id !== groups[0].id ? 'mt-6' : ''}>
          <div className="mb-3 flex items-baseline justify-between">
            <h2 className="text-[20px] font-black uppercase">{g.title}</h2>
            <span className="font-mono text-[11px] font-bold uppercase tracking-[0.12em] opacity-55">{Object.keys(g.icons).length} icon · 56 / 28 / 20 / 16 / 14 px · nền tối</span>
          </div>
          <div className="grid grid-cols-3 gap-3">
            {Object.keys(g.icons).map((name) => (
              <IconCell key={name} name={name} />
            ))}
          </div>
        </section>
      ))}
    </div>
  );
}

function ButtonSample({ children }) {
  return <div className="flex flex-wrap items-center gap-3">{children}</div>;
}

function ButtonsSheet() {
  const sharedLight = (
    <ButtonSample>
      <Button variant="primary">Lưu thay đổi</Button>
      <Button variant="secondary">Hủy</Button>
      <Button variant="danger">Xóa vĩnh viễn</Button>
      <Button variant="ghost">Bỏ qua</Button>
      <Button variant="primary" size="sm">+ Thêm set</Button>
      <Button variant="secondary" size="sm">Xuất CSV</Button>
      <Button variant="primary" disabled>Đang lưu…</Button>
      <Button variant="primary"><Icon name="plus" className="h-4 w-4" /> Ghi bữa ăn</Button>
      <Button variant="secondary"><Icon name="search" className="h-4 w-4" /> Tìm bài báo</Button>
      <Button variant="danger" size="sm"><Icon name="trash" className="h-4 w-4" /> Xóa</Button>
    </ButtonSample>
  );
  const cssLight = (
    <ButtonSample>
      <button type="button" className="btn-primary">Lưu thay đổi</button>
      <button type="button" className="btn-secondary">Hủy</button>
      <button type="button" className="btn-danger">Xóa vĩnh viễn</button>
      <button type="button" className="btn-ghost">Bỏ qua</button>
      <button type="button" className="btn-primary btn-sm">+ Thêm set</button>
      <button type="button" className="btn-secondary btn-sm">Xuất CSV</button>
      <button type="button" className="btn-primary" disabled>Đang lưu…</button>
      <button type="button" className="btn-primary"><Icon name="plus" className="h-4 w-4" /> Ghi bữa ăn</button>
      <button type="button" className="btn-secondary"><Icon name="search" className="h-4 w-4" /> Tìm bài báo</button>
      <button type="button" className="btn-danger btn-sm"><Icon name="trash" className="h-4 w-4" /> Xóa</button>
      <button type="button" className="sketch-btn bg-[#ffd84d] px-4 py-2 text-[12px] font-black uppercase tracking-wide text-[#1e1d1b]">Tạm dừng</button>
    </ButtonSample>
  );
  const sharedDark = (
    <div className={'dark ' + darkClass} style={{ background: '#23201a', color: '#f3ecdb', padding: 20, borderRadius: 18 }}>
      {sharedLight}
    </div>
  );
  const cssDark = (
    <div className="dark" style={{ background: '#23201a', color: '#f3ecdb', padding: 20, borderRadius: 18 }}>
      {cssLight}
    </div>
  );
  return (
    <div id="art-stage" style={{ width: 1240, padding: 28, background: PAPER, color: INK }}>
      <section id="buttons-shared">
        <h2 className="text-[20px] font-black uppercase">Button · StyleX (ui.jsx)</h2>
        <p className="mb-3 mt-1 font-mono text-[11px] font-bold uppercase tracking-[0.12em] opacity-55">variant: primary / secondary / danger / ghost · size sm · disabled · có icon</p>
        <div className="rounded-[18px] border-2 border-[#1e1d1b] bg-[#fffdf6] p-5">{sharedLight}</div>
      </section>
      <section id="buttons-css" className="mt-7">
        <h2 className="text-[20px] font-black uppercase">Button · CSS bridge (.btn-* / .sketch-btn)</h2>
        <p className="mb-3 mt-1 font-mono text-[11px] font-bold uppercase tracking-[0.12em] opacity-55">dùng ở LibraryPage, Calculators, BodyLog, Learning, JourneyMap…</p>
        <div className="rounded-[18px] border-2 border-[#1e1d1b] bg-[#fffdf6] p-5">{cssLight}</div>
      </section>
      <section id="buttons-dark" className="mt-7">
        <h2 className="text-[20px] font-black uppercase">Dark mode</h2>
        <div className="mt-3 grid grid-cols-2 gap-4">
          {sharedDark}
          {cssDark}
        </div>
      </section>
    </div>
  );
}

function App() {
  if (view === 'icons') return <IconSheet group={groupId} />;
  if (view === 'buttons') return <ButtonsSheet />;
  if (artId) return <ArtSingle id={artId} />;
  return <ArtGallery />;
}

createRoot(document.getElementById('root')).render(<App />);

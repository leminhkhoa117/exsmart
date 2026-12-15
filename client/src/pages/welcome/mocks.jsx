import { memo } from 'react';
import { Icon } from '../../components/ui.jsx';
import { StationArt } from './gymArt.jsx';

/**
 * The du lieu kieu so tay: giay kem, vien muc, to mau phang, minh hoa doodle
 * o dau the. So lieu mau giu nguyen, badge "Du lieu mau" mau do.
 */

const INK = '#1e1d1b';

function MockShell({ icon, kicker, badge = 'Dữ liệu mẫu', art, children }) {
  return (
    <div className="overflow-hidden rounded-[18px] border-2 border-[#1e1d1b] bg-[#fffdf6] text-[#1e1d1b] shadow-[3px_3px_0_rgba(30,29,27,0.9)]">
      <div className="flex items-center justify-between gap-2 border-b-2 border-[#1e1d1b]/15 px-3.5 py-2.5">
        <div className="flex min-w-0 items-center gap-2.5">
          <span className="grid h-8 w-8 shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#ffd84d] text-[#1e1d1b]">
            <Icon name={icon} className="h-4 w-4" />
          </span>
          <span className="truncate font-mono text-[10.5px] font-bold uppercase tracking-[0.1em] text-[#1e1d1b]/60">
            {kicker}
          </span>
        </div>
        <span className="shrink-0 rounded-full border-2 border-[#1e1d1b] bg-[#ff6b5a] px-2 py-0.5 font-mono text-[10px] font-bold uppercase tracking-[0.05em] text-[#1e1d1b]">
          {badge}
        </span>
      </div>
      <div className="h-28 px-3 pt-2" aria-hidden="true">
        <StationArt type={art} />
      </div>
      <div className="p-3.5 pt-1">{children}</div>
    </div>
  );
}

function Row({ label, value, unit, last }) {
  const divider = last ? '' : 'border-b border-dashed border-[#1e1d1b]/20';
  return (
    <div className={'flex items-baseline justify-between gap-3 px-0.5 py-2 ' + divider}>
      <span className="font-mono text-[10.5px] font-bold uppercase tracking-[0.08em] text-[#1e1d1b]/60">{label}</span>
      <span className="font-mono text-[15px] font-bold tabular-nums text-[#1e1d1b]">
        {value}
        {unit && <span className="ml-1 font-sans text-[11px] font-medium text-[#1e1d1b]/60">{unit}</span>}
      </span>
    </div>
  );
}

function ResearchMockBase() {
  return (
    <MockShell icon="book" kicker="Nghiên cứu / Reader" badge="AI tóm tắt" art="doc">
      <h4 className="text-[16px] font-black leading-snug text-[#1e1d1b]">Volume &amp; hypertrophy: meta-analysis</h4>
      <p className="mt-0.5 font-mono text-[10.5px] uppercase tracking-[0.08em] text-[#1e1d1b]/60">12 nguồn · PubMed / PMC · Open access</p>
      <p className="mt-2 text-[12.5px] leading-relaxed text-[#1e1d1b]/75">
        10–20 set/nhóm cơ/tuần cho hypertrophy; tăng dần volume và giữ kỹ thuật.
      </p>
      <div className="mt-2.5 h-2 overflow-hidden rounded-full border border-[#1e1d1b] bg-[#fbf7ec]">
        <span className="research-scan idle-loop block h-full w-1/3 rounded-full bg-[#ff6b5a]" />
      </div>
      <p className="mt-1.5 font-mono text-[10.5px] text-[#1e1d1b]/60">Đang đối chiếu số liệu với bài gốc…</p>
    </MockShell>
  );
}

function CalculatorMockBase() {
  return (
    <MockShell icon="calculator" kicker="Tính chỉ số / Cùng một hồ sơ" art="tinh">
      <Row label="1RM" value="100" unit="kg" />
      <Row label="TDEE" value="2.450" unit="kcal/ngày" />
      <Row label="% mỡ · US Navy" value="18,2" unit="%" />
      <Row label="FFMI" value="21,4" unit="kg/m²" last />
      <p className="mt-2 border-t border-dashed border-[#1e1d1b]/20 pt-2 font-mono text-[10.5px] text-[#1e1d1b]/60">
        Công thức tính bằng code — AI chỉ giải thích kết quả.
      </p>
    </MockShell>
  );
}

function TrackingMockBase() {
  return (
    <MockShell icon="activity" kicker="Theo dõi / MA7" art="do">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="font-mono text-[10.5px] font-bold uppercase tracking-[0.08em] text-[#1e1d1b]/60">Cân nặng · MA7</p>
          <p className="mt-1 font-mono text-[28px] font-bold leading-none tabular-nums tracking-[-0.04em] text-[#1e1d1b]">
            72,4
            <span className="ml-1 font-sans text-[12px] font-medium text-[#1e1d1b]/60">kg</span>
          </p>
        </div>
        <span className="rounded-full border-2 border-[#1e1d1b] bg-[#fffdf6] px-2 py-1 font-mono text-[9.5px] font-bold uppercase tracking-[0.04em] text-[#1e1d1b]">
          MA7 · −0,3 kg/tuần
        </span>
      </div>
      <svg viewBox="0 0 460 70" preserveAspectRatio="none" className="mt-3 h-12 w-full" fill="none" aria-hidden="true">
        <path d="M0 54 C 40 50, 70 42, 110 46 S 170 34, 220 38 S 280 24, 330 28 S 400 14, 460 10 L460 70 L0 70 Z" fill="#ffd84d" fillOpacity="0.45" />
        <path d="M0 54 C 40 50, 70 42, 110 46 S 170 34, 220 38 S 280 24, 330 28 S 400 14, 460 10" stroke={INK} strokeWidth="2.8" strokeLinecap="round" pathLength="100" strokeDasharray="100" className="idle-loop gym-drawline" />
      </svg>
      <div className="mt-1 border-t border-dashed border-[#1e1d1b]/20">
        <Row label="Volume tuần" value="14" unit="set" />
        <Row label="Giấc ngủ" value="7h 20" unit="/ đêm" last />
      </div>
    </MockShell>
  );
}

function PlanMockBase() {
  const days = ['T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'CN'];
  const exercises = [
    ['Back squat', '4 × 6', '120 kg'],
    ['Romanian deadlift', '3 × 8', '90 kg'],
    ['Barbell row', '3 × 10', '60 kg'],
  ];
  return (
    <MockShell icon="dumbbell" kicker="Giáo án / Tuần 4" art="plan">
      <div className="flex items-center justify-between gap-2">
        <p className="font-mono text-[10.5px] font-bold uppercase tracking-[0.08em] text-[#1e1d1b]/60">Lịch tuần</p>
        <span className="font-mono text-[10.5px] uppercase tracking-[0.08em] text-[#1e1d1b]/60">Upper / Lower</span>
      </div>
      <div className="mt-2 grid grid-cols-7 gap-1.5" aria-hidden="true">
        {days.map((day, index) =>
          index === 2 ? (
            <span key={day} className="grid h-8 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#ffd84d] font-mono text-[10.5px] font-black text-[#1e1d1b]">
              {day}
            </span>
          ) : (
            <span key={day} className="grid h-8 place-items-center rounded-full border-2 border-[#1e1d1b]/35 font-mono text-[10.5px] font-bold text-[#1e1d1b]/55">
              {day}
            </span>
          ),
        )}
      </div>
      <div className="mt-2.5 border-t border-dashed border-[#1e1d1b]/20">
        {exercises.map(([name, sets, load], index) => {
          const divider = index < exercises.length - 1 ? 'border-b border-dashed border-[#1e1d1b]/15 ' : '';
          return (
            <div key={name} className={divider + 'flex items-center justify-between gap-2 py-2'}>
              <div className="min-w-0">
                <p className="truncate text-[12.5px] font-bold text-[#1e1d1b]">{name}</p>
                <p className="font-mono text-[10.5px] text-[#1e1d1b]/60">{sets}</p>
              </div>
              <span className="shrink-0 font-mono text-[12.5px] font-bold tabular-nums text-[#1e1d1b]">{load}</span>
            </div>
          );
        })}
      </div>
    </MockShell>
  );
}

export const ResearchMock = memo(ResearchMockBase);
export const CalculatorMock = memo(CalculatorMockBase);
export const TrackingMock = memo(TrackingMockBase);
export const PlanMock = memo(PlanMockBase);

import {
  Area,
  CartesianGrid,
  ComposedChart,
  Line,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import { formatDateKey } from '../lib/date.js';
import { formatNumber } from '../lib/format.js';

function ChartTooltip({ active, payload, label }) {
  if (!active || !payload?.length) return null;
  const seen = new Set();
  const rows = payload.filter((entry) => {
    if (seen.has(entry.dataKey)) return false;
    seen.add(entry.dataKey);
    return true;
  });
  const dateKey = payload[0]?.payload?.dateKey;
  return (
    <div className="rounded-[16px] border-2 border-[#1e1d1b] bg-[#fffdf6] px-3 py-2 text-[11px] text-[#1e1d1b] shadow-[3px_3px_0_#1e1d1b] dark:border-[#f3ecdb] dark:bg-[#23201a] dark:text-[#f3ecdb] dark:shadow-[3px_3px_0_rgba(0,0,0,0.9)]">
      <p className="mb-1 font-mono text-[11px] uppercase tracking-[0.08em] text-slate-500 dark:text-slate-400">
        {dateKey ? formatDateKey(dateKey, true) : label || '—'}
      </p>
      {rows.map((entry) => (
        <p key={entry.dataKey} className="flex items-center gap-2 text-slate-500 dark:text-slate-400">
          <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: entry.color }} />
          {entry.name}:{' '}
          <span className="num font-medium text-slate-800 dark:text-slate-100">
            {formatNumber(entry.value, 1)} kg
          </span>
        </p>
      ))}
    </div>
  );
}

export default function WeightChart({ data = [], height = 280 }) {
  const chartData = data.map((d) => ({ ...d, label: formatDateKey(d.dateKey) }));

  if (!chartData.length) {
    return (
      <div className="relative flex h-[248px] flex-col items-center justify-center overflow-hidden rounded-[16px] border-2 border-dashed border-[rgba(30,29,27,0.28)] bg-[rgba(244,237,217,0.6)] px-4 text-center dark:border-[rgba(243,236,219,0.24)] dark:bg-[rgba(44,40,32,0.5)]">
        <svg
          viewBox="0 0 360 90"
          className="h-16 w-64 text-[rgba(30,29,27,0.35)] dark:text-[rgba(243,236,219,0.32)]"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.6"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M12 72h336" strokeDasharray="2 5" opacity="0.45" />
          <path d="M24 58c34-4 52-24 88-20s54 18 92-6 64-20 132-12" />
          <path
            d="M24 62c42-6 68-14 114-14s76-6 198-20"
            style={{ stroke: 'rgb(var(--ts-warn-500))' }}
            strokeDasharray="4 4"
            opacity="0.7"
          />
          <circle cx="112" cy="38" r="3" fill="currentColor" />
          <circle cx="204" cy="32" r="3" fill="currentColor" />
          <circle cx="336" cy="20" r="3" fill="currentColor" />
        </svg>
        <p className="mt-2 text-[12.5px] font-medium text-slate-700 dark:text-slate-200">
          Chưa có dữ liệu cân nặng để vẽ biểu đồ
        </p>
        <p className="mt-0.5 max-w-sm text-[11.5px] text-slate-500 dark:text-slate-400">
          Nhập cân nặng đầu tiên ở ô “Ghi nhanh” bên cạnh để bắt đầu theo dõi đường trung bình trượt 7 ngày (MA7).
        </p>
      </div>
    );
  }

  return (
    <div>
      <div className="mb-2 flex flex-wrap items-center justify-end gap-4 font-mono text-[11px] text-slate-500 dark:text-slate-400">
        <span className="inline-flex items-center gap-1.5">
          <span
            className="h-2 w-2 rounded-full border border-[#1e1d1b] dark:border-[#f3ecdb]"
            style={{ backgroundColor: 'var(--ts-accent-live)' }}
          />
          Cân nặng ngày
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-0.5 w-3.5 border-t-2 border-dashed border-ochre-700 dark:border-ochre-300" />
          TB 7 ngày (MA7)
        </span>
      </div>
      <div style={{ width: '100%', height }}>
        <ResponsiveContainer>
          <ComposedChart data={chartData} margin={{ top: 8, right: 8, bottom: 0, left: 0 }}>
            <defs>
              <linearGradient id="weightAreaFill" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" style={{ stopColor: 'var(--ts-accent-live)', stopOpacity: 0.2 }} />
                <stop offset="95%" style={{ stopColor: 'var(--ts-accent-live)', stopOpacity: 0 }} />
              </linearGradient>
            </defs>
            <CartesianGrid
              strokeDasharray="2 4"
              stroke="currentColor"
              className="text-[rgba(30,29,27,0.14)] dark:text-[rgba(243,236,219,0.12)]"
              vertical={false}
            />
            <XAxis
              dataKey="label"
              tick={{ fontSize: 11, fill: 'currentColor', fontFamily: 'var(--ts-font-mono)' }}
              className="text-slate-500 dark:text-slate-400"
              tickLine={false}
              axisLine={false}
              minTickGap={28}
            />
            <YAxis
              domain={['dataMin - 1', 'dataMax + 1']}
              tick={{ fontSize: 11, fill: 'currentColor', fontFamily: 'var(--ts-font-mono)' }}
              className="text-slate-500 dark:text-slate-400"
              tickLine={false}
              axisLine={false}
              width={44}
              tickFormatter={(v) => formatNumber(v, 1)}
            />
            <Tooltip content={<ChartTooltip />} cursor={{ stroke: 'rgb(var(--ts-ink-400))', strokeDasharray: '2 3' }} />
            <Area
              type="monotone"
              dataKey="weightKg"
              name="Cân nặng"
              stroke="none"
              fill="url(#weightAreaFill)"
              tooltipType="none"
            />
            <Line
              type="monotone"
              dataKey="weightKg"
              name="Cân nặng"
              className="chart-accent"
              stroke="currentColor"
              strokeWidth={2.2}
              dot={chartData.length <= 14 ? { r: 2.5, fill: 'currentColor', strokeWidth: 0 } : false}
              activeDot={{ r: 4, strokeWidth: 0, fill: 'currentColor' }}
            />
            <Line
              type="monotone"
              dataKey="ma7"
              name="Trung bình 7 ngày"
              className="text-ochre-700 dark:text-ochre-300"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeDasharray="5 4"
              dot={false}
            />
          </ComposedChart>
        </ResponsiveContainer>
      </div>
    </div>
  );
}

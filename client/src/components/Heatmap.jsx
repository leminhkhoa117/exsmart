import clsx from 'clsx';
import { lastNDays } from '../lib/date.js';
import { formatNumber } from '../lib/format.js';

export default function Heatmap({ logs = [], weeks = 8 }) {
  const map = new Map(logs.map((l) => [l.dateKey, l.weightKg]));
  const days = lastNDays(weeks * 7);
  const columns = [];
  for (let i = 0; i < days.length; i += 7) columns.push(days.slice(i, i + 7));
  const today = days.at(-1);
  const loggedCount = days.filter((key) => map.has(key)).length;

  return (
    <div>
      <div
        className="grid gap-1.5 sm:gap-2"
        style={{ gridTemplateColumns: `repeat(${columns.length}, minmax(0, 1fr))` }}
      >
        {columns.map((week, wi) => (
          <div key={wi} className="flex flex-col gap-1.5">
            <span className="font-mono text-[11px] text-slate-500 dark:text-slate-400">
              {week[0]?.slice(8, 10)}/{week[0]?.slice(5, 7)}
            </span>
            <div className="grid grid-cols-1 gap-1">
              {week.map((key) => {
                const weight = map.get(key);
                const isToday = key === today;
                return (
                  <div
                    key={key}
                    title={weight ? `${key}: ${formatNumber(weight, 1)} kg` : `${key}: chưa nhập`}
                    className={clsx(
                      'h-4 w-full rounded-sm border transition-transform hover:scale-105',
                      weight
                        ? 'border-[#1e1d1b] bg-[#9bd770] dark:border-[#f3ecdb] dark:bg-[#9bd770]'
                        : 'border-[rgba(30,29,27,0.35)] bg-[#f4edd9] dark:border-[rgba(243,236,219,0.28)] dark:bg-[#2c2820]',
                      isToday &&
                        'ring-2 ring-[#1e1d1b] ring-offset-1 ring-offset-[#fffdf6] dark:ring-[#ffd84d] dark:ring-offset-[#23201a]',
                    )}
                  />
                );
              })}
            </div>
          </div>
        ))}
      </div>
      <div className="mt-3.5 flex flex-wrap items-center justify-between gap-2 border-t-2 border-dashed border-[rgba(30,29,27,0.22)] pt-2.5 font-mono text-[11px] uppercase tracking-[0.06em] text-slate-500 dark:border-[rgba(243,236,219,0.26)] dark:text-slate-400">
        <span>
          {loggedCount}/{days.length} ngày có số liệu ({weeks} tuần)
        </span>
        <span className="flex items-center gap-1.5 normal-case tracking-normal">
          Chưa nhập
          <span className="h-2.5 w-2.5 rounded-sm border border-[rgba(30,29,27,0.35)] bg-[#f4edd9] dark:border-[rgba(243,236,219,0.28)] dark:bg-[#2c2820]" />
          <span className="h-2.5 w-2.5 rounded-sm border border-[#1e1d1b] bg-[#9bd770] dark:border-[#f3ecdb] dark:bg-[#9bd770]" />
          Đã nhập
        </span>
      </div>
    </div>
  );
}

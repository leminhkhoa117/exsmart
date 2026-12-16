import * as stylex from '@stylexjs/stylex';

/**
 * Token Sketchbook (trang giới thiệu) đóng gói thành StyleX variables.
 * Mặc định = sáng; `sketchDark` là createTheme() ghi đè cho chế độ tối
 * (giấy tối, mực kem) — áp class của theme lên wrapper gốc khi isDark.
 */
export const sketch = stylex.defineVars({
  paper: '#fbf7ec',
  surface: '#fffdf6',
  surface2: '#f4edd9',
  ink: '#1e1d1b',
  inkSoft: 'rgba(30, 29, 27, 0.74)',
  inkMuted: 'rgba(30, 29, 27, 0.56)',
  lineSoft: 'rgba(30, 29, 27, 0.22)',
  tintInk: '#1e1d1b',
  yellow: '#ffd84d',
  yellowSoft: '#fff3c4',
  red: '#ff6b5a',
  redSoft: '#ffe1db',
  green: '#9bd770',
  greenSoft: '#e9f6dc',
  purple: '#b79cff',
  purpleSoft: '#eae2ff',
  blue: '#7fc8f8',
  blueSoft: '#e0f2fd',
  dangerText: '#a02c1c',
  successText: '#2c6a43',
  warnText: '#7a5200',
  shadow: '#1e1d1b',
  fontSans: "'Be Vietnam Pro', system-ui, sans-serif",
  fontHand: "'Dancing Script', 'Be Vietnam Pro', cursive",
  fontMono: "'Roboto Mono', ui-monospace, monospace",
  radiusCard: '22px 18px 24px 20px',
  radiusControl: '16px',
  radiusPill: '999px',
});

export const sketchDark = stylex.createTheme(sketch, {
  paper: '#171410',
  surface: '#23201a',
  surface2: '#2c2820',
  ink: '#f3ecdb',
  inkSoft: 'rgba(243, 236, 219, 0.8)',
  inkMuted: 'rgba(243, 236, 219, 0.58)',
  lineSoft: 'rgba(243, 236, 219, 0.26)',
  yellowSoft: 'rgba(255, 216, 77, 0.18)',
  redSoft: 'rgba(255, 107, 90, 0.18)',
  greenSoft: 'rgba(155, 215, 112, 0.16)',
  purpleSoft: 'rgba(183, 156, 255, 0.18)',
  blueSoft: 'rgba(127, 200, 248, 0.16)',
  dangerText: '#ffb4a2',
  successText: '#a9dcb9',
  warnText: '#ffe08a',
  shadow: 'rgba(0, 0, 0, 0.9)',
});

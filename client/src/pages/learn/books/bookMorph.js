let pending;

export function captureCover(key, source) {
  pending = null;
  if (!source?.animate || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const rect = source.getBoundingClientRect();
  if (!rect.width || !rect.height) return;
  const origin = { key, source, rect };
  pending = origin;
  window.setTimeout(() => releaseCover(origin), 1500);
}

export function getCoverOrigin(key) {
  return pending?.key === key ? pending : null;
}

export function releaseCover(origin) {
  if (pending === origin) pending = null;
}

// The moving cover is the reader's actual front board. The spine moves from
// the left of the closed book to the centre of the spread as the board turns.
export function animateBook(panel, origin, closing, initialProgress, onFinish) {
  const stage = panel.querySelector('.book-stage');
  const board = stage?.querySelector('.book-cover-leaf');
  const backdrop = panel.closest('.reading-room').querySelector('.reading-backdrop');
  const animations = [];
  const play = (el, frames) => {
    if (!el) return;
    const animation = el.animate(frames, {
      duration: !board ? 180 : closing ? 790 : origin ? 1080 : 690,
      direction: closing ? 'reverse' : 'normal',
      fill: 'both',
    });
    if (initialProgress) animation.currentTime = animation.effect.getTiming().duration * initialProgress;
    animations.push(animation);
  };
  const fade = (start, end) => [
    { opacity: 0, offset: 0 }, { opacity: 0, offset: start }, { opacity: 1, offset: end },
  ];
  if (board) {
    const page = board.getBoundingClientRect();
    const rect = closing ? origin?.source.getBoundingClientRect() : origin?.rect;
    const shelf = rect?.width && rect?.height && rect.bottom > 0 && rect.top < innerHeight;
    const x = shelf ? rect.left + rect.width / 2 - page.left - page.width / 2 : 0;
    const y = shelf ? rect.top + rect.height / 2 - page.top - page.height / 2 : 0;
    const left = stage.querySelector('.book-base-left');
    const middle = left ? -page.width / 2 : 0;
    const lift = shelf ? .36 : .04;
    const ease = 'cubic-bezier(.32,.04,.18,1)';
    const hinge = 'cubic-bezier(.4,.03,.22,1)';
    const pose = (dx, dy, sx, sy) => `translate3d(${dx}px,${dy}px,0) scale(${sx},${sy})`;
    stage.style.transformOrigin = left ? '75% 50%' : 'center';
    play(stage, [
      { transform: shelf ? pose(x, y, rect.width / page.width, rect.height / page.height) : pose(middle, 0, .97, .97),
        opacity: shelf ? 1 : 0, easing: ease },
      { transform: pose(middle, -8, .98, .98), opacity: 1, offset: lift, easing: hinge },
      { transform: pose(0, 0, 1, 1), opacity: 1 },
    ]);
    play(board, [
      { transform: 'rotateY(0deg)', offset: Math.max(0, lift - .06), easing: hinge },
      { transform: 'rotateY(-180deg)' },
    ]);
    // Preserve the artwork aspect ratio even when the page is taller than 4:5.
    const art = board.querySelector('img');
    if (art && shelf) {
      const fit = Math.min(page.width / .8, page.height);
      play(art, [
        { transform: `scale(${page.width / (.8 * fit)},${page.height / fit})`, easing: ease },
        { transform: 'scale(1)', offset: lift },
      ]);
    }
    play(left, fade(.965, 1));
    play(stage.querySelector('.book-spine'), fade(.82, 1));
    play(stage.querySelector('.book-base'), fade(lift * .55, lift));
    play(board.querySelector('.board-shadow'), [
      { opacity: 0, offset: lift }, { opacity: .38, offset: lift + (1 - lift) * .32 }, { opacity: 0 },
    ]);
    play(backdrop, fade(0, .52));
    for (const el of panel.querySelectorAll('.book-toolbar, .book-footer')) play(el, fade(.58, .96));
  } else {
    play(panel, fade(0, 1));
    play(backdrop, fade(0, 1));
  }
  const clock = animations[0];
  clock.onfinish = onFinish;
  return () => {
    const fraction = clock.currentTime / clock.effect.getTiming().duration;
    clock.onfinish = null;
    animations.forEach(animation => animation.cancel());
    return fraction;
  };
}

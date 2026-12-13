export const RSYA_GOAL_STEP_HASH = 'g2-rsya-product-goal';

const GOAL_STEP = '#g2-product-yandex-metrika-goal';
const READY_GOAL = "#g2-product-yandex-goal[data-rsya-goal-ready='true']";

/** Follow the link from РСЯ once the goal picker is ready, and correct later layout shifts until the user takes over. */
export function revealRsyaGoalStep(page: HTMLElement): () => void {
  let frame = 0;
  let positioned = false;
  function schedule() {
    if (listeners.signal.aborted || frame) return;
    frame = window.requestAnimationFrame(() => {
      frame = 0;
      const step = page.querySelector<HTMLElement>(GOAL_STEP);
      const picker = step?.querySelector<HTMLSelectElement>(READY_GOAL);
      if (!step || !picker) return;
      if (
        !positioned ||
        step.getBoundingClientRect().top < 0 ||
        picker.getBoundingClientRect().bottom > window.innerHeight
      ) {
        step.scrollIntoView({ block: 'start', behavior: 'instant' });
        positioned = true;
      }
    });
  }

  const listeners = new AbortController();
  const mutations = new MutationObserver(schedule);
  mutations.observe(page, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ['data-rsya-goal-ready'],
  });
  const resize = new ResizeObserver(schedule);
  resize.observe(page);
  function cleanup() {
    listeners.abort();
    mutations.disconnect();
    resize.disconnect();
    window.cancelAnimationFrame(frame);
  }
  for (const event of ['pointerdown', 'wheel', 'touchstart', 'keydown']) {
    window.addEventListener(event, cleanup, {
      capture: true,
      passive: true,
      signal: listeners.signal,
    });
  }
  schedule();
  return cleanup;
}

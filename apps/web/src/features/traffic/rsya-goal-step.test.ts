import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { revealRsyaGoalStep } from './rsya-goal-step';

describe('РСЯ link to product Metrika step 2', () => {
  let page: HTMLElement;
  let frame: FrameRequestCallback | undefined;
  let resized: VoidFunction;
  let stop: VoidFunction | undefined;

  function paint() {
    const next = frame;
    frame = undefined;
    next?.(0);
  }

  function addGoal(ready: boolean) {
    const step = document.createElement('li');
    step.id = 'g2-product-yandex-metrika-goal';
    const field = document.createElement('select');
    field.id = 'g2-product-yandex-goal';
    field.dataset.rsyaGoalReady = String(ready);
    step.append(field);
    page.append(step);
    const scroll = vi.fn();
    step.scrollIntoView = scroll;
    return { step, field, scroll };
  }

  beforeEach(() => {
    page = document.createElement('main');
    document.body.append(page);
    vi.stubGlobal('requestAnimationFrame', (fn: FrameRequestCallback) => {
      frame = fn;
      return 1;
    });
    vi.stubGlobal('cancelAnimationFrame', () => {
      frame = undefined;
    });
    vi.stubGlobal(
      'ResizeObserver',
      class {
        constructor(fn: VoidFunction) {
          resized = fn;
        }
        observe() {}
        disconnect() {}
      },
    );
  });

  afterEach(() => {
    stop?.();
    page.remove();
    vi.unstubAllGlobals();
  });

  it('waits for the step and the goal list on a cold navigation', async () => {
    stop = revealRsyaGoalStep(page);
    paint();
    const { field, scroll } = addGoal(false);
    await Promise.resolve();
    paint();
    expect(scroll).not.toHaveBeenCalled();

    field.dataset.rsyaGoalReady = 'true';
    await Promise.resolve();
    paint();
    expect(scroll).toHaveBeenCalledExactlyOnceWith({
      block: 'start',
      behavior: 'instant',
    });
  });

  it('positions a cached step and corrects a later shift past the viewport', () => {
    const { step, scroll } = addGoal(true);
    stop = revealRsyaGoalStep(page);
    paint();
    expect(scroll).toHaveBeenCalledTimes(1);

    resized();
    paint();
    expect(scroll).toHaveBeenCalledTimes(1);

    vi.spyOn(step, 'getBoundingClientRect').mockReturnValue(
      new DOMRect(0, -659, 600, 240),
    );
    resized();
    paint();
    expect(scroll).toHaveBeenCalledTimes(2);

    window.dispatchEvent(new Event('wheel'));
    resized();
    paint();
    expect(scroll).toHaveBeenCalledTimes(2);
  });
});

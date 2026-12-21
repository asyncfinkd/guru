import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { directCardHash, revealProductDirectCard } from './product-direct-link';

describe('product Direct card links', () => {
  let page: HTMLElement;
  let frame: FrameRequestCallback | undefined;
  let resized: VoidFunction;
  let cleanup: VoidFunction | undefined;

  function paint() {
    const next = frame;
    frame = undefined;
    next?.(0);
  }

  function addProduct() {
    const plan = document.createElement('details');
    const tools = document.createElement('details');
    const platform = document.createElement('details');
    const search = document.createElement('details');
    const rsya = document.createElement('details');
    const vk = document.createElement('details');
    search.id = 'g4-product-direct-search';
    rsya.id = 'g4-product-direct-rsya';
    search.scrollIntoView = vi.fn();
    rsya.scrollIntoView = vi.fn();
    platform.append(rsya);
    tools.append(search, vk, platform);
    plan.append(tools);
    page.append(plan);
    return { plan, tools, platform, search, rsya, vk };
  }

  beforeEach(() => {
    cleanup = undefined;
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
    cleanup?.();
    page.remove();
    vi.unstubAllGlobals();
  });

  it.each(['search', 'rsya'] as const)(
    'opens the %s card and its ancestors when the product data arrives',
    async (placement) => {
      const hash = `g4-product-direct-${placement}`;
      expect(directCardHash(hash)).toBe(hash);
      cleanup = revealProductDirectCard(page, hash);
      paint();
      const { plan, tools, platform, search, rsya, vk } = addProduct();
      await Promise.resolve();
      paint();

      expect(plan.open).toBe(true);
      expect(tools.open).toBe(true);
      expect(platform.open).toBe(placement === 'rsya');
      expect(search.open).toBe(placement === 'search');
      expect(rsya.open).toBe(placement === 'rsya');
      expect(vk.open).toBe(false);
      const target = placement === 'search' ? search : rsya;
      expect(target.scrollIntoView).toHaveBeenCalledExactlyOnceWith({
        block: 'start',
        behavior: 'instant',
      });
    },
  );

  it.each(['search', 'rsya'] as const)(
    'opens the company %s card without altering product selection',
    (placement) => {
      const plan = document.createElement('details');
      const card = document.createElement('details');
      const hash = `g4-company-direct-${placement}`;
      card.id = hash;
      card.scrollIntoView = vi.fn();
      plan.append(card);
      page.append(plan);
      expect(directCardHash(hash)).toBe(hash);
      cleanup = revealProductDirectCard(page, hash);
      paint();
      expect(plan.open).toBe(true);
      expect(card.open).toBe(true);
      expect(card.scrollIntoView).toHaveBeenCalledOnce();
    },
  );

  it('reveals a cached card and leaves later disclosure clicks to the user', () => {
    const { plan, rsya } = addProduct();
    cleanup = revealProductDirectCard(page, rsya.id);
    paint();
    expect(rsya.scrollIntoView).toHaveBeenCalledTimes(1);

    vi.spyOn(rsya, 'getBoundingClientRect').mockReturnValue(
      new DOMRect(0, 400, 600, 240),
    );
    resized();
    paint();
    expect(rsya.scrollIntoView).toHaveBeenCalledTimes(2);

    plan.dispatchEvent(new Event('pointerdown', { bubbles: true }));
    plan.open = false;
    resized();
    paint();
    expect(plan.open).toBe(false);
    expect(rsya.scrollIntoView).toHaveBeenCalledTimes(2);
  });
});

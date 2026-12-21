export function directCardHash(hash: string) {
  return hash === 'g4-product-direct-search' ||
    hash === 'g4-product-direct-rsya' ||
    hash === 'g4-company-direct-search' ||
    hash === 'g4-company-direct-rsya'
    ? hash
    : null;
}

/** Follow a product Direct link through the saved product selection and the paid-tools request. */
export function revealProductDirectCard(page: HTMLElement, id: string) {
  let frame = 0;
  let positionedTop: number | undefined;
  const interaction = new AbortController();
  const mutations = new MutationObserver(schedule);
  const resize = new ResizeObserver(schedule);

  function schedule() {
    if (frame || interaction.signal.aborted) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      const card = page.querySelector<HTMLDetailsElement>(`details#${id}`);
      if (!card) return;

      if (positionedTop === undefined) {
        for (
          let details: HTMLDetailsElement | null = card;
          details;
          details = details.parentElement?.closest('details') ?? null
        ) {
          details.open = true;
        }
        mutations.disconnect();
      }
      // Queries above the card can still change its position after paid tools resolve.
      if (
        positionedTop === undefined ||
        Math.abs(card.getBoundingClientRect().top - positionedTop) > 1
      ) {
        card.scrollIntoView({ block: 'start', behavior: 'instant' });
        positionedTop = card.getBoundingClientRect().top;
      }
    });
  }

  function stop() {
    if (positionedTop !== undefined) cleanup();
  }

  function cleanup() {
    mutations.disconnect();
    resize.disconnect();
    interaction.abort();
    cancelAnimationFrame(frame);
  }

  mutations.observe(page, { childList: true, subtree: true });
  resize.observe(page);
  for (const event of ['pointerdown', 'wheel', 'touchstart', 'keydown']) {
    page.ownerDocument.addEventListener(event, stop, {
      capture: true,
      passive: true,
      signal: interaction.signal,
    });
  }
  schedule();
  return cleanup;
}

import { blockAnchor } from '../starting-point/company-foundation-model';

const HIGHLIGHT = ['outline', 'outline-2', 'outline-offset-2', 'outline-brand'];

/**
 * «Открыть исполнитель» of «Статьи / кейсы» (docs/domain/02-gates-3-5.md «Executor «Портфолио / кейсы»», legacy
 * `g3ProductJourneyFocusSource` / `g3ProductJourneyRevealSource`): opens the Gate 0 «Текущее состояние маркетинговой
 * системы» block once the page has it, then highlights the platform page named `pageName` for a few seconds and
 * focuses its URL; without such a page it brings the block into view.
 */
export function revealExecutor(pageName: string, timeoutMs = 5000) {
  const until = Date.now() + timeoutMs;
  const tick = () => {
    const block = document.getElementById(blockAnchor('marketing-system'));
    if (block instanceof HTMLDetailsElement) block.open = true;
    const row = block?.querySelector<HTMLElement>(
      `tr[data-platform-page="${CSS.escape(pageName)}"]`,
    );
    if (row) return void setTimeout(() => focusRow(row), 300);
    // The platform table is there but has no such page: the block itself.
    if (block?.querySelector('[data-platform-url]'))
      return void setTimeout(
        () => block.scrollIntoView({ behavior: 'smooth', block: 'start' }),
        300,
      );
    if (Date.now() < until) requestAnimationFrame(tick);
    else block?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  };
  tick();
}

function focusRow(row: HTMLElement) {
  for (
    let p = row.parentElement?.closest('details');
    p;
    p = p.parentElement?.closest('details')
  )
    p.open = true;
  row.classList.add(...HIGHLIGHT);
  row.scrollIntoView({ behavior: 'smooth', block: 'center' });
  const field = row.querySelector<HTMLInputElement>('[data-platform-url]');
  setTimeout(
    () => field?.isConnected && field.focus({ preventScroll: true }),
    280,
  );
  setTimeout(() => row.classList.remove(...HIGHLIGHT), 4200);
}

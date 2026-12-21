/** Opens every closed `<details>` around a node (legacy `g4CompanyPromotionReveal` opens the parents first). */
function openAncestors(node: Element) {
  for (
    let parent = node.parentElement?.closest('details');
    parent;
    parent = parent.parentElement?.closest('details')
  )
    parent.open = true;
}

/** Opens (and scrolls to) a planned activity card (activity ids are unique across the company and product plans). */
export function reveal(id: string) {
  const card = document.querySelector<HTMLDetailsElement>(
    `[data-plan-activity="${id}"] > details`,
  );
  if (!card) return false;
  openAncestors(card);
  card.open = true;
  card.scrollIntoView({ block: 'nearest' });
  card.querySelector('summary')?.focus({ preventScroll: true });
  return true;
}

/** Whether a node is hidden by the plan's priority (a hidden row, card or direction). */
const hiddenByPriority = (selector: string) =>
  Boolean(document.querySelector(selector)?.closest('[hidden]'));

/** Runs `attempt` on the next frames until it succeeds (the plan may still be loading another priority). */
function retry(attempt: () => boolean, frames = 60) {
  if (attempt() || frames <= 0) return;
  requestAnimationFrame(() => retry(attempt, frames - 1));
}

/** Opens the planned activity, switching the plan to «Все форматы» when its row is hidden (legacy
 * `g4CompanyPromotionEnsureVisible`). */
export function revealActivity(id: string, showAll: () => void) {
  if (hiddenByPriority(`[data-plan-activity="${id}"]`)) {
    showAll();
    retry(
      () => !hiddenByPriority(`[data-plan-activity="${id}"]`) && reveal(id),
    );
  } else reveal(id);
}

/** Opens a «Блог · Компания» article editor and scrolls to it. */
export function revealArticle(id: string) {
  const article = document.querySelector(`[data-blog-article="${id}"]`);
  if (!article) return;
  openAncestors(article);
  article.scrollIntoView({ block: 'nearest' });
}

/** Scrolls to a row of a plan's tables (`anchor`: the plan's DOM id prefix) and marks it for a moment («Формат /
 * активность» buttons). */
export function focusPlanRow(anchor: string, row: string) {
  const tr = document.querySelector<HTMLElement>(
    `#${anchor}-plan [data-plan-row="${row}"]`,
  );
  if (!tr) return;
  openAncestors(tr);
  tr.scrollIntoView({ behavior: 'smooth', block: 'center' });
  tr.classList.add('bg-brand-soft');
  setTimeout(() => tr.classList.remove('bg-brand-soft'), 1400);
}

/** «К плану и календарю ↓»: opens the plan's visualization and scrolls to «Что нужно сделать». */
export function openVisualization(anchor: string) {
  const block = document.querySelector<HTMLDetailsElement>(
    `#${anchor}-visualization`,
  );
  if (!block) return;
  block.open = true;
  block.querySelector('[data-viz-summary]')?.scrollIntoView({ block: 'start' });
}

/** Both calendar views open the original prepared material. */
export function revealMaterial(id: string) {
  const card = document.getElementById(`creative-material-${id}`);
  if (!(card instanceof HTMLDetailsElement)) return;
  openAncestors(card);
  card.open = true;
  card.scrollIntoView({ block: 'center' });
  card.querySelector('summary')?.focus({ preventScroll: true });
}

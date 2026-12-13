/** Sizes of the page headings typed in place (legacy `guru-site-editor-canvas-v543 :is(h1, h2) > field > input`). */
export const siteHeading = {
  h1: 'min-h-11 px-1 py-0.5 text-[clamp(28px,3vw,40px)] leading-[1.2] font-bold tracking-[-0.025em]',
  h2: 'min-h-11 px-1 py-0.5 text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em]',
};

/** The box of a company page text: the placeholder keeps the weight of the page element it stands for. */
const pageBox =
  'min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted';

/** Looks of a page text typed in place on the company pages (legacy `guru-site-editor-canvas-v543`): the H1 and H2 of
 * the page, a breadcrumb path and the page's body texts (14 px bold in a box). */
export const siteLook = {
  h1: `${pageBox} w-full resize-none ${siteHeading.h1}`,
  h2: `${pageBox} w-full resize-none ${siteHeading.h2}`,
  text: `${pageBox} w-full min-h-[42px] px-[11px] py-[9px] text-sm leading-[1.45] font-bold`,
  area: `${pageBox} w-full min-h-[52px] resize-y px-2.5 py-2 text-sm leading-[1.45] font-bold`,
  path: `${pageBox} w-full min-h-9 px-2.5 py-1.5 text-[13px] font-semibold text-ink-muted`,
} as const;

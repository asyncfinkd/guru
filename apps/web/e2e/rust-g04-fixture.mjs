// Shared fixture of the Gate 4 checks.

const tool = '[data-evaluation-tool]';
/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  // The Search workspace.
  '[data-evaluation-tool=yandex_search] > div > *',
  // The imports of the active card with their history.
  `${tool} section > div:has(> [data-evaluation-file])`,
  '[data-evaluation-loaded]',
  '[data-evaluation-extra-import]',
  `${tool} details[id$="/history"]`,
  // «Аналитические разделы».
  `${tool} section > div[role=group]`,
  // «Фактические результаты», «План и прогноз» and «План, факт и отклонение».
  `${tool} > div > section:has(> h4)`,
].join(', ');

/** Marks the named tools of an answer as loaded. */
export const loaded =
  (...names) =>
  (data) => {
    for (const { groups, separate } of [data.company, data.product])
      for (const own of [
        ...groups.flatMap((group) =>
          group.categories.flatMap((row) => [...row.direct, ...row.tools]),
        ),
        ...separate,
      ])
        if (names.includes(own.tool)) own.status = 'loaded';
  };

/** Locators of one scope of the page: `company` or `product`. */
export const scopeOf = (page, name) => {
  const scope = page.locator(`[data-gate-scope=${name}]`);
  const header = (attribute) => (value) =>
    scope.locator(`[data-evaluation-${attribute}=${value}] > summary`);
  const [platform, family, card] = ['platform', 'family', 'tool'].map(header);
  return {
    scope,
    platform,
    direct: family('yandex_direct'),
    tool: card,
    card: (value) => scope.locator(`[data-evaluation-tool=${value}]`),
  };
};

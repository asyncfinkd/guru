// Shared fixture of the Gate 2 checks.

/** The React parts of the Gate 2 page that are not ported yet. */
export const UNPORTED = [
  '#g2-company-domain',
  '#g2-company-safety',
  '#g2-company-webmaster',
  '#g2-company-page-traffic',
  // The values of the Metrika and VK steps.
  '#g2-company-yandex-metrika :is(input, select, textarea)',
  '#g2-group-vk :is(input, select, textarea)',
  // «Изменить» of a service.
  '[id^="g2-company-"] > summary button',
].join(', ');

const SERVICES = '/traffic-readiness/services/';

/** `call(path, method, data)` is a signed-in API request. No product: its
 * services are not ported yet. */
export async function seedProject(call, name) {
  const project = await call('/projects', 'POST', { name });
  return { root: `/projects/${project.id}` };
}

/** Marks of every kind; the first two steps of each service. */
export async function seedMarks(call, { root }) {
  const { services } = await call(root + '/traffic-readiness');
  const steps = (id) =>
    services
      .find((service) => service.id === id)
      .sections.flatMap((section) => section.steps.map((step) => step.id));
  for (const [service, results] of Object.entries({
    'company-telegram-ads': ['done', 'done'],
    'company-yandex-business': ['done'],
    'company-ga4': ['done', 'done'],
    'company-gsc': ['done', 'done'],
    'company-yandex-direct': ['done', 'failed'],
    'company-yandex-metrika': ['done', 'failed'],
    'company-vk': ['done'],
    'company-leads': ['done', 'done'],
  }))
    for (const [i, result] of results.entries())
      await call(
        `${root}${SERVICES}${service}/steps/${steps(service)[i]}`,
        'PUT',
        { result },
      );
}

/** Open the group and the service, with every guide when `guides`. */
export async function openService(page, id, { guides = false } = {}) {
  const service = page.locator(`#g2-${id}`);
  const parent = {
    'company-yandex-metrika': '#g2-group-yandex',
    'company-yandex-business': '#g2-group-yandex',
    'company-yandex-direct': '#g2-group-yandex',
    'company-vk': '#g2-group-vk',
    'company-vk-ads': '#g2-group-vk',
    'company-ga4': '#g2-group-google',
    'company-gsc': '#g2-group-google',
    'company-google-ads': '#g2-group-google',
  }[id];
  const show = async (details) => {
    if (!(await details.evaluate((node) => node.open)))
      await details.locator(':scope > summary > span').first().click();
  };
  if (parent) await show(page.locator(parent));
  await service.waitFor();
  await show(service);
  if (guides)
    await service.evaluate((node) => {
      for (const details of node.querySelectorAll('li details'))
        details.open = true;
    });
  return service;
}

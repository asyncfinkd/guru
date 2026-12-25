// Shared fixture of the Gate 6 checks.
import { seedProducts } from './rust-g02-fixture.mjs';

/** The report sections, which the Leptos page does not have yet. */
export const UNPORTED = [
  'main section > section[aria-labelledby] ~ section[aria-labelledby]',
  'main section > .h-60',
  'main .mt-2 > section[aria-labelledby] ~ section[aria-labelledby]',
  'main .mt-2 > .h-60',
].join(', ');

export const companyGoal = {
  description: '155 заявок с сайта',
  metric: 'leads',
  target_value: '1155',
  deadline: '2027-03-31',
  budget: '250000.5',
};
export const productGoal = {
  description: 'Заявка на примерку',
  metric: 'leads',
  mode: 'range',
  start: '2027-01-01',
  end: '2027-01-31',
  target: '42',
  budget: '30000',
};

/** A project with two products, the first of them selected. */
export async function seedReport(call, root) {
  const { first, second } = await seedProducts(call, root);
  return { root, first, second };
}

export const capture = (call, root, product) =>
  call(
    `${root}/report/baseline/checkpoints${product ? `?product=${product}` : ''}`,
    'POST',
  );

/** Goals of the company and the first product, and snapshots of both. */
export async function seedSnapshots(call, { root, first }) {
  const goal = await call(root + '/goals', 'POST', companyGoal);
  await call(`${root}/products/${first}/goal`, 'PUT', productGoal, 0);
  await capture(call, root);
  await capture(call, root, first);
  const changed = await call(
    `${root}/goals/${goal.id}`,
    'PATCH',
    { ...companyGoal, target_value: '1200', budget: null },
    goal.version,
  );
  await capture(call, root);
  await call(
    `${root}/goals/${goal.id}`,
    'PATCH',
    { ...companyGoal, description: null, metric: 'revenue', deadline: null },
    changed.version,
  );
  await capture(call, root);
  return goal.id;
}

const FIXED_ID = '01a2aa97-1e88-773c-bfc8-33be8032b414';

/** The snapshots of both sides carry the same times; a goal without a
 * description is named by its id. */
export const fixTimes = (page) =>
  page.route(/\/report\/baseline/, async (route) => {
    const response = await route.fetch();
    if (!response.ok()) return route.fulfill({ response });
    const data = await response.json();
    // A capture answers with its outcome and the same view.
    const { checkpoints, goal } = data.baseline ?? data;
    checkpoints.forEach((item, i) => {
      item.taken_at = `2026-12-2${i}T10:0${i}:07.123Z`;
    });
    for (const { source } of [goal, ...checkpoints.map((item) => item.goal)])
      source.label = source.label.replace(/^[0-9a-f-]{36}$/, FIXED_ID);
    return route.fulfill({ response, json: data });
  });

import type { Navigator, Product } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link, useParams } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import {
  Disclosure as RememberedDetails,
  DisclosureScope,
} from '../../components/disclosure';
import { catalogQuery, navigatorQuery } from '../../lib/api';
import {
  canOpen,
  editForm,
  type FormState,
  type Level,
  type NavigatorState,
  updateNavigator,
  useNavigatorState,
} from './navigator-store';
import { QuickRoute } from './navigator-quick';
import { GoalRoute } from './navigator-route';
import { btn, field, linkBtn } from './ui';

const k = 'navigator';

/** The product whose units the server reads for the current view. */
function productFor(s: NavigatorState): string | null {
  if (s.view === 'route' && s.active?.level === 'product')
    return s.active.productId;
  if (s.view === 'product') return s.quickProductId;
  if (s.view === 'form' && s.form.level === 'product') return s.form.productId;
  return null;
}

function navigatorDisclosureScope(
  state: NavigatorState,
  productId: string | null,
) {
  const goal = state.view === 'route' ? (state.active?.goal ?? '') : '';
  return `navigator:${state.view}:${productId ?? 'company'}:${goal}`;
}

/** «Навигатор» in the left panel (docs/domain/05-navigator.md): the route form «Направление → Цель → Уровень →
 * Продукт или услуга → Открыть маршрут», the active goal route, and «Быстрые маршруты». */
export function NavigatorPanel({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const state = useNavigatorState(projectId);
  const catalog = useQuery(catalogQuery(projectId));
  const products = catalog.data?.products ?? [];
  const productId = productFor(state);
  const valid =
    productId && products.some((p) => p.id === productId) ? productId : null;
  const nav = useQuery(navigatorQuery(projectId, valid));
  const set = (change: (s: NavigatorState) => NavigatorState) =>
    updateNavigator(projectId, change);

  return (
    <section
      aria-labelledby='navigator-title'
      className='mb-6 flex flex-col gap-3 rounded-xl border border-line bg-canvas p-3'
    >
      <h2 id='navigator-title' className='text-sm font-semibold'>
        {t(`${k}.title`)}
      </h2>
      <DisclosureScope name={navigatorDisclosureScope(state, valid)}>
        {state.view === 'form' || (state.view === 'route' && !state.active) ? (
          <GoalForm
            state={state}
            data={nav.data}
            products={products}
            set={set}
          />
        ) : state.view === 'route' && state.active ? (
          <GoalRoute
            projectId={projectId}
            state={state}
            data={nav.data}
            products={products}
            set={set}
          />
        ) : (
          <QuickRoute
            projectId={projectId}
            scope={state.view === 'product' ? 'product' : 'company'}
            state={state}
            data={nav.data}
            products={products}
            set={set}
          />
        )}
      </DisclosureScope>
      <RememberedDetails
        preference='navigator-panel:NavigatorPanel'
        className='rounded-lg border border-line bg-surface px-3 py-2 text-xs'
      >
        <summary className='cursor-pointer font-medium'>
          {t(`${k}.quick.title`)}
        </summary>
        <div className='mt-2 flex flex-col gap-1.5'>
          <button
            type='button'
            className={linkBtn}
            aria-pressed={state.view === 'company'}
            onClick={() => set((s) => ({ ...s, view: 'company' }))}
          >
            {t(`${k}.quick.company`)}
          </button>
          <button
            type='button'
            className={linkBtn}
            aria-pressed={state.view === 'product'}
            onClick={() => set((s) => ({ ...s, view: 'product' }))}
          >
            {t(`${k}.quick.product`)}
          </button>
          <button
            type='button'
            className={linkBtn}
            aria-pressed={
              state.view === 'route' &&
              state.active?.goal === 'direct' &&
              state.active.level === 'product'
            }
            onClick={() =>
              set((s) => {
                // Reuses the catalog route «Яндекс Директ · Поиск» at the product level (one passage, not two).
                const pid =
                  s.active?.productId ?? s.form.productId ?? s.quickProductId;
                const product =
                  pid && products.some((p) => p.id === pid) ? pid : null;
                const form: FormState = {
                  direction: 'practice',
                  goal: 'direct',
                  level: 'product',
                  productId: product,
                };
                return product
                  ? {
                      ...s,
                      form,
                      view: 'route',
                      active: {
                        goal: 'direct',
                        level: 'product',
                        productId: product,
                      },
                    }
                  : { ...s, form, view: 'form' };
              })
            }
          >
            {t(`${k}.quick.search`)}
          </button>
        </div>
      </RememberedDetails>
    </section>
  );
}

type NavigatorGoal = Navigator['directions'][number]['goals'][number];

function groupGoals(goals: NavigatorGoal[]) {
  const groups = new Map<string, { key: string; title: string }[]>();
  for (const g of goals) {
    const list = groups.get(g.group ?? '') ?? [];
    list.push({ key: g.key, title: g.title });
    groups.set(g.group ?? '', list);
  }
  return groups;
}

function goalOutcome(
  goal: NavigatorGoal | undefined,
  level: FormState['level'],
) {
  if (!goal || !level) return null;
  return level === 'company' ? goal.company.outcome : goal.product?.outcome;
}

function GoalForm({
  state,
  data,
  products,
  set,
}: {
  state: NavigatorState;
  data: Navigator | undefined;
  products: Product[];
  set: (change: (s: NavigatorState) => NavigatorState) => void;
}) {
  const { t } = useTranslation();
  const f = state.form;
  const direction = data?.directions.find((d) => d.key === f.direction);
  const goal = direction?.goals.find((g) => g.key === f.goal);
  const edit = (change: Partial<FormState>) =>
    set((s) => ({ ...s, form: editForm(s.form, change) }));
  const ready = canOpen(
    f,
    products.map((p) => p.id),
  );
  const groups = groupGoals(direction?.goals ?? []);
  const outcome = goalOutcome(goal, f.level);

  return (
    <form
      className='flex flex-col gap-2.5'
      aria-label={t(`${k}.form.legend`)}
      onSubmit={(e) => {
        e.preventDefault();
        if (!ready || !f.goal || !f.level) return;
        const goalKey = f.goal;
        const level: Level = f.level;
        set((s) => ({
          ...s,
          view: 'route',
          active: {
            goal: goalKey,
            level,
            productId: level === 'product' ? f.productId : null,
          },
        }));
      }}
    >
      <label className='flex flex-col gap-1 text-xs'>
        <span className='font-medium text-ink-muted'>
          {t(`${k}.form.direction`)}
        </span>
        <select
          className={field}
          value={f.direction ?? ''}
          onChange={(e) => edit({ direction: e.target.value || null })}
        >
          <option value=''>{t(`${k}.form.chooseDirection`)}</option>
          {data?.directions.map((d) => (
            <option key={d.key} value={d.key}>
              {d.title}
            </option>
          ))}
        </select>
      </label>
      {direction && (
        <label className='flex flex-col gap-1 text-xs'>
          <span className='font-medium text-ink-muted'>
            {t(`${k}.form.goal`)}
          </span>
          <select
            className={field}
            value={f.goal ?? ''}
            onChange={(e) => edit({ goal: e.target.value || null })}
          >
            <option value=''>{t(`${k}.form.chooseGoal`)}</option>
            {[...groups].map(([group, goals]) =>
              group ? (
                <optgroup key={group} label={group}>
                  {goals.map((g) => (
                    <option key={g.key} value={g.key}>
                      {g.title}
                    </option>
                  ))}
                </optgroup>
              ) : (
                goals.map((g) => (
                  <option key={g.key} value={g.key}>
                    {g.title}
                  </option>
                ))
              ),
            )}
          </select>
        </label>
      )}
      {goal && (
        <label className='flex flex-col gap-1 text-xs'>
          <span className='font-medium text-ink-muted'>
            {t(`${k}.form.level`)}
          </span>
          <select
            className={field}
            value={f.level ?? ''}
            onChange={(e) =>
              edit({ level: (e.target.value || null) as Level | null })
            }
          >
            <option value=''>{t(`${k}.form.chooseLevel`)}</option>
            <option value='company'>{t(`${k}.levels.company`)}</option>
            <option value='product'>{t(`${k}.levels.product`)}</option>
          </select>
        </label>
      )}
      {goal && f.level === 'product' && (
        <NavigatorProductChoice products={products} f={f} edit={edit} />
      )}
      {outcome && (
        <p className='text-xs text-ink-muted'>
          <span className='font-medium'>{t(`${k}.form.outcome`)}: </span>
          {outcome}
        </p>
      )}
      <button type='submit' className={btn} disabled={!ready}>
        {t(`${k}.form.open`)}
      </button>
      {state.active && (
        <button
          type='button'
          className={linkBtn}
          onClick={() => set((s) => ({ ...s, view: 'route' }))}
        >
          {t(`${k}.form.backToRoute`)}
        </button>
      )}
    </form>
  );
}

function NavigatorProductChoice({
  products,
  f,
  edit,
}: {
  products: Product[];
  f: FormState;
  edit: (change: Partial<FormState>) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-1 text-xs'>
      {products.length ? (
        <label className='flex flex-col gap-1'>
          <span className='font-medium text-ink-muted'>
            {t(`${k}.form.product`)}
          </span>
          <select
            className={field}
            value={f.productId ?? ''}
            onChange={(e) => edit({ productId: e.target.value || null })}
          >
            <option value=''>{t(`${k}.form.chooseProduct`)}</option>
            {products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </label>
      ) : (
        <>
          <span className='font-medium text-ink-muted'>
            {t(`${k}.form.product`)}
          </span>
          <p className='text-ink-muted'>{t(`${k}.form.noProducts`)}</p>
          <CatalogLink />
        </>
      )}
    </div>
  );
}

function CatalogLink() {
  const { t } = useTranslation();
  const { projectId } = useParams({ from: '/authed/projects/$projectId' });
  return (
    <Link
      to='/projects/$projectId/passport'
      params={{ projectId }}
      className={linkBtn}
    >
      {t(`${k}.form.openCatalog`)}
    </Link>
  );
}

import {
  Disclosure as RememberedDetails,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type {
  CustomPage,
  LegalAnswers,
  LegalModel,
  ManualIntent,
  PageIntent,
  Question,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Button } from '../../components/ui';
import { catalogQuery, profileQuery } from '../../lib/api';
import { IntentCell } from './intent';
import { seoUrlFromName, urlSlug } from './platform-url';

export type PlatformDoc = {
  hub_name: string;
  fixed: Record<string, string>;
  categories: Record<string, string>;
  products: Record<string, string>;
  pages: CustomPage[];
  legal: LegalAnswers;
  intents: Record<string, ManualIntent>;
};

type Props = {
  projectId: string;
  value: PlatformDoc;
  model: LegalModel;
  /** «Интент» of every page by key (`fixed:<key>`, `category:<id>`, `product:<id>`, `custom:<id>`). */
  intents: Record<string, PageIntent>;
  /** `save: false` only updates the form (typing); blur commits. */
  onChange: (next: PlatformDoc, save: boolean) => void;
  onCommit: () => void;
};

const QUESTIONS: Record<
  Question,
  {
    group: 'personal' | 'business' | 'sale' | 'usage';
    options: (string | boolean)[];
  }
> = {
  processes_personal_data: { group: 'personal', options: [true, false] },
  data_basis: { group: 'personal', options: ['consent', 'contract', 'other'] },
  tracking_consent: { group: 'personal', options: [true, false] },
  audience: { group: 'business', options: ['b2c', 'b2b', 'mixed', 'none'] },
  sale_type: {
    group: 'sale',
    options: [
      'shipped_goods',
      'goods',
      'services',
      'shipped_goods_services',
      'goods_services',
    ],
  },
  distance_goods: { group: 'sale', options: [true, false] },
  contract: { group: 'sale', options: ['public', 'individual'] },
  site_functions: {
    group: 'usage',
    options: [
      'informational',
      'own_shop',
      'service',
      'ugc',
      'aggregator',
      'consumer_aggregator',
      'digital_platform',
      'social_network',
      'both',
    ],
  },
  site_rules_placement: { group: 'usage', options: ['offer', 'page'] },
};

const cell = 'border-b border-line px-2 py-1.5 align-middle';
const input =
  'w-full min-w-24 rounded-md border border-line bg-surface px-2 py-1 text-sm';
const select = 'rounded-md border border-line bg-surface px-2 py-1 text-sm';

/** «Платформа» of «Текущее состояние маркетинговой системы · Компания» (docs/domain/01-gates-0-2.md). */
export function PlatformSection({
  projectId,
  value,
  model,
  intents,
  onChange,
  onCommit,
}: Props) {
  const { t } = useTranslation();
  const catalog = useQuery(catalogQuery(projectId));
  const profile = useQuery(profileQuery(projectId));
  const website = profile.data?.website ?? '';
  const categories = catalog.data?.categories ?? [];
  const products = catalog.data?.products ?? [];

  const occupied = [
    website,
    ...Object.values(value.fixed),
    ...Object.values(value.categories),
    ...Object.values(value.products),
    ...value.pages.map((p) => p.url ?? ''),
  ];
  const set = (patch: Partial<PlatformDoc>, save = false) =>
    onChange({ ...value, ...patch }, save);
  const setMap = (
    map: 'fixed' | 'categories' | 'products',
    key: string,
    url: string,
    save = false,
  ) => set({ [map]: { ...value[map], [key]: url } }, save);
  const setPage = (id: string, patch: Partial<CustomPage>, save = false) =>
    set(
      { pages: value.pages.map((p) => (p.id === id ? { ...p, ...patch } : p)) },
      save,
    );
  const addPage = (group: CustomPage['group']) =>
    set(
      {
        pages: [
          ...value.pages,
          {
            id: crypto.randomUUID(),
            name: '',
            group,
            page_type: 'landing',
            url: '',
          },
        ],
      },
      true,
    );
  const removePage = (id: string) =>
    set({ pages: value.pages.filter((p) => p.id !== id) }, true);

  const url = (
    name: string,
    current: string,
    write: (v: string, save?: boolean) => void,
  ) => (
    <UrlField
      name={name}
      value={current}
      onChange={(v) => write(v)}
      onCommit={onCommit}
      onFromName={() =>
        write(
          seoUrlFromName(
            name,
            website,
            occupied.filter((u) => u !== current),
          ),
          true,
        )
      }
    />
  );
  /** A present key wins even when empty («cleared»); otherwise the fallback (legal rows: contacts / delivery). */
  const fixedUrl = (key: string, name: string, fallback = '') =>
    url(
      name,
      key in value.fixed ? (value.fixed[key] ?? '') : fallback,
      (v, save) => setMap('fixed', key, v, save),
    );
  const fromCatalog = (name: string) => (
    <Link
      to='/projects/$projectId/passport'
      params={{ projectId }}
      className='text-sm underline-offset-2 hover:underline'
    >
      {name} ↗
    </Link>
  );

  const productRow = (p: (typeof products)[number], key: string) => (
    <tr key={key}>
      <td className={`${cell} pl-6`}>{fromCatalog(p.name)}</td>
      <td className={`${cell} text-xs text-ink-muted`}>
        {t('startingPoint.platform.types.product')}
      </td>
      <td className={`${cell} text-xs text-ink-muted`}>
        {p.continuum ? t(`startingPoint.continuum.${p.continuum}`) : ''}
      </td>
      <td className={cell}>
        {url(p.name, value.products[p.id] ?? '', (v, save) =>
          setMap('products', p.id, v, save),
        )}
      </td>
      {intent(`product:${p.id}`, p.name)}
      {audit}
      <td className={cell} />
    </tr>
  );
  const inCategory = (categoryId: string) =>
    products.filter(
      (p) =>
        p.primary_category_id === categoryId ||
        p.additional_category_ids.includes(categoryId),
    );
  const uncategorized = products.filter(
    (p) => !p.primary_category_id && !p.additional_category_ids.length,
  );
  const customCommercial = value.pages.filter((p) => p.group === 'commercial');
  /** «Интент» cell of a page; a choice is saved at once, `null` returns to detection. */
  const intent = (key: string, name: string) => (
    <td className={cell}>
      <IntentCell
        name={name}
        intent={intents[key]}
        onChoose={(choice) => {
          const next = { ...value.intents };
          if (choice) next[key] = choice;
          else delete next[key];
          set({ intents: next }, true);
        }}
      />
    </td>
  );
  /** «Источник»: the page's audit card (Gate 1 «Аналитика»). */
  const audit = (
    <td className={cell}>
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'analytics' }}
        className='inline-flex h-7 items-center rounded-md border border-line px-2 text-xs whitespace-nowrap hover:bg-canvas'
      >
        {t('startingPoint.platform.auditCard')}
      </Link>
    </td>
  );
  const remove = (onClick: () => void) => (
    <Button
      variant='ghost'
      className='!h-7 !px-2'
      aria-label={t('startingPoint.platform.remove')}
      onClick={onClick}
    >
      ×
    </Button>
  );

  const customRow = (page: CustomPage) => (
    <CommercialCustomRow
      key={page.id}
      page={page}
      categories={categories}
      setPage={setPage}
      onCommit={onCommit}
      url={url}
      intent={intent}
      audit={audit}
      remove={remove}
      removePage={removePage}
    />
  );
  const intentColumn = t('startingPoint.platform.intent');
  const sourceColumn = t('startingPoint.platform.source');

  return (
    <section className='flex flex-col gap-4'>
      <div>
        <strong className='text-sm'>{t('startingPoint.platform.title')}</strong>
        <p className='mt-1 text-xs text-ink-muted'>
          {t('startingPoint.platform.hint')}
        </p>
      </div>

      <FundamentalPages
        intentColumn={intentColumn}
        sourceColumn={sourceColumn}
        projectId={projectId}
        website={website}
        intent={intent}
        audit={audit}
        fixedUrl={fixedUrl}
      />

      <CommercialPages
        intentColumn={intentColumn}
        sourceColumn={sourceColumn}
        value={value}
        set={set}
        onCommit={onCommit}
        fixedUrl={fixedUrl}
        intent={intent}
        audit={audit}
        categories={categories}
        fromCatalog={fromCatalog}
        url={url}
        setMap={setMap}
        inCategory={inCategory}
        productRow={productRow}
        uncategorized={uncategorized}
        customCommercial={customCommercial}
        customRow={customRow}
        addPage={addPage}
      />

      <Sub title={t('startingPoint.platform.legal')}>
        <LegalSection
          value={value}
          model={model}
          set={set}
          fixedUrl={fixedUrl}
          intent={intent}
          audit={audit}
        />
      </Sub>

      <ConversionPages
        intentColumn={intentColumn}
        sourceColumn={sourceColumn}
        fixedUrl={fixedUrl}
        intent={intent}
        audit={audit}
        value={value}
        setPage={setPage}
        onCommit={onCommit}
        remove={remove}
        removePage={removePage}
        url={url}
        addPage={addPage}
      />

      <ServicePages
        intentColumn={intentColumn}
        sourceColumn={sourceColumn}
        fixedUrl={fixedUrl}
        intent={intent}
      />
    </section>
  );
}

function CommercialCustomRow({
  page,
  categories,
  setPage,
  onCommit,
  url,
  intent,
  audit,
  remove,
  removePage,
}: {
  page: CustomPage;
  categories: import('@guru/api-client').Category[];
  setPage: (id: string, patch: Partial<CustomPage>, save?: boolean) => void;
  onCommit: () => void;
  url: (
    name: string,
    value: string,
    onChange: (value: string, save?: boolean) => void,
  ) => ReactNode;
  intent: (key: string, name: string) => ReactNode;
  audit: ReactNode;
  remove: (onClick: () => void) => ReactNode;
  removePage: (id: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <tr data-platform-page={page.name?.trim() ?? ''}>
      <td className={cell}>
        <div className='flex flex-col gap-1'>
          <input
            aria-label={t('startingPoint.platform.pageName')}
            placeholder={t('startingPoint.platform.pageName')}
            value={page.name ?? ''}
            onChange={(e) => setPage(page.id, { name: e.target.value })}
            onBlur={onCommit}
            className={input}
          />
          {page.page_type === 'product' && (
            <select
              aria-label={t('startingPoint.platform.productCategory')}
              value={page.category_id ?? ''}
              onChange={(e) =>
                setPage(page.id, { category_id: e.target.value || null }, true)
              }
              className={select}
            >
              <option value=''>
                {t('startingPoint.platform.uncategorized')}
              </option>
              {categories.map((c) => (
                <option key={c.id} value={c.id}>
                  {t('startingPoint.platform.categoryOption', { name: c.name })}
                </option>
              ))}
            </select>
          )}
        </div>
      </td>
      <td className={cell}>
        <select
          aria-label={t('startingPoint.platform.type')}
          value={page.page_type ?? 'landing'}
          onChange={(e) =>
            setPage(
              page.id,
              { page_type: e.target.value as CustomPage['page_type'] },
              true,
            )
          }
          className={select}
        >
          {(['category', 'product', 'landing', 'other'] as const).map(
            (type) => (
              <option key={type} value={type}>
                {t(`startingPoint.platform.types.${type}`)}
              </option>
            ),
          )}
        </select>
      </td>
      <td className={cell} />
      <td className={cell}>
        {url(page.name ?? '', page.url ?? '', (v, save) =>
          setPage(page.id, { url: v }, save),
        )}
      </td>
      {intent(`custom:${page.id}`, page.name ?? '')}
      {audit}
      <td className={cell}>{remove(() => removePage(page.id))}</td>
    </tr>
  );
}

function ServicePages({
  intentColumn,
  sourceColumn,
  fixedUrl,
  intent,
}: {
  intentColumn: string;
  sourceColumn: string;
  fixedUrl: (
    key: string,
    name: string,
    fallback?: string,
  ) => import('react').JSX.Element;
  intent: (key: string, name: string) => import('react').JSX.Element;
}) {
  const { t } = useTranslation();
  return (
    <Sub title={t('startingPoint.platform.service')}>
      <PageTable
        columns={[
          t('startingPoint.platform.page'),
          t('startingPoint.platform.url'),
          intentColumn,
          sourceColumn,
        ]}
      >
        <tr>
          <td className={`${cell} font-medium`}>
            {t('startingPoint.platform.notFound')}
          </td>
          <td className={cell}>
            {fixedUrl('not_found', t('startingPoint.platform.notFound'))}
          </td>
          {intent('fixed:not_found', t('startingPoint.platform.notFound'))}
          <td className={cell} />
        </tr>
        <tr>
          <td className={`${cell} font-medium`}>
            {t('startingPoint.platform.thankYou')}
          </td>
          <td className={cell}>
            {fixedUrl('thank_you', t('startingPoint.platform.thankYou'))}
          </td>
          {intent('fixed:thank_you', t('startingPoint.platform.thankYou'))}
          <td className={cell} />
        </tr>
      </PageTable>
    </Sub>
  );
}

function ConversionPages({
  intentColumn,
  sourceColumn,
  fixedUrl,
  intent,
  audit,
  value,
  setPage,
  onCommit,
  remove,
  removePage,
  url,
  addPage,
}: {
  intentColumn: string;
  sourceColumn: string;
  fixedUrl: (
    key: string,
    name: string,
    fallback?: string,
  ) => import('react').JSX.Element;
  intent: (key: string, name: string) => import('react').JSX.Element;
  audit: import('react').JSX.Element;
  value: PlatformDoc;
  setPage: (id: string, patch: Partial<CustomPage>, save?: boolean) => void;
  onCommit: () => void;
  remove: (onClick: () => void) => import('react').JSX.Element;
  removePage: (id: string) => void;
  url: (
    name: string,
    current: string,
    write: (v: string, save?: boolean) => void,
  ) => import('react').JSX.Element;
  addPage: (group: CustomPage['group']) => void;
}) {
  const { t } = useTranslation();
  return (
    <Sub title={t('startingPoint.platform.conversion')}>
      <PageTable
        columns={[
          t('startingPoint.platform.page'),
          t('startingPoint.platform.url'),
          intentColumn,
          sourceColumn,
        ]}
      >
        <tr>
          <td className={`${cell} font-medium`}>
            {t('startingPoint.platform.about')}
          </td>
          <td className={cell}>
            {fixedUrl('about', t('startingPoint.platform.about'))}
          </td>
          {intent('fixed:about', t('startingPoint.platform.about'))}
          {audit}
        </tr>
        <tr>
          <td className={`${cell} font-medium`}>
            {t('startingPoint.platform.blog')}
          </td>
          <td className={cell}>
            {fixedUrl('blog', t('startingPoint.platform.blog'))}
          </td>
          {intent('fixed:blog', t('startingPoint.platform.blog'))}
          {audit}
        </tr>
        {value.pages
          .filter((p) => p.group === 'conversion')
          .map((page) => (
            <tr key={page.id} data-platform-page={page.name?.trim() ?? ''}>
              <td className={cell}>
                <div className='flex items-center gap-1'>
                  <input
                    aria-label={t('startingPoint.platform.pageName')}
                    placeholder={t('startingPoint.platform.pageName')}
                    value={page.name ?? ''}
                    onChange={(e) => setPage(page.id, { name: e.target.value })}
                    onBlur={onCommit}
                    className={input}
                  />
                  {remove(() => removePage(page.id))}
                </div>
              </td>
              <td className={cell}>
                {url(page.name ?? '', page.url ?? '', (v, save) =>
                  setPage(page.id, { url: v }, save),
                )}
              </td>
              {intent(`custom:${page.id}`, page.name ?? '')}
              <td className={`${cell} text-xs text-ink-muted`}>
                {t('startingPoint.platform.manual')}
              </td>
            </tr>
          ))}
      </PageTable>
      <div>
        <Button
          variant='secondary'
          className='!h-8'
          onClick={() => addPage('conversion')}
        >
          {t('startingPoint.platform.addPage')}
        </Button>
      </div>
    </Sub>
  );
}

function CommercialPages({
  intentColumn,
  sourceColumn,
  value,
  set,
  onCommit,
  fixedUrl,
  intent,
  audit,
  categories,
  fromCatalog,
  url,
  setMap,
  inCategory,
  productRow,
  uncategorized,
  customCommercial,
  customRow,
  addPage,
}: {
  intentColumn: string;
  sourceColumn: string;
  value: PlatformDoc;
  set: (patch: Partial<PlatformDoc>, save?: boolean) => void;
  onCommit: () => void;
  fixedUrl: (
    key: string,
    name: string,
    fallback?: string,
  ) => import('react').JSX.Element;
  intent: (key: string, name: string) => import('react').JSX.Element;
  audit: import('react').JSX.Element;
  categories: import('@guru/api-client').Category[];
  fromCatalog: (name: string) => import('react').JSX.Element;
  url: (
    name: string,
    current: string,
    write: (v: string, save?: boolean) => void,
  ) => import('react').JSX.Element;
  setMap: (
    map: 'fixed' | 'categories' | 'products',
    key: string,
    url: string,
    save?: boolean,
  ) => void;
  inCategory: (categoryId: string) => import('@guru/api-client').Product[];
  productRow: (
    product: import('@guru/api-client').Product,
    key: string,
  ) => ReactNode;
  uncategorized: import('@guru/api-client').Product[];
  customCommercial: CustomPage[];
  customRow: (page: CustomPage) => import('react').JSX.Element;
  addPage: (group: CustomPage['group']) => void;
}) {
  const { t } = useTranslation();
  return (
    <Sub title={t('startingPoint.platform.commercial')}>
      <PageTable
        columns={[
          t('startingPoint.platform.page'),
          t('startingPoint.platform.type'),
          t('startingPoint.platform.what'),
          t('startingPoint.platform.url'),
          intentColumn,
          sourceColumn,
          '×',
        ]}
      >
        <tr>
          <td className={cell}>
            <input
              aria-label={t('startingPoint.platform.pageName')}
              value={value.hub_name}
              onChange={(e) => set({ hub_name: e.target.value })}
              onBlur={onCommit}
              className={input}
            />
          </td>
          <td className={`${cell} text-xs text-ink-muted`}>
            {t('startingPoint.platform.types.hub')}
          </td>
          <td className={cell} />
          <td className={cell}>{fixedUrl('catalog', value.hub_name)}</td>
          {intent('fixed:catalog', value.hub_name)}
          {audit}
          <td className={cell} />
        </tr>
        {categories.map((c) => [
          <tr key={c.id}>
            <td className={`${cell} font-medium`}>{fromCatalog(c.name)}</td>
            <td className={`${cell} text-xs text-ink-muted`}>
              {t('startingPoint.platform.types.category')}
            </td>
            <td className={cell} />
            <td className={cell}>
              {url(c.name, value.categories[c.id] ?? '', (v, save) =>
                setMap('categories', c.id, v, save),
              )}
            </td>
            {intent(`category:${c.id}`, c.name)}
            {audit}
            <td className={cell} />
          </tr>,
          ...inCategory(c.id).map((p) => productRow(p, `${c.id}:${p.id}`)),
        ])}
        {!!uncategorized.length && (
          <tr>
            <td
              colSpan={7}
              className='px-2 pt-3 pb-1 text-xs font-semibold text-ink-muted'
            >
              {t('startingPoint.platform.uncategorized')}
            </td>
          </tr>
        )}
        {uncategorized.map((p) => productRow(p, p.id))}
        {customCommercial
          .filter(
            (p) => p.page_type === 'category' || p.page_type === 'product',
          )
          .map(customRow)}
        <tr>
          <td
            colSpan={7}
            className='px-2 pt-3 pb-1 text-xs font-semibold text-ink-muted'
          >
            {t('startingPoint.platform.additional')}
          </td>
        </tr>
        {customCommercial
          .filter(
            (p) => p.page_type !== 'category' && p.page_type !== 'product',
          )
          .map(customRow)}
      </PageTable>
      <div>
        <Button
          variant='secondary'
          className='!h-8'
          onClick={() => addPage('commercial')}
        >
          {t('startingPoint.platform.addPage')}
        </Button>
      </div>
    </Sub>
  );
}

function FundamentalPages({
  intentColumn,
  sourceColumn,
  projectId,
  website,
  intent,
  audit,
  fixedUrl,
}: {
  intentColumn: string;
  sourceColumn: string;
  projectId: string;
  website: string;
  intent: (key: string, name: string) => import('react').JSX.Element;
  audit: import('react').JSX.Element;
  fixedUrl: (
    key: string,
    name: string,
    fallback?: string,
  ) => import('react').JSX.Element;
}) {
  const { t } = useTranslation();
  return (
    <Sub title={t('startingPoint.platform.fundamental')}>
      <PageTable
        columns={[
          t('startingPoint.platform.page'),
          t('startingPoint.platform.url'),
          intentColumn,
          sourceColumn,
        ]}
      >
        <tr>
          <td className={`${cell} font-medium`}>
            {t('startingPoint.platform.home')}
          </td>
          <td className={cell}>
            <Link
              to='/projects/$projectId/passport'
              params={{ projectId }}
              className='inline-flex h-8 items-center rounded-md border border-line px-2 text-sm hover:bg-canvas'
            >
              {website || t('startingPoint.platform.setWebsite')}
            </Link>
          </td>
          {intent('fixed:home', t('startingPoint.platform.home'))}
          {audit}
        </tr>
        <tr>
          <td className={`${cell} font-medium`}>
            {t('startingPoint.platform.contacts')}
          </td>
          <td className={cell}>
            {fixedUrl('contacts', t('startingPoint.platform.contacts'))}
          </td>
          {intent('fixed:contacts', t('startingPoint.platform.contacts'))}
          {audit}
        </tr>
      </PageTable>
    </Sub>
  );
}

function LegalSection({
  value,
  model,
  set,
  fixedUrl,
  intent,
  audit,
}: {
  value: PlatformDoc;
  model: LegalModel;
  set: (patch: Partial<PlatformDoc>, save?: boolean) => void;
  fixedUrl: (key: string, name: string, fallback?: string) => ReactNode;
  intent: (key: string, name: string) => ReactNode;
  audit: ReactNode;
}) {
  const { t } = useTranslation();
  const [help, setHelp] = useRememberedDisclosure<string | null>(
    'platform-legal-help',
    null,
  );
  const groups = [
    ...new Set(model.questions.map((q) => QUESTIONS[q.question].group)),
  ];
  return (
    <div className='flex flex-col gap-2'>
      <RememberedDetails
        preference='platform:LegalSection'
        className='rounded-lg border border-line px-3 py-2'
      >
        <summary className='flex cursor-pointer flex-wrap gap-x-4 text-sm'>
          <span aria-live='polite'>
            {t('startingPoint.platform.legalSummary', {
              required: model.required,
              unknown: model.unknown,
              done: model.urls_done,
              total: model.urls_total,
            })}
          </span>
          <span className='text-ink-muted'>
            {t('startingPoint.platform.legalAnswers', {
              answered: model.answered,
              count: model.question_count,
            })}
          </span>
        </summary>
        <p className='mt-2 text-xs text-ink-muted'>
          {t('startingPoint.platform.legalIntro')}
        </p>
        {groups.map((group) => (
          <fieldset key={group} className='mt-3 flex flex-col gap-3'>
            <legend className='text-xs font-semibold text-ink-muted'>
              {t(`startingPoint.platform.groups.${group}`)}
            </legend>
            {model.questions
              .filter((q) => QUESTIONS[q.question].group === group)
              .map(({ question }) => {
                const current = value.legal[question];
                const hintId = `legal-hint-${question}`;
                return (
                  <label key={question} className='flex flex-col gap-1 text-sm'>
                    <span>
                      {t(`startingPoint.platform.questions.${question}.label`)}
                    </span>
                    <small id={hintId} className='text-xs text-ink-muted'>
                      {t(`startingPoint.platform.questions.${question}.hint`)}
                    </small>
                    <select
                      aria-describedby={hintId}
                      value={current == null ? '' : String(current)}
                      onChange={(e) => {
                        const next =
                          QUESTIONS[question].options.find(
                            (o) => String(o) === e.target.value,
                          ) ?? null;
                        set(
                          { legal: { ...value.legal, [question]: next } },
                          true,
                        );
                      }}
                      className={`${select} max-w-xl`}
                    >
                      <option value=''>
                        {t('startingPoint.platform.clarify')}
                      </option>
                      {QUESTIONS[question].options.map((o) => (
                        <option key={String(o)} value={String(o)}>
                          {t(
                            `startingPoint.platform.questions.${question}.options.${String(o)}`,
                          )}
                        </option>
                      ))}
                    </select>
                  </label>
                );
              })}
          </fieldset>
        ))}
      </RememberedDetails>
      <PageTable
        columns={[
          t('startingPoint.platform.legalPageColumn'),
          t('startingPoint.platform.legalUrlColumn'),
          t('startingPoint.platform.intent'),
          t('startingPoint.platform.source'),
        ]}
      >
        {model.rows.map((row) => {
          const name = t(`startingPoint.platform.legalPages.${row.page}`);
          const helpId = `legal-help-${row.page}`;
          const label =
            row.page === 'user_agreement' && row.label === 'unknown'
              ? 'unknown_rules'
              : row.label;
          return (
            <tr key={row.page} className={row.needed ? '' : 'opacity-50'}>
              <td className={cell}>
                <div className='font-medium'>{name}</div>
                <div className='text-xs text-ink-muted'>
                  <span>{t(`startingPoint.platform.labels.${label}`)}</span> ·{' '}
                  <button
                    type='button'
                    aria-label={t('startingPoint.platform.whenRequiredLabel', {
                      name,
                    })}
                    aria-expanded={help === row.page}
                    aria-controls={helpId}
                    onClick={() => setHelp(help === row.page ? null : row.page)}
                    className='underline-offset-2 hover:underline'
                  >
                    {t('startingPoint.platform.whenRequired')}
                  </button>
                </div>
                <p
                  id={helpId}
                  hidden={help !== row.page}
                  className='mt-1 max-w-xl text-xs'
                >
                  {t(`startingPoint.platform.help.${row.page}`)}{' '}
                  <a
                    href={t(`startingPoint.platform.helpUrls.${row.page}`)}
                    target='_blank'
                    rel='noopener noreferrer'
                    className='underline'
                  >
                    {t('startingPoint.platform.sourceLink')}
                  </a>
                </p>
              </td>
              <td className={cell}>
                {row.banner ? (
                  <span className='text-xs text-ink-muted'>
                    {t('startingPoint.platform.bannerValue')}
                  </span>
                ) : row.in_offer ? (
                  <span className='text-xs text-ink-muted'>
                    {t('startingPoint.platform.inOffer')}
                  </span>
                ) : (
                  fixedUrl(row.url_key, name, row.url)
                )}
              </td>
              {row.banner ? (
                <td className={`${cell} text-xs`}>
                  {t('startingPoint.platform.banner')}
                </td>
              ) : (
                intent(`fixed:${row.page}`, name)
              )}
              {audit}
            </tr>
          );
        })}
      </PageTable>
      <small className='text-xs text-ink-muted'>
        {t('startingPoint.platform.legalNote')}
      </small>
    </div>
  );
}

function UrlField({
  name,
  value,
  onChange,
  onCommit,
  onFromName,
}: {
  name: string;
  value: string;
  onChange: (v: string) => void;
  onCommit: () => void;
  onFromName: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex items-center gap-1'>
      {!value.trim() && !!urlSlug(name) && (
        <Button
          variant='ghost'
          className='!h-7 !px-2 text-xs whitespace-nowrap'
          aria-label={t('startingPoint.platform.fromNameLabel', { name })}
          onClick={onFromName}
        >
          {t('startingPoint.platform.fromName')}
        </Button>
      )}
      <input
        data-platform-url
        aria-label={t('startingPoint.platform.urlLabel', { name })}
        inputMode='url'
        autoCapitalize='none'
        autoCorrect='off'
        spellCheck={false}
        placeholder={t('startingPoint.platform.urlPlaceholder')}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onBlur={onCommit}
        className={input}
      />
    </div>
  );
}

function Sub({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className='flex flex-col gap-2'>
      <span className='text-xs font-semibold tracking-wide text-ink-muted uppercase'>
        {title}
      </span>
      {children}
    </div>
  );
}

function PageTable({
  columns,
  children,
}: {
  columns: string[];
  children: ReactNode;
}) {
  return (
    <div className='overflow-x-auto'>
      <table className='w-full border-collapse text-left text-sm'>
        <thead className='text-xs text-ink-muted'>
          <tr>
            {withListKeys(columns).map(({ item: c, key }) => (
              <th key={key} className={cell}>
                {c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>{children}</tbody>
      </table>
    </div>
  );
}

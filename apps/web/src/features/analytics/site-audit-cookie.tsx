import {
  type BlockStatus,
  type CookieAudit,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { api } from '../../lib/api';
import { jump } from '../starting-point/company-foundation-model';
import { LazyDetails } from '../starting-point/lazy-details';
import { AuditPill, k, type Save, Text } from './site-audit-parts';

const ck = `${k}.cookie`;
const P = 'legal_cookie_banner_';
const SECTIONS = [
  'legal_cookie_banner_hero',
  'legal_cookie_banner_actions',
] as const;
const ACTIONS: Record<string, string[]> = {
  none: [],
  notice_only: [],
  accept: ['accept'],
  accept_settings: ['accept', 'settings'],
  accept_reject: ['accept', 'reject'],
  accept_reject_settings: ['accept', 'reject', 'settings'],
};
const MODES = [
  'notice_only',
  'accept',
  'accept_settings',
  'accept_reject',
  'accept_reject_settings',
];
const ZONES = ['ru', 'eu', 'ru_eu', 'other'];
const WIDGET: [string, number?][] = [
  ['heading'],
  ['intro', 4],
  ['accept'],
  ['reject'],
  ['settings'],
  ['settingsTitle'],
  ['settingsIntro', 3],
  ['confirm'],
];
const TILDA = {
  projects: 'https://tilda.ru/projects/',
  cookie: 'https://help-ru.tilda.cc/cookies-consent',
  chrome: 'https://help-ru.tilda.cc/header-footer',
};
const REOPEN = '#opencookiebanner';
const input = 'rounded-lg border border-line bg-surface px-2 py-1.5';
const button = 'self-start rounded border border-line px-2 py-0.5 text-xs';

/** Opens the folds around a control and focuses it (legacy `cookieV130FocusField`). */
function focus(id: string) {
  const el = document.getElementById(id);
  if (!el) return;
  for (
    let d = el.closest('details');
    d;
    d = d.parentElement?.closest('details') ?? null
  )
    d.open = true;
  const target = el.matches('input, select, textarea')
    ? el
    : el.querySelector<HTMLElement>('input, select, textarea');
  el.scrollIntoView({ block: 'nearest' });
  (target ?? el).focus({ preventScroll: true });
}

function Ext({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a
      className='underline'
      href={href}
      target='_blank'
      rel='noopener noreferrer'
    >
      {children} ↗
    </a>
  );
}

function Select({
  id,
  label,
  value,
  options,
  onChange,
}: {
  id?: string;
  label: string;
  value: string;
  options: [string, string][];
  onChange: (value: string) => void;
}) {
  return (
    <label className='flex flex-col gap-1 text-xs'>
      <span className='text-ink-muted'>{label}</span>
      <select
        id={id}
        className={input}
        value={value}
        onChange={(e) => onChange(e.target.value)}
      >
        {options.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );
}

/** «Cookie-баннер с согласием · Компания» (docs/domain/01-gates-0-2.md «Cookie-баннер с согласием · Компания»). */
export function CookieCard({
  projectId,
  status,
  decision,
  cookie,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  cookie: CookieAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const [copied, setCopied] = useState('');
  const params = {
    params: { path: { id: projectId, card: 'cookie' as const } },
  };
  const setField = (key: string, value: string) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/cards/{card}/fields', {
          ...params,
          body: { key, value },
        }),
      ),
    );
  const approve = () =>
    void save(() =>
      unwrap(
        api.POST('/api/projects/{id}/site-audit/cookie/approve', {
          params: { path: { id: projectId } },
        }),
      ),
    );
  const value = (key: string) => cookie.fields[key] ?? '';
  const text = (key: string) => value(P + key);
  const { config, message: m } = cookie;
  const docName = (kind: string) => t(`${ck}.documents.${kind}`);
  const answerName = (q: string) => t(`${ck}.answers.${q}`);

  const reason = (() => {
    if (m.kind === 'clarify') return t(`${ck}.messages.clarify`);
    return t(`${ck}.messages.${m.kind}`);
  })();
  const planFields = (
    <CookiePlanFields cookie={cookie} value={value} setField={setField} />
  );

  const copy = (content: string) => {
    if (!content) return setCopied(t(`${ck}.copyEmpty`));
    navigator.clipboard.writeText(content).then(
      () => setCopied(t(`${ck}.copied`)),
      () => setCopied(t(`${ck}.copyFailed`)),
    );
  };
  const docLines = cookie.documents.map((d) => `${docName(d.kind)} — ${d.url}`);
  const field = (
    key: string,
    label: string,
    rows?: number,
    fallback?: string,
  ) => (
    <div id={`cookie-text-${key}`} key={key}>
      <Text
        label={label}
        value={cookie.fields[P + key] ?? fallback ?? ''}
        multiline={rows != null}
        rows={rows}
        onSave={(v) => setField(P + key, v)}
      />
    </div>
  );

  const prior = decision ? (
    <p className='text-xs text-ink-muted'>
      {t(`${ck}.prior`, {
        decision: t(
          `${k}.${decision === 'implemented' ? 'implemented' : 'exclude'}`,
        ),
      })}
    </p>
  ) : null;

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:cookie`}
      anchor='site-audit-cookie'
      className='rounded-lg border border-line'
      bodyClassName='flex flex-col gap-4 border-t border-line p-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
          <span className='font-medium'>{t(`${k}.cards.cookie`)}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      <aside
        className='flex flex-col gap-2 rounded-lg border border-line bg-canvas p-3 text-xs'
        role='status'
      >
        <p>{reason}</p>
        <CookieNextAction
          cookie={cookie}
          projectId={projectId}
          approve={approve}
        />
      </aside>
      {config ? (
        <T972Editor
          cookie={cookie}
          field={field}
          planFields={planFields}
          setField={setField}
          approve={
            ['approve', 'changed'].includes(m.kind) ? (
              <CookieApproveButton approve={approve} />
            ) : null
          }
          verify={
            cookie.approved ? (
              <CookieVerificationLink projectId={projectId} />
            ) : null
          }
          copy={() =>
            copy(
              [
                ...[...WIDGET.map(([key]) => key), 'reopenLabel'].map(
                  (key) =>
                    `${t(`${ck}.t972.fields.${key}`)}: ${config.text[key] ?? ''}`,
                ),
                ...config.categories
                  .filter((c) => c.enabled)
                  .map((c) => `${c.title}\n${c.description}`),
                ...docLines,
                `${t(`${ck}.t972.policy`)}: ${config.policy}`,
                `${t(`${ck}.t972.widgetCopy`)}: ${t(`${ck}.t972.${config.widget_always ? 'widgetOn' : 'widgetOff'}`)}`,
                `${t(`${ck}.t972.reopenCopy`)}: ${REOPEN}`,
              ].join('\n\n'),
            )
          }
          copied={copied}
          notes={<Notes cookie={cookie} setField={setField} />}
        />
      ) : (
        <>
          <SimpleEditor
            cookie={cookie}
            field={field}
            setField={setField}
            copy={() => {
              const active =
                cookie.mode === 'none' ? [] : (ACTIONS[cookie.mode] ?? []);
              const keys = [
                'heading',
                'intro',
                ...active,
                ...(cookie.needs_policy_link && cookie.mode !== 'none'
                  ? ['policy']
                  : []),
              ];
              const values = keys
                .map(text)
                .map((v) => v.trim())
                .filter(Boolean);
              copy(values.length ? [...values, ...docLines].join('\n\n') : '');
            }}
            copied={copied}
            docName={docName}
          />
          {cookie.mode !== 'none' && (
            <RememberedDetails
              preference='site-audit-cookie:CookieCard'
              className='rounded-lg border border-line'
            >
              <summary className='cursor-pointer px-3 py-2 text-sm'>
                {cookie.tilda
                  ? t(`${ck}.setup.noticeTitle`)
                  : t(`${ck}.setup.title`)}
              </summary>
              <div className='flex flex-col gap-2 border-t border-line p-3 text-xs'>
                {cookie.tilda && (
                  <Ext href={TILDA.projects}>{t(`${ck}.openTilda`)}</Ext>
                )}
                <ol className='list-decimal pl-5'>
                  {(
                    t(`${ck}.setup.steps`, { returnObjects: true }) as string[]
                  ).map((s) => (
                    <li key={s}>{s}</li>
                  ))}
                </ol>
                <Ext href={TILDA.cookie}>{t(`${ck}.helpCookie`)}</Ext>
                <Ext href={TILDA.chrome}>{t(`${ck}.helpChrome`)}</Ext>
              </div>
            </RememberedDetails>
          )}
          <CookieSources
            planFields={planFields}
            projectId={projectId}
            cookie={cookie}
            answerName={answerName}
            prior={prior}
          />
        </>
      )}
    </LazyDetails>
  );
}

function CookiePlanFields({
  cookie,
  value,
  setField,
}: {
  cookie: CookieAudit;
  value: (key: string) => string;
  setField: (key: string, value: string) => void;
}) {
  const { t } = useTranslation();
  const modeLabel = (mode: string) => t(`${ck}.modes.${mode}`);
  // «Согласуемые действия посетителя»: reject-capable modes when consent is required.
  const modeOptions = [
    ...(cookie.none_allowed ? ['none'] : []),
    ...MODES.filter(
      (x) => !cookie.requires_consent || (ACTIONS[x] ?? []).includes('reject'),
    ),
  ];
  const saved = value('cookie_mode');
  if (saved && !modeOptions.includes(saved)) modeOptions.push(saved);
  return (
    <div className='grid gap-3 sm:grid-cols-2'>
      <Select
        id='cookie-zone'
        label={t(`${ck}.zone`)}
        value={value('cookie_zone')}
        options={[
          ['', t(`${ck}.zoneAuto`)],
          ...ZONES.map((z): [string, string] => [z, t(`${ck}.zones.${z}`)]),
        ]}
        onChange={(v) => setField('cookie_zone', v)}
      />
      <Select
        id='cookie-mode'
        label={t(`${ck}.mode`)}
        value={saved}
        options={[
          [
            '',
            `${t(`${ck}.auto`)} · ${modeOptions.includes(cookie.auto_mode) ? modeLabel(cookie.auto_mode) : t(`${ck}.byTerms`)}`,
          ],
          ...modeOptions.map((x): [string, string] => [x, modeLabel(x)]),
        ]}
        onChange={(v) => setField('cookie_mode', v)}
      />
    </div>
  );
}

function CookieApproveButton({ approve }: { approve: () => void }) {
  const { t } = useTranslation();
  return (
    <button type='button' className={button} onClick={approve}>
      {t(`${ck}.approve`)}
    </button>
  );
}

function CookieVerificationLink({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: 'traffic-readiness' }}
      className='self-start text-xs underline'
    >
      {t(`${ck}.openVerification`)}
    </Link>
  );
}

function CookieNextAction({
  cookie,
  projectId,
  approve,
}: {
  cookie: CookieAudit;
  projectId: string;
  approve: () => void;
}) {
  const { t } = useTranslation();
  const { config, message: m } = cookie;
  const answerName = (q: string) => t(`${ck}.answers.${q}`);
  const focusButton = (id: string, label: string) => (
    <button type='button' className={button} onClick={() => focus(id)}>
      {label}
    </button>
  );
  switch (m.kind) {
    case 'clarify':
      return (
        <button
          type='button'
          className={button}
          onClick={() => jump('marketing-system')}
        >
          {t(`${ck}.openAnswer`, { name: answerName(m.question) })}
        </button>
      );
    case 'privacy_url':
      return (
        <button
          type='button'
          className={button}
          onClick={() => jump('marketing-system')}
        >
          {t(`${ck}.openPrivacyUrl`)}
        </button>
      );
    case 'zone':
      return focusButton('cookie-zone', t(`${ck}.actions.zone`));
    case 'choose_reject':
    case 'three_actions':
      return focusButton('cookie-mode', t(`${ck}.actions.mode`));
    case 'categories':
      return focusButton(
        'cookie-category-analytics',
        t(`${ck}.actions.categories`),
      );
    case 'fill_text':
    case 'fill_widget':
    case 'fill_category':
      return focusButton(`cookie-text-${m.field}`, t(`${ck}.actions.text`));
    case 'approve':
    case 'changed':
      return config ? null : <CookieApproveButton approve={approve} />;
    case 'approved':
      return config ? null : <CookieVerificationLink projectId={projectId} />;
    default:
      return null;
  }
}

function CookieSources({
  planFields,
  projectId,
  cookie,
  answerName,
  prior,
}: {
  planFields: import('react').JSX.Element;
  projectId: string;
  cookie: CookieAudit;
  answerName: (q: string) => string;
  prior: import('react').JSX.Element | null;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='site-audit-cookie:CookieSources'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-sm'>
        {t(`${ck}.sources`)}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3 text-xs'>
        {planFields}
        <dl className='grid gap-2 sm:grid-cols-[auto_1fr]'>
          <dt>
            <Link
              to='/projects/$projectId/passport'
              params={{ projectId }}
              className='underline'
            >
              {t(`${ck}.home`)}
            </Link>
          </dt>
          <dd>
            {cookie.home || t(`${ck}.noAddress`)}
            {cookie.home && cookie.home_from_platform
              ? ` · ${t(`${ck}.usedInGate0`)}`
              : ''}
          </dd>
          <dt>
            <button
              type='button'
              className='underline'
              onClick={() => jump('marketing-system')}
            >
              {t(`${ck}.privacyUrl`)}
            </button>
          </dt>
          <dd>
            {cookie.documents.find((d) => d.kind === 'privacy')?.url ||
              t(`${ck}.noAddress`)}
          </dd>
          {cookie.answers.map((a) => (
            <div key={a.question} className='contents'>
              <dt>
                <button
                  type='button'
                  className='underline'
                  onClick={() => jump('marketing-system')}
                >
                  {answerName(a.question)} · Gate 0
                </button>
              </dt>
              <dd>
                {a.value
                  ? t(
                      `startingPoint.platform.questions.${a.question}.options.${a.value}`,
                    )
                  : t(`${ck}.toFill`)}
              </dd>
            </div>
          ))}
        </dl>
        <p>
          <strong>{t(`${ck}.zone`)}</strong> ·{' '}
          {cookie.zone
            ? t(`${ck}.zones.${cookie.zone}`)
            : t(`${ck}.zoneUnknown`)}
          {cookie.zone && cookie.zone_auto ? ` · ${t(`${ck}.fromGate2`)}` : ''}
        </p>
        <Ext href={t('startingPoint.platform.helpUrls.cookie_banner')}>
          {t(`${ck}.requirements`)}
        </Ext>
        {prior}
      </div>
    </RememberedDetails>
  );
}

type FieldFn = (
  key: string,
  label: string,
  rows?: number,
  fallback?: string,
) => ReactNode;

/** «Макет баннера» without T972 (legacy `guruCookieBannerEditor`). */
function SimpleEditor({
  cookie,
  field,
  setField,
  copy,
  copied,
  docName,
}: {
  cookie: CookieAudit;
  field: FieldFn;
  setField: (key: string, value: string) => void;
  copy: () => void;
  copied: string;
  docName: (kind: string) => string;
}) {
  const { t } = useTranslation();
  const none = cookie.mode === 'none';
  const active = none ? [] : (ACTIONS[cookie.mode] ?? []);
  const policy = !none && cookie.needs_policy_link;
  const archived = ['accept', 'reject', 'settings', 'policy'].filter(
    (key) =>
      !active.includes(key) &&
      !(key === 'policy' && policy) &&
      (cookie.fields[P + key] ?? '').trim(),
  );
  const label = (key: string) => t(`${ck}.fields.${key}`);
  return (
    <RememberedDetails
      preference='site-audit-cookie:SimpleEditor'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-sm'>
        {t(`${ck}.${none ? 'savedTexts' : 'layout'}`)}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3'>
        {field('heading', label('heading'))}
        {field('intro', label('intro'), 3)}
        {active.map((key) => field(key, label(key)))}
        {cookie.documents.length > 0 && (
          <div className='flex flex-col gap-1 text-xs'>
            {cookie.documents.map((d, i) => (
              <Ext key={d.url} href={d.url}>
                {(i === 0 && cookie.fields[`${P}policy`]?.trim()) ||
                  docName(d.kind)}
              </Ext>
            ))}
          </div>
        )}
        {policy && (
          <RememberedDetails
            preference='site-audit-cookie:SimpleEditor:2'
            className='rounded-lg border border-line'
          >
            <summary className='cursor-pointer px-3 py-2 text-xs'>
              {label('policy')}
            </summary>
            <div className='border-t border-line p-3'>
              {field('policy', label('policy'))}
            </div>
          </RememberedDetails>
        )}
        <button type='button' className={button} onClick={copy}>
          {t(`${ck}.copy`)}
        </button>
        {copied && (
          <span className='text-xs text-ink-muted' role='status'>
            {copied}
          </span>
        )}
        <RememberedDetails
          preference='site-audit-cookie:SimpleEditor:3'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-3 py-2 text-xs'>
            {t(`${ck}.options`)}
          </summary>
          <div className='flex flex-col gap-3 border-t border-line p-3'>
            {SECTIONS.map((s, i) => (
              <fieldset
                key={s}
                className='flex flex-col gap-2 rounded-lg border border-line p-3'
              >
                <legend className='px-1 text-xs font-medium'>
                  {t(`${ck}.sections.${i ? 'actions' : 'text'}`)}
                </legend>
                <Select
                  label={t(`${ck}.aiMode`)}
                  value={
                    cookie.fields[`${s}__mode`] === 'not_needed'
                      ? 'not_needed'
                      : 'needed'
                  }
                  options={[
                    ['needed', t(`${ck}.yes`)],
                    ['not_needed', t(`${ck}.no`)],
                  ]}
                  onChange={(v) => setField(`${s}__mode`, v)}
                />
                <Text
                  label={t(`${ck}.result`)}
                  value={cookie.fields[`${s}__result`] ?? ''}
                  multiline
                  onSave={(v) => setField(`${s}__result`, v)}
                />
                <Text
                  label={t(`${ck}.proof`)}
                  value={cookie.fields[`${s}__proof`] ?? ''}
                  onSave={(v) => setField(`${s}__proof`, v)}
                />
              </fieldset>
            ))}
            {archived.length > 0 && (
              <RememberedDetails
                preference='site-audit-cookie:SimpleEditor:4'
                className='rounded-lg border border-line'
              >
                <summary className='cursor-pointer px-3 py-2 text-xs'>
                  {t(`${ck}.archived`)}
                </summary>
                <div className='flex flex-col gap-2 border-t border-line p-3'>
                  {archived.map((key) => field(key, label(key)))}
                </div>
              </RememberedDetails>
            )}
          </div>
        </RememberedDetails>
      </div>
    </RememberedDetails>
  );
}

/** «Ранее сохранённые заметки» of the T972 editor: notes kept from the plain layout. */
function Notes({
  cookie,
  setField,
}: {
  cookie: CookieAudit;
  setField: (key: string, value: string) => void;
}) {
  const { t } = useTranslation();
  const sections = SECTIONS.map((s, i) => ({
    s,
    name: t(`${ck}.t972.notes.${i ? 'actions' : 'widget'}`),
  })).filter(
    ({ s }) =>
      cookie.fields[`${s}__result`] ||
      cookie.fields[`${s}__proof`] ||
      cookie.fields[`${s}__mode`] === 'not_needed',
  );
  if (!sections.length) return null;
  return (
    <RememberedDetails
      preference='site-audit-cookie:Notes'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-xs'>
        {t(`${ck}.t972.notes.title`)}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3'>
        {sections.map(({ s, name }) => (
          <div key={s} className='flex flex-col gap-2'>
            {cookie.fields[`${s}__result`] && (
              <Text
                label={`${name} · ${t(`${ck}.t972.notes.result`)}`}
                value={cookie.fields[`${s}__result`] ?? ''}
                multiline
                onSave={(v) => setField(`${s}__result`, v)}
              />
            )}
            {cookie.fields[`${s}__proof`] && (
              <Text
                label={`${name} · ${t(`${ck}.t972.notes.proof`)}`}
                value={cookie.fields[`${s}__proof`] ?? ''}
                onSave={(v) => setField(`${s}__proof`, v)}
              />
            )}
            <Select
              label={`${name} · ${t(`${ck}.t972.notes.mode`)}`}
              value={
                cookie.fields[`${s}__mode`] === 'not_needed'
                  ? 'not_needed'
                  : 'needed'
              }
              options={[
                ['needed', t(`${ck}.yes`)],
                ['not_needed', t(`${ck}.no`)],
              ]}
              onChange={(v) => setField(`${s}__mode`, v)}
            />
          </div>
        ))}
      </div>
    </RememberedDetails>
  );
}

/** The T972 editor (legacy `guruCookieT972Editor`): six steps from the widget to publication. */
function T972Editor({
  cookie,
  field,
  planFields,
  setField,
  approve,
  verify,
  copy,
  copied,
  notes,
}: {
  cookie: CookieAudit;
  field: FieldFn;
  planFields: ReactNode;
  setField: (key: string, value: string) => void;
  approve: ReactNode;
  verify: ReactNode;
  copy: () => void;
  copied: string;
  notes: ReactNode;
}) {
  const { t } = useTranslation();
  const tk = `${ck}.t972`;
  const config = cookie.config!;
  const fieldLabel = (key: string) => t(`${tk}.fields.${key}`);
  const links = cookie.documents.map((d, i) => ({
    url: d.url,
    name: t(`${ck}.documents.${d.kind}`),
    label:
      i === 0
        ? config.policy || t(`${ck}.documents.${d.kind}`)
        : t(`${ck}.documents.${d.kind}`),
  }));
  const step = (n: number, children: ReactNode) => (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-3'>
      <h3 className='font-medium'>{t(`${tk}.steps.${n}`)}</h3>
      {children}
    </section>
  );
  const p = (key: string) => (
    <p className='text-xs text-ink-muted'>{t(`${tk}.${key}`)}</p>
  );
  return (
    <div className='flex flex-col gap-3'>
      {step(
        1,
        <>
          <Ext href={TILDA.projects}>{t(`${ck}.openTilda`)}</Ext>
          {p('widgetIntro')}
          {WIDGET.map(([key, rows]) =>
            field(key, fieldLabel(key), rows, config.text[key]),
          )}
        </>,
      )}
      {step(
        2,
        <>
          {p('categoriesIntro')}
          {config.categories.map((c) => (
            <fieldset
              key={c.id}
              className='flex flex-col gap-2 rounded-lg border border-line p-3'
            >
              <legend className='px-1 text-xs font-medium'>
                {t(`${tk}.categories.${c.id}`)}
              </legend>
              {c.id === 'essential' ? (
                <p className='text-xs text-ink-muted'>{t(`${tk}.always`)}</p>
              ) : (
                <Select
                  id={`cookie-category-${c.id}`}
                  label={t(`${tk}.usage`)}
                  value={c.choice}
                  options={[
                    [
                      '',
                      `${t(`${ck}.auto`)} · ${t(`${tk}.${c.known ? 'known' : 'unknown'}`)}`,
                    ],
                    ['yes', t(`${tk}.used`)],
                    ['no', t(`${tk}.notUsed`)],
                  ]}
                  onChange={(v) => setField(`cookie_category_${c.id}`, v)}
                />
              )}
              {field(
                `${c.id}Title`,
                t(`${tk}.categoryTitle`),
                undefined,
                c.title,
              )}
              {field(
                `${c.id}Description`,
                t(`${tk}.categoryDescription`),
                2,
                c.description,
              )}
              {!c.enabled && (
                <p className='text-xs text-ink-muted'>{t(`${tk}.disabled`)}</p>
              )}
            </fieldset>
          ))}
        </>,
      )}
      {step(
        3,
        <>
          {p('documentsIntro')}
          {links.length ? (
            <>
              <dl className='grid gap-1 text-xs sm:grid-cols-[auto_1fr]'>
                {links.map((l) => (
                  <div key={l.url} className='contents'>
                    <dt>{l.name}</dt>
                    <dd>
                      <a
                        className='underline'
                        href={l.url}
                        target='_blank'
                        rel='noopener noreferrer'
                      >
                        {l.url}
                      </a>
                    </dd>
                  </div>
                ))}
              </dl>
              {field('policy', t(`${tk}.policy`), undefined, config.policy)}
              {!cookie.documents.some((d) => d.kind === 'cookie') &&
                p('cookiePolicyHint')}
            </>
          ) : (
            <button
              type='button'
              className={button}
              onClick={() => jump('marketing-system')}
            >
              {t(`${tk}.setPrivacyUrl`)}
            </button>
          )}
        </>,
      )}
      {step(
        4,
        <>
          {p('reopenIntro')}
          <Select
            label={t(`${tk}.widgetAlways`)}
            value={config.widget_always ? '' : 'no'}
            options={[
              ['', t(`${tk}.widgetOn`)],
              ['no', t(`${tk}.widgetOffFooter`)],
            ]}
            onChange={(v) => setField('cookie_widget_always', v)}
          />
          {field(
            'reopenLabel',
            fieldLabel('reopenLabel'),
            undefined,
            config.text.reopenLabel,
          )}
          <label className='flex flex-col gap-1 text-xs'>
            <span className='text-ink-muted'>{t(`${tk}.reopenUrl`)}</span>
            <input className={input} readOnly value={REOPEN} />
          </label>
          {planFields}
        </>,
      )}
      {step(
        5,
        <>
          {p('previewIntro')}
          <Preview cookie={cookie} links={links} />
          {approve}
          <button type='button' className={button} onClick={copy}>
            {t(`${tk}.copy`)}
          </button>
          {copied && (
            <span className='text-xs text-ink-muted' role='status'>
              {copied}
            </span>
          )}
        </>,
      )}
      {step(
        6,
        <>
          <ol className='list-decimal pl-5 text-xs'>
            {(t(`${tk}.publish`, { returnObjects: true }) as string[]).map(
              (s) => (
                <li key={s}>{s}</li>
              ),
            )}
          </ol>
          {verify}
          <Ext href={TILDA.cookie}>{t(`${tk}.help`)}</Ext>
          <Ext href={TILDA.chrome}>{t(`${ck}.helpChrome`)}</Ext>
        </>,
      )}
      {notes}
    </div>
  );
}

/** «Предпросмотр»: try the buttons and the settings window (legacy `guruCookieT972Interact`). */
function Preview({
  cookie,
  links,
}: {
  cookie: CookieAudit;
  links: { url: string; label: string }[];
}) {
  const { t } = useTranslation();
  const config = cookie.config!;
  const optional = config.categories.filter(
    (c) => c.enabled && c.id !== 'essential',
  );
  const [view, setView] = useState<'banner' | 'settings' | 'closed'>('banner');
  const [choices, setChoices] = useState<Record<string, boolean>>({});
  const [status, setStatus] = useState('');
  const close = (next: Record<string, boolean>) => {
    setChoices(next);
    setView('closed');
    const names = optional.filter((c) => next[c.id]).map((c) => c.title);
    setStatus(
      names.length
        ? t(`${ck}.t972.chosen`, { names: names.join(', ') })
        : t(`${ck}.t972.essentialOnly`),
    );
  };
  const all = (on: boolean) =>
    Object.fromEntries(optional.map((c) => [c.id, on]));
  const b = (key: string, onClick: () => void) => (
    <button type='button' className={button} onClick={onClick}>
      {config.text[key]}
    </button>
  );
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-dashed border-line p-3 text-xs'>
      {view === 'banner' && (
        <section className='flex flex-col gap-2'>
          <h4 className='font-medium'>{config.text.heading}</h4>
          <p>{config.text.intro}</p>
          {links.map((l) => (
            <Ext key={l.url} href={l.url}>
              {l.label}
            </Ext>
          ))}
          <div className='flex flex-wrap gap-2'>
            {b('accept', () => close(all(true)))}
            {b('reject', () => close(all(false)))}
            {b('settings', () => setView('settings'))}
          </div>
        </section>
      )}
      {view === 'settings' && (
        <section className='flex flex-col gap-2'>
          <h4 className='font-medium'>{config.text.settingsTitle}</h4>
          <p>{config.text.settingsIntro}</p>
          {config.categories
            .filter((c) => c.enabled)
            .map((c) => (
              <label key={c.id} className='flex items-start gap-2'>
                <input
                  type='checkbox'
                  checked={c.id === 'essential' || Boolean(choices[c.id])}
                  disabled={c.id === 'essential'}
                  onChange={(e) =>
                    setChoices({ ...choices, [c.id]: e.target.checked })
                  }
                />
                <span className='flex flex-col'>
                  <strong>{c.title}</strong>
                  <small>{c.description}</small>
                </span>
              </label>
            ))}
          {b('confirm', () => close(choices))}
        </section>
      )}
      {view === 'closed' && config.widget_always && (
        <button
          type='button'
          className={button}
          onClick={() => setView('banner')}
        >
          {t(`${ck}.t972.openWidget`)}
        </button>
      )}
      <button
        type='button'
        className='underline'
        onClick={() => setView('banner')}
      >
        {config.text.reopenLabel}
      </button>
      {view === 'closed' && status && (
        <p className='text-ink-muted' role='status'>
          {status}
        </p>
      )}
    </div>
  );
}

import type {
  DirectImportStatus,
  YandexResource,
  YandexSource,
  YandexSources,
  YandexSourceView,
} from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

export const k = 'passportSources';
export type Panel = 'guide' | 'details';
/** Several resources found: «Выберите ресурс проекта». */
export type Pending = { options: YandexResource[]; selected: string };

/** Where each guide sends the owner (legacy `GURU_PASSPORT_DELEGATION`); labels are in i18n `passportSources.docs`. */
const LINKS: Record<YandexSource, { home: string; docs: string[] }> = {
  webmaster: {
    home: 'https://webmaster.yandex.ru/',
    docs: ['https://yandex.ru/support/webmaster/ru/service/rights-management'],
  },
  metrika: {
    home: 'https://metrika.yandex.ru/',
    docs: ['https://yandex.ru/support/metrica/ru/general/access'],
  },
  wordstat: {
    home: 'https://console.yandex.cloud/',
    docs: ['https://aistudio.yandex.ru/ru/docs/search-api/concepts/wordstat'],
  },
  direct: {
    home: 'https://direct.yandex.ru/',
    docs: [
      'https://yandex.ru/support/direct/ru/campaigns/mcc',
      'https://yandex.ru/support/direct/ru/campaigns/representatives',
      'https://yandex.ru/dev/direct/doc/ru/concepts/access',
    ],
  },
};

/** Legacy resource label: name · site · account · №id. */
export const resourceLabel = (
  r: Pick<YandexResource, 'id' | 'name' | 'owner' | 'site'>,
) =>
  [r.name, r.site, r.owner, r.id ? `№${r.id}` : ''].filter(Boolean).join(' · ');

/** «Как предоставить доступ» (legacy `guruPassportSourceGuide`). */
export function Guide({
  view,
  sources,
}: {
  view: YandexSourceView;
  sources: YandexSources;
}) {
  const { t } = useTranslation();
  const [copied, setCopied] = useState('');
  const s = view.source;
  const steps = t(`${k}.steps.${s}`, { returnObjects: true }) as string[];
  const labels = t(`${k}.docs.${s}`, { returnObjects: true }) as string[];
  const r = view.resource;
  const value =
    s === 'webmaster'
      ? sources.target
      : s === 'metrika'
        ? r?.id || sources.counter
        : r?.owner || r?.id || '';
  const login = view.state === 'reauthorize' ? '' : (view.account?.login ?? '');
  const role = view.account?.role ?? '';
  const copy = () =>
    navigator.clipboard.writeText(login).then(
      () => setCopied(t(`${k}.copied`)),
      () => setCopied(t(`${k}.copyFailed`)),
    );
  return (
    <div
      id={`passport-${s}-guide`}
      className='mt-3 flex flex-col gap-2 text-sm'
    >
      {s !== 'wordstat' && (
        <div className='flex flex-col gap-1'>
          <p>
            {t(`${k}.resource.${s}`)} · {value || t(`${k}.unconfirmed`)}
            {value && !r && s !== 'webmaster' ? t(`${k}.fromSettings`) : ''}
          </p>
          <p>
            {t(`${k}.login`)} · {login || t(`${k}.unconfirmed`)}
            {s === 'direct' && login && role ? ` · ${role}` : ''}
            {login && (
              <button
                type='button'
                className='ml-2 text-brand underline'
                onClick={() => void copy()}
              >
                {t(`${k}.copyLogin`)}
              </button>
            )}
          </p>
          {s === 'direct' && login && roleKey(view) && (
            <p className='text-ink-muted'>
              {t(`${k}.directRole.${roleKey(view)}`)}
            </p>
          )}
          <p role='status' className='text-ink-muted'>
            {noteText(t, view, sources.target)}
          </p>
        </div>
      )}
      <h4 className='font-semibold'>{t(`${k}.whatTitle`)}</h4>
      <p>{t(`${k}.what.${s}`)}</p>
      <h4 className='font-semibold'>{t(`${k}.stepsTitle`)}</h4>
      <ol className='list-decimal pl-5'>
        <li>
          <a
            href={LINKS[s].home}
            target='_blank'
            rel='noopener noreferrer'
            className='text-brand underline'
          >
            {t(`${k}.open.${s}`)}
          </a>
          .
        </li>
        {steps.map((step) => (
          <li key={step}>{step}</li>
        ))}
      </ol>
      <h4 className='font-semibold'>{t(`${k}.checkTitle`)}</h4>
      <p>{t(`${k}.check.${s}`)}</p>
      <p>
        {LINKS[s].docs.map((href, i) => (
          <span key={href}>
            {i > 0 && ' · '}
            <a
              href={href}
              target='_blank'
              rel='noopener noreferrer'
              className='text-brand underline'
            >
              {labels[i]}
            </a>
          </span>
        ))}
      </p>
      {copied && (
        <span role='status' className='text-ink-muted'>
          {copied}
        </span>
      )}
    </div>
  );
}

/** The Direct role note of the guide (legacy role variants); `CLIENT` depends on the representative role. */
function roleKey(v: YandexSourceView) {
  const role = v.account?.role ?? '';
  const rep = v.account?.representative ?? '';
  if (role === 'AGENCY' || role === 'SUBCLIENT') return role;
  if (role === 'CLIENT' && rep === 'CHIEF') return 'CHIEF';
  return role === 'CLIENT' && rep && rep !== 'UNKNOWN' ? 'OTHER' : '';
}

function noteText(
  t: (key: string, o?: Record<string, unknown>) => string,
  v: YandexSourceView,
  target: string,
) {
  if (v.note === 'denied') {
    const code =
      v.error ?? (v.state === 'reauthorize' ? 'authorization_revoked' : '');
    return (
      t(`${k}.deniedPrefix`) +
      t(`${k}.actions.${code}`, { defaultValue: t(`${k}.deniedFallback`) })
    );
  }
  if (!target) return t(`${k}.noSite`);
  return t(`${k}.note.${v.note}`);
}

/** «Последнее обновление»: the time of the newest API import and «данные по <дата>» (legacy `lastSuccess`,
 * `observedThrough`); null = «Не выполнялось». */
export function updatedText(
  s: DirectImportStatus | undefined,
  t: (key: string, o?: Record<string, unknown>) => string,
  language: string,
) {
  if (!s?.updated_at) return null;
  const at = new Date(s.updated_at).toLocaleString(language, {
    dateStyle: 'short',
    timeStyle: 'short',
  });
  return s.data_through
    ? t(`${k}.directImport.through`, { at, date: s.data_through })
    : at;
}

type DetailsProps = {
  view: YandexSourceView;
  /** Direct: the API import, for «Последнее обновление». */
  updated?: DirectImportStatus;
  pending: Pending | undefined;
  busy: boolean;
  checking: boolean;
  onChoose: (selected: string) => void;
  onCheck: () => void;
  onReauthorize: () => void;
  onDisconnect: () => void;
  /** Direct: «Найти кампании» for the named advertiser login. */
  onAdvertiser: (login: string) => void;
};

/** «Подробности» (legacy `guruPassportSourceDetails`) with «Отключить». */
export function Details({
  view,
  updated,
  pending,
  busy,
  checking,
  onChoose,
  onCheck,
  onReauthorize,
  onDisconnect,
  onAdvertiser,
}: DetailsProps) {
  const { t, i18n } = useTranslation();
  const s = view.source;
  const wordstat = s === 'wordstat';
  const authorized = view.state === 'authorized' || view.state === 'connected';
  const a = view.account;
  const account = wordstat
    ? authorized
      ? t(`${k}.facts.serverKey`)
      : t(`${k}.facts.accountValue`)
    : authorized && a
      ? `${a.login || a.id || t(`${k}.facts.authorizedValue`)}${a.role ? ` · ${a.role}` : ''}`
      : t(`${k}.facts.accountValue`);
  const api =
    view.state === 'connected'
      ? t(`${k}.facts.apiConfirmed`)
      : view.access === 'forbidden'
        ? t(`${k}.facts.apiDenied`)
        : t(`${k}.facts.apiValue`);
  const checked = view.checked_at
    ? new Date(view.checked_at).toLocaleString(i18n.language, {
        dateStyle: 'short',
        timeStyle: 'short',
      })
    : t(`${k}.facts.checkedValue`);
  const facts: [string, string][] = [
    ['account', account],
    [
      'resource',
      view.resource
        ? resourceLabel(view.resource)
        : t(`${k}.facts.resourceValue`),
    ],
    ['api', api],
    ['checked', checked],
    [
      'updated',
      updatedText(updated, t, i18n.language) ?? t(`${k}.facts.updatedValue`),
    ],
  ];
  if (s === 'direct' && view.resource?.campaigns?.length)
    facts.splice(2, 0, ['campaigns', view.resource.campaigns.join(', ')]);
  if (view.error) facts.push(['diagnostics', view.error]);
  const button =
    'rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-50';
  return (
    <div
      id={`passport-${s}-details`}
      className='mt-3 flex flex-col gap-3 text-sm'
    >
      <dl className='grid grid-cols-[auto_1fr] gap-x-4 gap-y-1'>
        {facts.map(([f, value]) => (
          <div key={f} className='contents'>
            <dt className='text-ink-muted'>
              {f === 'campaigns'
                ? t(`${k}.advertiser.campaigns`)
                : t(`${k}.facts.${f}`)}
            </dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
      {!!pending?.options.length && (
        <label className='flex flex-col gap-1'>
          {t(`${k}.chooseResource`)}
          <select
            id={`passport-${s}-choice`}
            className='rounded-lg border border-line bg-surface px-2 py-1'
            value={pending.selected}
            onChange={(e) => onChoose(e.target.value)}
          >
            <option value=''>{t(`${k}.notChosen`)}</option>
            {pending.options.map((o) => (
              <option key={o.id} value={o.id}>
                {resourceLabel(o)}
              </option>
            ))}
          </select>
        </label>
      )}
      {s === 'direct' && authorized && (
        <AdvertiserForm view={view} busy={busy} onSubmit={onAdvertiser} />
      )}
      {!wordstat && (authorized || view.state === 'reauthorize') && (
        <div className='flex flex-wrap gap-2'>
          {authorized && (
            <button
              type='button'
              className={button}
              disabled={busy}
              onClick={onCheck}
            >
              {checking ? t(`${k}.checking`) : t(`${k}.checkRights`)}
            </button>
          )}
          <button
            type='button'
            className={button}
            disabled={busy}
            onClick={onReauthorize}
          >
            {t(`${k}.reauthorize`)}
          </button>
          <button
            type='button'
            className={button}
            disabled={busy}
            onClick={onDisconnect}
          >
            {t(`${k}.disconnect`)}
          </button>
        </div>
      )}
    </div>
  );
}

/** Direct «Логин рекламодателя»: the advertiser whose campaigns belong to the project (a managed advertiser or an
 * agency sub-client); the API calls then send its `Client-Login`. */
function AdvertiserForm({
  view,
  busy,
  onSubmit,
}: {
  view: YandexSourceView;
  busy: boolean;
  onSubmit: (login: string) => void;
}) {
  const { t } = useTranslation();
  const [login, setLogin] = useState(view.advertiser);
  return (
    <form
      className='flex flex-col gap-1'
      onSubmit={(e) => {
        e.preventDefault();
        onSubmit(login.trim());
      }}
    >
      <label htmlFor='passport-direct-advertiser'>
        {t(`${k}.advertiser.label`)}
      </label>
      <div className='flex flex-wrap gap-2'>
        <input
          id='passport-direct-advertiser'
          className='rounded-lg border border-line bg-surface px-2 py-1'
          value={login}
          maxLength={100}
          autoComplete='off'
          spellCheck={false}
          onChange={(e) => setLogin(e.target.value)}
        />
        <button
          type='submit'
          disabled={busy}
          className='rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-50'
        >
          {t(`${k}.advertiser.find`)}
        </button>
      </div>
      <p className='text-ink-muted'>{t(`${k}.advertiser.hint`)}</p>
    </form>
  );
}

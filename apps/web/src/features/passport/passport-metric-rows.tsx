import type {
  PassportFact,
  PassportMetricKind,
  PassportMetricRow,
  PassportRange,
  PassportScope,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { actionText } from './passport-sources';

const k = 'passportMetrics';

type T = (key: string, o?: Record<string, unknown>) => string;

const number = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 2 });

/** `YYYY-MM-DD` → `DD.MM.YYYY`, as the legacy passport shows dates. */
export function day(value: string | undefined, fallback: string) {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value)
    ? value.split('-').reverse().join('.')
    : fallback;
}

function rangeText(t: T, r: PassportRange | null | undefined) {
  return r
    ? `${day(r.start, t(`${k}.noDate`))} - ${day(r.end, t(`${k}.noDate`))}`
    : t(`${k}.undefined`);
}

const money = (currency: string) =>
  currency === 'RUB' ? ' ₽' : currency ? ` ${currency}` : '';

/** A value with its unit (legacy `guruPassportV7Rows` `format`). */
function valueText(f: PassportFact, kind: PassportMetricKind) {
  const unit =
    kind === 'pct'
      ? '%'
      : kind === 'duration'
        ? ' с'
        : kind === 'money'
          ? money(f.currency)
          : '';
  return number.format(f.value) + unit;
}

function signed(value: number, suffix: string) {
  return (
    (value > 0 ? '+' : value < 0 ? '−' : '') +
    number.format(Math.abs(value)) +
    suffix
  );
}

function deltaUnit(t: T, kind: PassportMetricKind, currency: string) {
  if (kind === 'pct') return t(`${k}.unit.pp`);
  if (kind === 'money') return money(currency);
  if (kind === 'position') return t(`${k}.unit.position`);
  if (kind === 'duration') return t(`${k}.unit.seconds`);
  return '';
}

const sameRange = (
  a: PassportRange | null | undefined,
  b: PassportRange | null | undefined,
) => !!a && !!b && a.start === b.start && a.end === b.end;

const time = (iso: string) =>
  new Date(iso).toLocaleString('ru-RU', {
    timeZone: 'Europe/Moscow',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });

/** The text of a missing value or of «Динамика» when a side is missing. */
function reasonText(t: T, r: PassportMetricRow, cell: boolean) {
  const reason = r.phase;
  if (!reason) return t(`${k}.noData`);
  if (reason === 'fetch_failed')
    return cell
      ? t(`${k}.reason.fetch_failed`)
      : t(`${k}.fetchFailed`, { text: actionText(t, r.code ?? '', 'metrika') });
  if (reason === 'notice' && r.code)
    return actionText(
      t,
      r.code,
      r.provider === 'direct' ? 'direct' : 'metrika',
    );
  return t(`${k}.reason.${reason}`);
}

function Value({
  row,
  fact,
  missing,
  expected,
}: {
  row: PassportMetricRow;
  fact: PassportFact | null | undefined;
  missing: boolean;
  expected: PassportRange | null | undefined;
}) {
  const { t } = useTranslation();
  if (!fact)
    return (
      <span className='text-xs text-ink-muted'>
        {missing ? t(`${k}.notCalculated`) : reasonText(t, row, true)}
      </span>
    );
  return (
    <div className='text-xs'>
      <strong className='text-sm font-semibold'>
        {valueText(fact, row.kind)}
      </strong>
      {!sameRange(fact.period, expected) && (
        <div className='text-ink-muted'>
          {t(`${k}.availableSlice`, { range: rangeText(t, fact.period) })}
        </div>
      )}
      {fact.partial && (
        <div className='text-status-problem'>{t(`${k}.partialSlice`)}</div>
      )}
    </div>
  );
}

function Dynamics({ row }: { row: PassportMetricRow }) {
  const { t } = useTranslation();
  const c = row.change;
  const why = row.why
    ? reasonText(t, row, false)
    : row.compare_why
      ? t(`${k}.compareWhy.${row.compare_why}`)
      : '';
  const tone =
    c?.tone === 'good'
      ? 'text-status-ready'
      : c?.tone === 'bad'
        ? 'text-status-problem'
        : '';
  const headline = !c
    ? t(`${k}.notEvaluated`)
    : c.headline === 'percent'
      ? signed(c.relative ?? 0, '%')
      : t(`${k}.headline.${c.headline}`);
  const unit = deltaUnit(t, row.kind, row.right?.currency ?? '');
  return (
    <div className='text-xs'>
      <span
        className={c ? `font-medium ${tone}` : ''}
        data-passport-metric-delta={c ? '' : undefined}
      >
        {headline}
      </span>
      {c && (
        <div className={tone}>
          {t(`${k}.outcome`, {
            trend: t(`${k}.trend.${c.trend}`),
            delta: signed(c.change, unit),
          })}
        </div>
      )}
      {why && <div className='text-ink-muted'>{why}</div>}
    </div>
  );
}

function Detail({
  label,
  fact,
  row,
}: {
  label: string;
  fact: PassportFact | null | undefined;
  row: PassportMetricRow;
}) {
  const { t } = useTranslation();
  if (!fact) return null;
  const text = [
    rangeText(t, fact.period),
    t(`${k}.api`, { provider: t(`${k}.provider.${fact.provider}`) }),
    fact.received_at ? time(fact.received_at) : '',
  ]
    .filter(Boolean)
    .join(' · ');
  return <p>{t(label, { text: `${text} · ${valueText(fact, row.kind)}` })}</p>;
}

/** «Исходные / Текущие показатели / Динамика» (legacy `guruPassportV7Rows`). */
export function Rows({ scope }: { scope: PassportScope }) {
  const { t } = useTranslation();
  const preliminary =
    scope.status === 'preliminary' || scope.status === 'awaiting_statistics';
  const page = Boolean(scope.landing);
  const name = (r: PassportMetricRow) =>
    page && (r.metric === 'traffic' || r.metric === 'visitors')
      ? t(`${k}.pageMetric.${r.metric}`)
      : t(`${k}.metric.${r.metric}`);
  const header = (r: PassportRange | null | undefined) =>
    r && scope.covered
      ? t(`${k}.headerDays`, { range: rangeText(t, r), n: scope.covered })
      : rangeText(t, r);
  const expectedBefore = scope.display_before ?? scope.timing.before;
  const expectedAfter = scope.display_after ?? scope.timing.after;
  return (
    <div className='flex flex-col text-sm'>
      <div className='grid grid-cols-[2fr_1fr_1fr_1fr] gap-3 border-b border-line pb-2 text-xs'>
        <span />
        <div data-passport-metric-target='baseline'>
          <strong>{t(`${k}.baseline`)}</strong>
          <small className='block text-ink-muted'>
            {header(scope.display_before)}
          </small>
        </div>
        <div data-passport-metric-target='current'>
          <strong>{t(`${k}.current`)}</strong>
          <small className='block text-ink-muted'>
            {header(scope.display_after)}
          </small>
        </div>
        <div>
          <strong>{t(`${k}.dynamics`)}</strong>
          <small className='block text-ink-muted'>
            {t(`${k}.dynamicsNote`)}
            {preliminary ? t(`${k}.preliminary`) : ''}
          </small>
        </div>
      </div>
      {scope.rows.map((r) => {
        const known = Boolean(r.left || r.right);
        const provider = r.right?.provider ?? r.left?.provider ?? r.provider;
        const source = t(`${k}.provider.${provider}`);
        return (
          <section
            key={r.metric}
            data-passport-metric={r.metric}
            className='grid grid-cols-[2fr_1fr_1fr_1fr] gap-3 border-b border-line py-2'
          >
            <div>
              <strong className='font-medium'>{name(r)}</strong>
              <span className='block text-xs text-ink-muted'>
                {known ? source : t(`${k}.expected`, { source })}
              </span>
              {known && (
                <details className='mt-1 text-xs text-ink-muted'>
                  <summary className='cursor-pointer'>
                    {t(`${k}.sourceDetails`)}
                  </summary>
                  <Detail label={`${k}.baselineSlice`} fact={r.left} row={r} />
                  <Detail label={`${k}.currentSlice`} fact={r.right} row={r} />
                </details>
              )}
            </div>
            <Value
              row={r}
              fact={r.left}
              missing={r.left_missing}
              expected={expectedBefore}
            />
            <Value
              row={r}
              fact={r.right}
              missing={r.right_missing}
              expected={expectedAfter}
            />
            <Dynamics row={r} />
          </section>
        );
      })}
    </div>
  );
}

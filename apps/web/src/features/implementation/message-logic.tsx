import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type {
  BlockStatus,
  MessageFact,
  MessageFactId,
  MessageLogic,
  MessageReviewVerdict,
  MessageSummaryPart,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { LazyDetails } from '../starting-point/lazy-details';
import { ProductFoundationPanel } from '../starting-point/product-foundation';
import { StatusPill } from '../starting-point/status-pill';
import { type MessageScope, messageLogicQuery } from './message-query';

const k = 'implementation.message';
const v = `${k}.logicView`;
const linkCls = 'text-xs font-medium underline underline-offset-2';
const disclosure = 'rounded-lg border border-line';
const summaryCls = 'cursor-pointer px-4 py-3 font-medium';

/** «Методологическая основа»: the references the live block lists, in its order. */
const METHODS = [
  [
    'kotler',
    'https://www.pearson.com/en-us/subject-catalog/p/marketing-management/P200000010451/9780138277505',
  ],
  [
    'fiveA',
    'https://www.wiley.com/en-us/marketing-4.0-moving-from-traditional-to-digital-p-9781119341147',
  ],
  [
    'christensen',
    'https://www.christenseninstitute.org/theory/jobs-to-be-done/',
  ],
  [
    'jung',
    'https://www.loc.gov/exhibits/red-book-of-carl-jung/jungs-cultural-legacy.html',
  ],
  ['bernays', 'https://www.gutenberg.org/files/61364/61364-h/61364-h.htm'],
  [
    'apple',
    'https://stevejobsarchive.com/artifact/the-apple-marketing-philosophy',
  ],
] as const;

/** Where a fact's field lives on its gate page (the block's anchor). */
const COMPANY_ANCHORS: Partial<Record<MessageFactId, string>> = {
  brand: 'gate0-block-brand-purpose',
  result: 'gate0-block-brand-purpose',
  goal: 'gate0-block-project-goal',
  metric: 'gate0-block-project-goal',
  forecast: 'gate0-block-project-goal',
  audience: 'gate0-block-segmentation',
  problem: 'gate0-block-segmentation',
  company_segments: 'gate0-block-segmentation',
  difference: 'gate0-block-positioning',
  usp: 'gate0-block-usp',
  offer: 'gate0-block-offer',
  action: 'gate0-block-offer',
  benefit: 'gate0-block-offer',
  emotion: 'gate0-block-offer',
  proof: 'gate0-block-offer',
  company_offers: 'gate0-block-offer',
  demand: 'gate0-block-keyword-foundation',
  intent: 'gate0-block-keyword-foundation',
  company_profile: 'gate0-block-basic-info',
  observations: 'analytics-company-demand',
  competitors: 'analytics-company-comparison',
  market_notes: 'analytics-company-comparison',
  route: 'g2-company-domain',
  route_check: 'g2-company-domain',
  lead_check: 'g2-company-leads',
  metric_check: 'g2-company-yandex-metrika',
};
const PRODUCT_ANCHORS: Partial<Record<MessageFactId, string>> = {
  brand: 'gate0-block-brand-purpose',
  goal: 'gate0-block-project-goal',
  observations: 'product-demand-block',
  price: 'product-card-price',
  product_card_description: 'product-card-description',
  result: 'product-card-result',
  proof: 'product-card-conditions',
  competitors: 'product-comparison-block',
  market_notes: 'product-comparison-block',
  ltv: 'product-customer-lifecycle',
  repeat: 'product-customer-lifecycle',
  metric: 'unit-economics-block',
  forecast: 'unit-economics-block',
  route: 'g2-product-landing',
  route_check: 'g2-product-landing',
  lead_check: 'g2-product-lead',
  metric_check: 'g2-group-yandex',
};
const UNIT_FACTS: MessageFactId[] = ['ltv', 'repeat', 'metric', 'forecast'];

const VERDICTS: MessageReviewVerdict[] = [
  'ready',
  'partial',
  'unconfirmed',
  'conflict',
];
const TONE: Record<MessageReviewVerdict, BlockStatus> = {
  ready: 'ready',
  partial: 'in_progress',
  unconfirmed: 'not_started',
  conflict: 'problem',
};

type Ctx = { scope: MessageScope; product: boolean };

/**
 * «Логика формирования + Проверка и источники» (docs/domain/02-gates-3-5.md «Логика формирования · факты
 * сообщения»): «Стратегическая основа», «Исходные данные и источники», «Сверка с 10 вопросами маркетинга» and
 * «Методологическая основа». The facts load on the first open.
 */
export function MessageLogicPanel({ scope }: { scope: MessageScope }) {
  const { t } = useTranslation();
  return (
    <LazyDetails
      className={disclosure}
      bodyClassName='flex flex-col gap-3 border-t border-line px-4 py-3'
      summary={<summary className={summaryCls}>{t(`${k}.logic`)}</summary>}
    >
      <Body scope={scope} />
    </LazyDetails>
  );
}

function Body({ scope }: { scope: MessageScope }) {
  const { t } = useTranslation();
  const query = useQuery(messageLogicQuery(scope));
  const ctx: Ctx = { scope, product: scope.productId !== undefined };
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  if (!query.data) return <Skeleton className='h-24' />;
  const data = query.data;
  return (
    <>
      <RememberedDetails preference='message-logic:Body' className={disclosure}>
        <summary className={summaryCls}>{t(`${v}.strategy`)}</summary>
        <div className='flex flex-col gap-3 border-t border-line px-4 py-3'>
          {ctx.product && scope.productId && (
            <ProductFoundationPanel
              projectId={scope.projectId}
              productId={scope.productId}
            />
          )}
          <SourceList ctx={ctx} facts={data.strategy} />
        </div>
      </RememberedDetails>
      <Sources ctx={ctx} data={data} />
      <Decision ctx={ctx} data={data} />
      <Review ctx={ctx} data={data} />
      <RememberedDetails
        preference='message-logic:Body:2'
        className={disclosure}
      >
        <summary className={summaryCls}>{t(`${k}.methods`)}</summary>
        <ul className='flex flex-col gap-3 border-t border-line px-4 py-3'>
          {METHODS.map(([key, href]) => (
            <li key={key}>
              <strong>{t(`${k}.method.${key}.title`)}</strong>
              <p className='text-ink-muted'>{t(`${k}.method.${key}.text`)}</p>
              <a
                href={href}
                target='_blank'
                rel='noopener noreferrer'
                className={linkCls}
              >
                {t(`${k}.method.${key}.link`)} ↗
              </a>
            </li>
          ))}
        </ul>
      </RememberedDetails>
    </>
  );
}

function Sources({ ctx, data }: { ctx: Ctx; data: MessageLogic }) {
  const { t } = useTranslation();
  const count = data.sources.length;
  return (
    <RememberedDetails
      preference='message-logic:Sources'
      className={disclosure}
    >
      <summary
        className={`${summaryCls} flex flex-wrap items-center justify-between gap-2`}
      >
        <span>{t(`${v}.sources`)}</span>
        <span className='text-xs font-normal text-ink-muted'>
          {t(`${v}.fragments`, { count })}
        </span>
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-4 py-3'>
        <p className='text-ink-muted'>
          {t(count ? `${v}.sourceNote` : `${v}.sourceNoteEmpty`)}
        </p>
        <SourceList ctx={ctx} facts={data.sources} />
        {data.missing.length > 0 && (
          <RememberedDetails preference='message-logic:Sources:2'>
            <summary className='cursor-pointer font-medium'>
              {t(`${v}.emptySources`, { n: data.missing.length })}
            </summary>
            <div className='mt-3'>
              <SourceList ctx={ctx} facts={data.missing} />
            </div>
          </RememberedDetails>
        )}
      </div>
    </RememberedDetails>
  );
}

function SourceList({ ctx, facts }: { ctx: Ctx; facts: MessageFact[] }) {
  return (
    <div className='flex flex-col gap-2'>
      {facts.map((f) => (
        <SourceRow key={f.id} ctx={ctx} fact={f} />
      ))}
    </div>
  );
}

/** The gate page and anchor of a fact's field; `null` when it has none. */
function target(ctx: Ctx, fact: MessageFact) {
  if (!fact.gate) return null;
  const anchors = ctx.product ? PRODUCT_ANCHORS : COMPANY_ANCHORS;
  const fallback =
    ctx.product && fact.gate === 'starting-point'
      ? 'gate0-block-product'
      : undefined;
  return { gate: fact.gate, hash: anchors[fact.id] ?? fallback };
}

function SourceLink({
  ctx,
  fact,
  children,
  label,
}: {
  ctx: Ctx;
  fact: MessageFact;
  children: string;
  label?: string;
}) {
  const to = target(ctx, fact);
  if (!to) return <>{children}</>;
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId: ctx.scope.projectId, gateSlug: to.gate }}
      hash={to.hash}
      aria-label={label}
      className='underline underline-offset-2'
    >
      {children}
    </Link>
  );
}

function SourceRow({ ctx, fact }: { ctx: Ctx; fact: MessageFact }) {
  const { t } = useTranslation();
  const gate =
    fact.gate_number !== null && fact.gate_number !== undefined
      ? t(`${v}.gate`, { n: fact.gate_number })
      : '';
  return (
    <article className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'>
      <div className='flex flex-wrap items-baseline gap-x-3 gap-y-1'>
        {gate && <span className='text-xs text-ink-muted'>{gate}</span>}
        <strong>
          <SourceLink
            ctx={ctx}
            fact={fact}
            label={t(`${v}.openSource`, { gate, label: fact.label })}
          >
            {fact.label}
          </SourceLink>
        </strong>
        <span className='ml-auto text-xs text-ink-muted'>
          {fact.status_label}
        </span>
      </div>
      <p className={fact.value ? 'whitespace-pre-wrap' : 'text-ink-muted'}>
        {fact.preview}
      </p>
      {fact.items.length > 0 && (
        <RememberedDetails preference={`fact:${fact.id}`}>
          <summary className='cursor-pointer text-xs font-medium'>
            {t(`${v}.fullList`, { n: fact.items.length })}
          </summary>
          <ul className='mt-2 list-disc pl-5'>
            {withListKeys(fact.items).map(({ item: item, key }) => (
              <li key={key}>{item}</li>
            ))}
          </ul>
        </RememberedDetails>
      )}
      {fact.full_text && (
        <RememberedDetails preference={`fact-note:${fact.id}`}>
          <summary className='cursor-pointer text-xs font-medium'>
            {t(`${v}.fullText`)}
          </summary>
          <p className='mt-2 whitespace-pre-wrap'>{fact.value}</p>
        </RememberedDetails>
      )}
    </article>
  );
}

/**
 * «Gate 0 · Оффер компании ↗» (the passport and unit economics name their place instead); with `short` the button
 * reads «<short> ↗» and names the source in its aria label.
 */
function SourceButton({
  ctx,
  fact,
  short,
}: {
  ctx: Ctx;
  fact: MessageFact;
  short?: string;
}) {
  const { t } = useTranslation();
  const section =
    fact.id === 'company_profile'
      ? t(`${v}.passport`)
      : t(`${v}.gate`, { n: fact.gate_number ?? 0 });
  const label =
    ctx.product && UNIT_FACTS.includes(fact.id) ? t(`${v}.unit`) : fact.label;
  const full = t(`${v}.sourceButton`, { section, label });
  return (
    <span className={linkCls}>
      <SourceLink
        ctx={ctx}
        fact={fact}
        label={short ? `${short} · ${full.replace(/ ↗$/, '')}` : undefined}
      >
        {short ? t(`${v}.shortSource`, { label: short }) : full}
      </SourceLink>
    </span>
  );
}

/** A fact text of the summary: the cut value and «Полный текст» with the whole one. */
function SummaryText({ part }: { part: MessageSummaryPart }) {
  const { t } = useTranslation();
  return (
    <>
      <p>{part.text}</p>
      {part.full_text && (
        <RememberedDetails preference='message-logic:SummaryText'>
          <summary className='cursor-pointer text-xs font-medium'>
            {t(`${v}.fullText`)}
          </summary>
          <p className='mt-2 whitespace-pre-wrap'>{part.full_text}</p>
        </RememberedDetails>
      )}
    </>
  );
}

function SummaryPartView({
  ctx,
  part,
}: {
  ctx: Ctx;
  part: MessageSummaryPart;
}) {
  switch (part.kind) {
    case 'text':
      return <SummaryText part={part} />;
    case 'plain':
      return <p>{part.text}</p>;
    case 'muted':
      return <p className='text-ink-muted'>{part.text}</p>;
    case 'link':
      return part.fact ? (
        <div>
          <SourceButton
            ctx={ctx}
            fact={part.fact}
            short={part.text || undefined}
          />
        </div>
      ) : null;
  }
}

/**
 * «Смысловая основа и согласование» without a draft: the rail «Кому? … Что должен сделать клиент?» and the summary.
 * The draft editor, «Собрать черновик» and «Сверить и подтвердить» need draft storage (not ported).
 */
function Decision({ ctx, data }: { ctx: Ctx; data: MessageLogic }) {
  const { t } = useTranslation();
  const stages = ['discover', 'consider', 'return'] as const;
  return (
    <RememberedDetails
      preference='message-logic:Decision'
      className={disclosure}
    >
      <summary className={summaryCls}>{t(`${v}.decision`)}</summary>
      <div className='flex flex-col gap-4 border-t border-line px-4 py-3'>
        <ol className='flex flex-col gap-3'>
          {data.formulation.map((step) => (
            <li
              key={step.label}
              className='flex flex-col gap-1 border-l-2 border-line pl-3'
            >
              <p>
                <strong>{step.label}</strong>
              </p>
              {step.stages ? (
                <ul className='flex flex-col gap-0.5'>
                  {stages.map((s) => (
                    <li key={s}>
                      <strong>{t(`${k}.stages.${s}.title`)}</strong> ·{' '}
                      {t(`${k}.stages.${s}.purpose`)}
                    </li>
                  ))}
                </ul>
              ) : step.entries.length ? (
                withListKeys(step.entries).map(({ item: e, key }) => (
                  <p key={key}>
                    {e.text}{' '}
                    <small className='text-ink-muted'>{e.status}</small>
                  </p>
                ))
              ) : (
                <p className='text-ink-muted'>{step.note}</p>
              )}
              {step.links.length > 0 && (
                <div className='flex flex-wrap gap-2'>
                  {step.links.map((f) => (
                    <SourceButton key={f.id} ctx={ctx} fact={f} />
                  ))}
                </div>
              )}
            </li>
          ))}
        </ol>
        <div className='flex flex-col gap-3'>
          {data.summary.map((row, i) => (
            <div key={row.title} className='contents'>
              <section className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'>
                <h4 className='text-xs font-medium text-ink-muted'>
                  {row.title}
                </h4>
                {row.parts.map((part, j) => (
                  <SummaryPartView key={j} ctx={ctx} part={part} />
                ))}
              </section>
              {i === 0 && data.intent_line && (
                <p className='text-xs text-ink-muted'>{data.intent_line}</p>
              )}
            </div>
          ))}
          <p className='text-xs text-ink-muted'>{t(`${v}.decisionNote`)}</p>
        </div>
      </div>
    </RememberedDetails>
  );
}

function Review({ ctx, data }: { ctx: Ctx; data: MessageLogic }) {
  const { t } = useTranslation();
  const tally = VERDICTS.map(
    (verdict) =>
      [
        verdict,
        data.review.filter((r) => r.verdict === verdict).length,
      ] as const,
  )
    .filter(([, n]) => n > 0)
    .map(([verdict, n]) =>
      t(`${v}.tallyItem`, { n, label: t(`${v}.verdict.${verdict}`) }),
    )
    .join(' / ');
  return (
    <RememberedDetails preference='message-logic:Review' className={disclosure}>
      <summary className={summaryCls}>{t(`${v}.review`)}</summary>
      <div className='flex flex-col gap-3 border-t border-line px-4 py-3'>
        <p className='text-ink-muted'>{t(`${v}.reviewIntro`)}</p>
        <p className='text-ink-muted'>{t(`${v}.formalPending`)}</p>
        <p className='text-ink-muted'>{t(`${v}.preliminary`, { tally })}</p>
        <RememberedDetails preference='message-logic:Review:2'>
          <summary className='cursor-pointer font-medium'>
            {t(`${v}.guide`)}
          </summary>
          <div className='mt-2 flex flex-col gap-1'>
            {[...VERDICTS, 'stale' as const].map((key) => (
              <p key={key}>
                <strong>{t(`${v}.verdict.${key}`)}</strong> ·{' '}
                {t(`${v}.guideRows.${key}`)}
              </p>
            ))}
          </div>
        </RememberedDetails>
        <div className='flex flex-col gap-2'>
          {data.review.map((row, i) => (
            <RememberedDetails
              preference={`message-review:${row.label}`}
              key={row.label}
              className='rounded-lg border border-line'
            >
              <summary className='flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2'>
                <span className='text-xs text-ink-muted'>
                  {String(i + 1).padStart(2, '0')}
                </span>
                <strong>{row.label}</strong>
                <span className='ml-auto'>
                  <StatusPill
                    status={TONE[row.verdict]}
                    label={t(`${v}.verdict.${row.verdict}`)}
                  />
                </span>
              </summary>
              <div className='flex flex-col gap-3 border-t border-line px-3 py-2'>
                <div>
                  <h5 className='text-xs font-medium text-ink-muted'>
                    {t(`${v}.answer`)}
                  </h5>
                  <p className='whitespace-pre-line'>{row.answer}</p>
                </div>
                <div>
                  <h5 className='text-xs font-medium text-ink-muted'>
                    {t(`${v}.why`, {
                      verdict: t(`${v}.verdict.${row.verdict}`),
                    })}
                  </h5>
                  <p>{row.reason}</p>
                </div>
                <div>
                  <h5 className='text-xs font-medium text-ink-muted'>
                    {t(`${v}.needed`)}
                  </h5>
                  <p>{row.needed}</p>
                </div>
                <div>
                  <h5 className='text-xs font-medium text-ink-muted'>
                    {t(`${v}.fix`)}
                  </h5>
                  <div className='flex flex-wrap gap-2'>
                    {row.fields.length
                      ? row.fields.map((f) => (
                          <SourceButton key={f.id} ctx={ctx} fact={f} />
                        ))
                      : t(`${v}.noFix`)}
                  </div>
                </div>
                <div>
                  <h5 className='text-xs font-medium text-ink-muted'>
                    {t(`${v}.basis`)}
                  </h5>
                  <div className='flex flex-wrap gap-2'>
                    {row.sources.length
                      ? row.sources.map((f) => (
                          <SourceButton key={f.id} ctx={ctx} fact={f} />
                        ))
                      : t(`${v}.noBasis`)}
                  </div>
                </div>
              </div>
            </RememberedDetails>
          ))}
        </div>
      </div>
    </RememberedDetails>
  );
}

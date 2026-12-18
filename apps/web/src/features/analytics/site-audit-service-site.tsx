import { withListKeys } from '../../lib/list-keys';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { SiteFlagged } from './site-audit-generic';
import { k, type SetField } from './site-audit-parts';
import {
  siteBox,
  SiteCtaField,
  siteField,
  SiteFrame,
  SiteInput,
  siteSmallButton,
} from './site-audit-site';
import {
  ServiceMedia,
  ServiceMediaCards,
  type SaveMedia,
} from './site-audit-service-media';
import { siteHeading } from './site-audit-site-model';
import { joinSiteCards, phoneMask, siteCards } from './site-audit-view';

const sk = `${k}.service`;
const s = `${sk}.site`;

/** A card of a page list (legacy `goat-product-condition-card-v515` look). */
const card =
  'flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line bg-surface p-5 max-[760px]:p-3.5';
/** A small muted label of a card («Кейс 1», «Шаг 2»…). */
const eyebrow =
  'text-[11px] leading-snug font-extrabold tracking-[0.04em] text-ink-muted uppercase';
/** A list card's text: the boxed page field, growing with its lines. */
const cardText = `${siteField} min-h-[52px] resize-y`;

/** One section of «Страница услуги» drawn as the service page the visitor sees, every text typed in place under its
 * caption with its «Статус элемента» (docs «Страница услуги · site-like page»). */
export function ServiceSectionPage({
  section,
  name,
  fields,
  setField,
  saveMedia,
}: {
  section: string;
  /** The catalog name: the H1 placeholder. */
  name: string;
  fields: Record<string, string>;
  setField: SetField;
  saveMedia: SaveMedia;
}) {
  const { t } = useTranslation();
  const label = (key: string) => t(`${sk}.fields.${key}.label`);
  const hint = (key: string) => t(`${sk}.fields.${key}.hint`);
  /** A text of the page with its caption and status; `draw` puts it in place. */
  const at = (
    key: string,
    draw: (text: { value: string; save: (value: string) => void }) => ReactNode,
    opts: { className?: string; inverse?: boolean } = {},
  ) => (
    <SiteFlagged
      key={key}
      name={key}
      label={label(key)}
      hint={hint(key)}
      fields={fields}
      setField={setField}
      className={opts.className}
      inverse={opts.inverse}
    >
      {draw}
    </SiteFlagged>
  );
  /** A text drawn as a page element by `className`. */
  const text = (
    key: string,
    className: string,
    opts: { multiline?: boolean; placeholder?: string } = {},
  ) =>
    at(key, ({ value, save }) => (
      <SiteInput
        label={label(key)}
        value={value}
        placeholder={opts.placeholder ?? hint(key)}
        multiline={opts.multiline}
        className={className}
        onSave={save}
      />
    ));
  const h2 = (key: string) => text(key, `${siteBox} w-full ${siteHeading.h2}`);
  const lead = (key: string, center = false) =>
    text(
      key,
      `${siteBox} w-full resize-y min-h-[42px] px-[11px] py-[9px] text-[clamp(16px,1.5vw,20px)] leading-normal font-semibold text-ink-muted ${center ? 'text-center' : ''}`,
      { multiline: true },
    );
  /** A CTA of the page: its text typed in the button. */
  const button = (
    key: string,
    variant: 'primary' | 'inverse' = 'primary',
    opts: { center?: boolean } = {},
  ) =>
    at(
      key,
      ({ value, save }) => (
        <span className={`flex ${opts.center ? 'justify-center' : ''}`}>
          <SiteCtaField
            label={label(key)}
            value={value}
            placeholder={hint(key)}
            variant={variant}
            onSave={save}
          />
        </span>
      ),
      { inverse: variant === 'inverse' },
    );
  /** A list text as cards of the page, each edited in place. */
  const cards = (
    key: string,
    opts: Omit<CardsProps, 'label' | 'value' | 'placeholder' | 'onSave'>,
  ) =>
    at(key, ({ value, save }) =>
      key === 'service_cases' || key === 'service_other_services' ? (
        <ServiceMediaCards
          source={value}
          field={
            key === 'service_cases'
              ? 'service_cases_media'
              : 'service_related_media'
          }
          fields={fields}
          save={saveMedia}
          label={label(key)}
          title={t(
            `${s}.${key === 'service_cases' ? 'caseImage' : 'serviceImage'}`,
          )}
          placeholder={hint(key)}
          min={opts.min}
          grid={opts.grid}
          pair={key === 'service_cases'}
          head={opts.head}
        />
      ) : (
        <Cards
          label={label(key)}
          value={value}
          placeholder={hint(key)}
          onSave={save}
          {...opts}
        />
      ),
    );
  const numbered = (n: number) => (
    <span className='grid size-8 flex-none place-items-center rounded-full bg-brand text-[13px] font-bold text-on-brand'>
      {n}
    </span>
  );

  let body: ReactNode;
  switch (section) {
    case 'service_hero':
      body = (
        <ServicePageHero
          at={at}
          label={label}
          hint={hint}
          text={text}
          name={name}
          lead={lead}
          button={button}
          photo={
            <ServiceMedia
              field='service_hero_media'
              title={t(`${s}.heroPhoto`)}
              fields={fields}
              save={saveMedia}
              pair
            />
          }
        />
      );
      break;
    case 'service_pain_solution':
      body = (
        <>
          {h2('service_pain_title')}
          {cards('service_pain_solutions', {
            min: 3,
            grid: '@2xl:grid-cols-3',
            head: () => (
              <span className={eyebrow}>
                {t(`${s}.pain`)}{' '}
                <span className='text-status-ready'>
                  → {t(`${s}.solution`)}
                </span>
              </span>
            ),
          })}
          {button('service_pain_button')}
        </>
      );
      break;
    case 'service_cases':
      body = (
        <ServiceCaseCards at={at} label={label} hint={hint} cards={cards} />
      );
      break;
    case 'service_process':
      body = (
        <>
          {h2('service_process_title')}
          {cards('service_process_steps', {
            min: 3,
            grid: '@2xl:grid-cols-[repeat(auto-fit,minmax(180px,1fr))]',
            head: (i) => (
              <span className='flex items-center gap-2.5'>
                {numbered(i + 1)}
                <span className={eyebrow}>{t(`${s}.step`, { n: i + 1 })}</span>
              </span>
            ),
          })}
          {at('service_video', ({ value, save }) => (
            <div className='flex w-full max-w-[560px] min-w-0 flex-col gap-2.5'>
              <span className='grid aspect-video w-full place-items-center rounded-[14px] border border-line bg-ink/[0.07]'>
                <span
                  aria-hidden='true'
                  className='grid size-14 place-items-center rounded-full bg-surface pl-1 text-xl text-ink shadow-sm'
                >
                  ▶
                </span>
              </span>
              <SiteInput
                label={label('service_video')}
                value={value}
                placeholder={hint('service_video')}
                className={siteField}
                onSave={save}
              />
            </div>
          ))}
          <ServiceMedia
            field='service_process_media'
            title={t(`${s}.processPhoto`)}
            fields={fields}
            save={saveMedia}
          />
          {button('service_process_buttons')}
        </>
      );
      break;
    case 'service_packages':
      body = (
        <>
          <div className='mx-auto flex w-full max-w-[760px] flex-col gap-4 text-center'>
            {text(
              'service_packages_title',
              `${siteBox} w-full ${siteHeading.h2} text-center`,
            )}
            {lead('service_packages_subtitle', true)}
            {text(
              'service_packages',
              `${siteField} min-h-[52px] resize-y text-center`,
              { multiline: true },
            )}
          </div>
          {cards('service_package_cards', {
            min: 3,
            grid: '@2xl:grid-cols-3',
            head: (i) => (
              <span className={eyebrow}>{t(`${s}.package`, { n: i + 1 })}</span>
            ),
          })}
        </>
      );
      break;
    case 'service_price':
      body = (
        <ServicePriceSection
          h2={h2}
          cards={cards}
          at={at}
          label={label}
          hint={hint}
          button={button}
        />
      );
      break;
    case 'service_faq':
      body = (
        <>
          {cards('service_faq', {
            min: 3,
            grid: '',
            row: true,
            add: 'addQuestion',
            head: (i) => (
              <span className='pt-2.5 text-[13px] font-extrabold text-ink-muted tabular-nums'>
                {t(`${s}.question`, { n: i + 1 })}
              </span>
            ),
            tail: (
              <span
                aria-hidden='true'
                className='pt-2 text-lg leading-none text-ink-muted'
              >
                +
              </span>
            ),
          })}
          {button('service_faq_button')}
        </>
      );
      break;
    case 'service_contacts':
      body = (
        <ServiceContactDetails text={text} at={at} label={label} hint={hint} />
      );
      break;
    case 'service_cross':
      body = (
        <ServiceRelatedCards
          at={at}
          label={label}
          hint={hint}
          button={button}
          cards={cards}
        />
      );
      break;
    default:
      return null;
  }
  return <SiteFrame>{body}</SiteFrame>;
}

function ServiceCaseCards({
  at,
  label,
  hint,
  cards,
}: {
  at: (
    key: string,
    draw: (text: { value: string; save: (value: string) => void }) => ReactNode,
    opts?: { className?: string; inverse?: boolean },
  ) => import('react').JSX.Element;
  label: (key: string) => string;
  hint: (key: string) => string;
  cards: (
    key: string,
    opts: Omit<CardsProps, 'label' | 'value' | 'placeholder' | 'onSave'>,
  ) => import('react').JSX.Element;
}) {
  const { t } = useTranslation();
  return (
    <>
      {at('service_cases_format', ({ value, save }) => (
        <span className='flex'>
          <SiteInput
            label={label('service_cases_format')}
            value={value}
            placeholder={hint('service_cases_format')}
            className={`${siteBox} field-sizing-content max-w-full min-w-[18ch] rounded-full px-4 py-1.5 text-[13px] font-semibold`}
            onSave={save}
          />
        </span>
      ))}
      {cards('service_cases', {
        min: 2,
        grid: '@xl:grid-cols-2',
        head: (i) => (
          <>
            <span className={eyebrow}>{t(`${s}.case`, { n: i + 1 })}</span>
          </>
        ),
      })}
      {cards('service_reviews', {
        min: 2,
        grid: '@xl:grid-cols-2',
        head: (i) => (
          <span className='flex items-center gap-3'>
            <span
              aria-hidden='true'
              className='size-12 flex-none rounded-full border border-line bg-ink/[0.07]'
            />
            <span className={eyebrow}>{t(`${s}.review`, { n: i + 1 })}</span>
          </span>
        ),
        textClassName: 'italic',
      })}
    </>
  );
}

function ServiceContactDetails({
  text,
  at,
  label,
  hint,
}: {
  text: (
    key: string,
    className: string,
    opts?: { multiline?: boolean; placeholder?: string },
  ) => import('react').JSX.Element;
  at: (
    key: string,
    draw: (text: { value: string; save: (value: string) => void }) => ReactNode,
    opts?: { className?: string; inverse?: boolean },
  ) => import('react').JSX.Element;
  label: (key: string) => string;
  hint: (key: string) => string;
}) {
  const { t } = useTranslation();
  return (
    <div className='grid min-w-0 items-start gap-[clamp(20px,4vw,48px)] @2xl:grid-cols-[minmax(0,1.1fr)_minmax(0,0.9fr)]'>
      <ContactForm
        form={text(
          'service_contact_form',
          `${siteField} min-h-[52px] resize-y`,
          { multiline: true },
        )}
      />
      <div className='flex min-w-0 flex-col gap-5'>
        {text(
          'service_contact_phone',
          `${siteBox} w-full min-h-11 px-[11px] py-1 text-[clamp(20px,2vw,26px)] font-bold tracking-[-0.01em] text-brand`,
          { placeholder: t(`${s}.phonePlaceholder`) },
        )}
        {at('service_contact_messengers', ({ value, save }) => (
          <span className='flex'>
            <SiteInput
              label={label('service_contact_messengers')}
              value={value}
              placeholder={hint('service_contact_messengers')}
              className={`${siteBox} field-sizing-content max-w-full min-w-[20ch] rounded-full px-4 py-1.5 text-[13px] font-semibold`}
              onSave={save}
            />
          </span>
        ))}
        {text('service_contact_hours', `${siteField} text-ink-muted`)}
      </div>
    </div>
  );
}

function ServicePageHero({
  at,
  label,
  hint,
  text,
  name,
  lead,
  button,
  photo,
}: {
  at: (
    key: string,
    draw: (text: { value: string; save: (value: string) => void }) => ReactNode,
    opts?: { className?: string; inverse?: boolean },
  ) => import('react').JSX.Element;
  label: (key: string) => string;
  hint: (key: string) => string;
  text: (
    key: string,
    className: string,
    opts?: { multiline?: boolean; placeholder?: string },
  ) => import('react').JSX.Element;
  name: string;
  photo: ReactNode;
  lead: (key: string, center?: boolean) => import('react').JSX.Element;
  button: (
    key: string,
    variant?: 'primary' | 'inverse',
    opts?: { center?: boolean },
  ) => import('react').JSX.Element;
}) {
  return (
    <div className='grid min-w-0 grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)] items-center gap-[clamp(18px,3vw,40px)] max-[860px]:grid-cols-1'>
      <div className='flex min-w-0 flex-col gap-[18px] text-left'>
        {at('service_social_proof', ({ value, save }) => (
          <span className='flex'>
            <SiteInput
              label={label('service_social_proof')}
              value={value}
              placeholder={`★ ${hint('service_social_proof')}`}
              className={`${siteBox} field-sizing-content max-w-full min-w-[22ch] rounded-full bg-status-work/10! px-4 py-1.5 text-[13px] font-semibold`}
              onSave={save}
            />
          </span>
        ))}
        {text('h1', `${siteBox} w-full resize-none ${siteHeading.h1}`, {
          multiline: true,
          placeholder: name,
        })}
        {lead('service_subhead')}
        {button('service_hero_button')}
        {at('service_mini_block', ({ value, save }) => (
          <span className='flex items-center gap-2 text-[13px] font-semibold text-ink-muted'>
            <span aria-hidden='true' className='text-[15px] text-status-ready'>
              ✓
            </span>
            <SiteInput
              label={label('service_mini_block')}
              value={value}
              placeholder={hint('service_mini_block')}
              className={`${siteBox} w-full min-w-0 px-2.5 py-1 text-[13px] font-semibold text-ink-muted`}
              onSave={save}
            />
          </span>
        ))}
      </div>
      {photo}
    </div>
  );
}

function ServiceRelatedCards({
  at,
  label,
  hint,
  button,
  cards,
}: {
  at: (
    key: string,
    draw: (text: { value: string; save: (value: string) => void }) => ReactNode,
    opts?: { className?: string; inverse?: boolean },
  ) => import('react').JSX.Element;
  label: (key: string) => string;
  hint: (key: string) => string;
  button: (
    key: string,
    variant?: 'primary' | 'inverse',
    opts?: { center?: boolean },
  ) => import('react').JSX.Element;
  cards: (
    key: string,
    opts: Omit<CardsProps, 'label' | 'value' | 'placeholder' | 'onSave'>,
  ) => import('react').JSX.Element;
}) {
  const { t } = useTranslation();
  return (
    <>
      <div className='flex min-w-0 flex-col items-stretch rounded-[14px] bg-brand px-[clamp(14px,4vw,56px)] py-[clamp(24px,4vw,52px)] text-on-brand'>
        <div className='mx-auto flex w-full max-w-[760px] flex-col gap-[18px] text-center'>
          {at(
            'service_final_offer',
            ({ value, save }) => (
              <SiteInput
                label={label('service_final_offer')}
                value={value}
                placeholder={hint('service_final_offer')}
                multiline
                className={`${onBrand} resize-none ${siteHeading.h2} text-center`}
                onSave={save}
              />
            ),
            { inverse: true },
          )}
          {at(
            'service_final_trust',
            ({ value, save }) => (
              <SiteInput
                label={label('service_final_trust')}
                value={value}
                placeholder={hint('service_final_trust')}
                className={`${onBrand} min-h-[42px] px-[11px] py-[9px] text-center text-[15px] font-semibold`}
                onSave={save}
              />
            ),
            { inverse: true },
          )}
          {button('service_final_button', 'inverse', { center: true })}
        </div>
      </div>
      <h3 className='text-[clamp(20px,1.8vw,24px)] leading-[1.2] font-bold tracking-[-0.02em]'>
        {t(`${s}.otherServices`)}
      </h3>
      {cards('service_other_services', {
        min: 3,
        grid: '@xl:grid-cols-2 @3xl:grid-cols-3',
        head: () => null,
      })}
    </>
  );
}

function ServicePriceSection({
  h2,
  cards,
  at,
  label,
  hint,
  button,
}: {
  h2: (key: string) => import('react').JSX.Element;
  cards: (
    key: string,
    opts: Omit<CardsProps, 'label' | 'value' | 'placeholder' | 'onSave'>,
  ) => import('react').JSX.Element;
  at: (
    key: string,
    draw: (text: { value: string; save: (value: string) => void }) => ReactNode,
    opts?: { className?: string; inverse?: boolean },
  ) => import('react').JSX.Element;
  label: (key: string) => string;
  hint: (key: string) => string;
  button: (
    key: string,
    variant?: 'primary' | 'inverse',
    opts?: { center?: boolean },
  ) => import('react').JSX.Element;
}) {
  const { t } = useTranslation();
  return (
    <>
      {h2('service_price_title')}
      {cards('service_price', {
        min: 2,
        grid: '@xl:grid-cols-2',
        head: (i) => (
          <span className={eyebrow}>{t(`${s}.option`, { n: i + 1 })}</span>
        ),
        cardClassName: (i) => (i === 0 ? 'border-2 border-brand!' : ''),
        textClassName: 'text-[17px]! font-semibold',
      })}
      {at('service_bonus', ({ value, save }) => (
        <span className='flex min-w-0 items-center gap-2.5 rounded-[11px] border border-status-work/50 bg-status-work/10 px-3 py-2'>
          <span className='flex-none rounded-full border border-status-work/70 bg-surface px-2 py-0.5 text-[11px] font-extrabold text-status-work'>
            {t(`${s}.bonus`)}
          </span>
          <SiteInput
            label={label('service_bonus')}
            value={value}
            placeholder={hint('service_bonus')}
            className={`${siteBox} w-full min-h-9 border-transparent! bg-transparent! px-1.5 py-1 text-[15px] font-semibold`}
            onSave={save}
          />
        </span>
      ))}
      {cards('service_payment', {
        min: 2,
        grid: '',
        row: true,
        add: 'addItem',
        head: () => (
          <span
            aria-hidden='true'
            className='pt-2.5 text-[15px] font-bold text-status-ready'
          >
            ✓
          </span>
        ),
      })}
      {at('service_calculator', ({ value, save }) => (
        <div className='flex min-w-0 flex-col gap-3 rounded-[14px] border border-dashed border-ink-faint/70 bg-canvas p-4'>
          <span aria-hidden='true' className='flex items-center gap-3'>
            <span className='h-1.5 flex-1 rounded-full bg-line'>
              <span className='block h-full w-2/5 rounded-full bg-brand' />
            </span>
            <span className='rounded-md border border-line bg-surface px-2.5 py-1 text-[13px] font-bold'>
              {t(`${s}.calculator`)}
            </span>
          </span>
          <SiteInput
            label={label('service_calculator')}
            value={value}
            placeholder={hint('service_calculator')}
            className={siteField}
            onSave={save}
          />
        </div>
      ))}
      {button('service_price_buttons')}
    </>
  );
}

/** A field typed on the brand-coloured final band. */
const onBrand =
  'w-full min-w-0 rounded-lg border border-on-brand/40 bg-transparent text-on-brand placeholder:text-on-brand/70 placeholder:font-normal';

/** «Форма» of «Контакты / Связаться»: its text, then the form as the visitor fills it (Имя, Телефон with the mask,
 * Сообщение, «Отправить»). */
function ContactForm({ form }: { form: ReactNode }) {
  const { t } = useTranslation();
  const [phone, setPhone] = useState('');
  return (
    <div className={`${card} gap-4`}>
      {form}
      <div
        role='group'
        aria-label={t(`${k}.site.preview`)}
        className='flex flex-col gap-3'
      >
        <label className='flex min-w-0 flex-col'>
          <span className='sr-only'>{t(`${s}.name`)}</span>
          <input
            type='text'
            autoComplete='off'
            className={siteField}
            placeholder={t(`${s}.name`)}
          />
        </label>
        <label className='flex min-w-0 flex-col'>
          <span className='sr-only'>{t(`${s}.phone`)}</span>
          <input
            type='tel'
            inputMode='tel'
            autoComplete='off'
            maxLength={18}
            className={siteField}
            placeholder={t(`${s}.phonePlaceholder`)}
            value={phone}
            onChange={(e) => setPhone(phoneMask(e.target.value))}
          />
        </label>
        <label className='flex min-w-0 flex-col'>
          <span className='sr-only'>{t(`${s}.message`)}</span>
          <textarea
            rows={2}
            className={`${siteField} resize-y`}
            placeholder={t(`${s}.message`)}
          />
        </label>
        <button
          type='button'
          className='min-h-11 cursor-default self-start rounded-lg border border-brand bg-brand px-6 py-2.5 text-[15px] font-bold text-on-brand'
        >
          {t(`${s}.send`)}
        </button>
      </div>
    </div>
  );
}

interface CardsProps {
  label: string;
  value: string;
  placeholder: string;
  onSave: (value: string) => void;
  /** Empty cards shown while the list is shorter (the template's «2–3», «3–5»…). */
  min: number;
  /** Container classes of the card grid. */
  grid: string;
  /** What stands above the text in the card (or before it in a row). */
  head: (i: number) => ReactNode;
  /** What stands after the text in a row. */
  tail?: ReactNode;
  /** Rows of a list (checklist, FAQ) instead of cards. */
  row?: boolean;
  /** The «+ Добавить …» text (`site.<add>`). */
  add?: 'add' | 'addItem' | 'addQuestion';
  cardClassName?: (i: number) => string;
  textClassName?: string;
}

/** A list text drawn as the page's cards (`siteCards`): each card typed in place, × removes it, «+ Добавить карточку»
 * adds an empty one; an Enter inside a card adds its next line. The list stays one text. */
function Cards({
  label,
  value,
  placeholder,
  onSave,
  min,
  grid,
  head,
  tail,
  row = false,
  add = 'add',
  cardClassName,
  textClassName = '',
}: CardsProps) {
  const { t } = useTranslation();
  const [extra, setExtra] = useState(0);
  const items = siteCards(value);
  const shown = [
    ...items,
    ...Array<string>(Math.max(min - items.length, 0) + extra).fill(''),
  ];
  const commit = (next: string[]) => {
    setExtra(0);
    const joined = joinSiteCards(next);
    if (joined !== joinSiteCards(items)) onSave(joined);
  };
  return (
    <div className='flex min-w-0 flex-col gap-3'>
      <div
        className={
          row
            ? 'flex min-w-0 flex-col gap-2.5'
            : `grid min-w-0 items-start gap-5 ${grid}`
        }
      >
        {withListKeys(shown).map(({ item: item, key }, i) => {
          const remove =
            i < items.length || i >= Math.max(items.length, min) ? (
              <button
                type='button'
                aria-label={t(`${s}.remove`, { label, n: i + 1 })}
                className={`${siteSmallButton} size-7 flex-none self-start px-0 text-[15px]`}
                onClick={() => {
                  if (i < items.length) commit(shown.filter((_, j) => j !== i));
                  else setExtra((e) => Math.max(0, e - 1));
                }}
              >
                ×
              </button>
            ) : null;
          const editor = (
            <SiteInput
              label={`${label} · ${i + 1}`}
              value={item}
              placeholder={placeholder}
              multiline
              className={`${cardText} ${textClassName}`}
              onSave={(next) =>
                commit(shown.map((old, j) => (j === i ? next : old)))
              }
            />
          );
          return row ? (
            <div
              key={key}
              className={`flex min-w-0 items-start gap-3 rounded-[11px] border border-line bg-surface p-2.5 ${cardClassName?.(i) ?? ''}`}
            >
              {head(i)}
              <span className='min-w-0 flex-1'>{editor}</span>
              {tail}
              {remove}
            </div>
          ) : (
            <article
              key={key}
              className={`${card} relative ${cardClassName?.(i) ?? ''}`}
            >
              {head(i)}
              {remove && (
                <span className='absolute top-3 right-3 max-[760px]:top-2 max-[760px]:right-2'>
                  {remove}
                </span>
              )}
              {editor}
            </article>
          );
        })}
      </div>
      <button
        type='button'
        className={siteSmallButton}
        onClick={() => setExtra((e) => e + 1)}
      >
        {t(`${s}.${add}`)}
      </button>
    </div>
  );
}

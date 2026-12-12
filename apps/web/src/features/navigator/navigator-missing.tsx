import type {
  GateSlug,
  NavigatorMissing,
  NavigatorMissingItem,
} from '@guru/api-client';
import type { TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';

import type { NavTarget } from './navigator-anchors';
import { linkBtn } from './ui';

const k = 'navigator.missing';
/** How many lines «Не хватает:» shows (crates/domain navigator::missing::SHOWN). */
export const SHOWN = 3;

/** Where the field labels of a Gate 0 block live. */
const FIELD_LABELS: Record<string, string> = {
  'project-goal': 'startingPoint.goal.fields',
  'brand-purpose': 'startingPoint.brand.fields',
  positioning: 'startingPoint.positioning.fields',
};

const sel = (x: string) => `#${CSS.escape(x)}`;

/** The deep link of one «Не хватает:» line: the block's own target narrowed to the field or the step
 * (docs/domain/05 «What blocks readiness»). */
export function missingTarget(
  base: NavTarget,
  gate: GateSlug,
  key: string,
  item: NavigatorMissingItem,
): NavTarget {
  const inside = { ...base, parent: base.parent ?? base.selector };
  if (item.kind === 'field' && item.field) {
    const scope =
      key === 'project-goal'
        ? `${base.selector} [data-goal-primary]`
        : base.selector;
    return { ...inside, selector: `${scope} [data-field="${item.field}"]` };
  }
  if (item.kind === 'step' && item.step && gate === 'traffic-readiness') {
    const ids = key.startsWith('product-')
      ? [`product-step-${key}-${item.step}`, `g2-${key}-${item.step}`]
      : [`g2-${key}-${item.step}`];
    return { ...inside, selector: ids.map(sel).join(', ') };
  }
  return base;
}

/** The text of one line. */
export function missingLabel(
  t: TFunction,
  key: string,
  item: NavigatorMissingItem,
): string {
  switch (item.kind) {
    case 'field': {
      const field = item.field ?? '';
      if (key.startsWith('tool:'))
        return t(`${k}.${item.filled ? 'checkField' : 'fillField'}`, {
          label: t(`implementation.tools.${field}`),
        });
      const base = FIELD_LABELS[key];
      return base
        ? t(`${base}.${field}`)
        : t(`${k}.fillField`, { label: field });
    }
    case 'step':
      return t(`${k}.step`, {
        n: String(item.number ?? 0).padStart(2, '0'),
        title: item.title ?? '',
      });
    case 'site_check':
      return t(`${k}.siteCheck`);
    default:
      return t(`${k}.block`);
  }
}

/** «Что мешает готовности · Не хватает:» / «Что заполнить» of the viewed quick-route step. */
export function MissingDetails({
  missing,
  target,
  open,
}: {
  missing: NavigatorMissing;
  target: NavTarget | null;
  open: (target: NavTarget) => void;
}) {
  const { t } = useTranslation();
  const note = missing.note;
  return (
    <details
      className='rounded-md border border-line bg-surface px-2 py-1.5'
      open={missing.blocking}
    >
      <summary className='cursor-pointer font-medium'>
        {t(`${k}.${missing.blocking ? 'blocking' : 'fill'}`)}
      </summary>
      <div className='mt-1.5 flex flex-col gap-1 text-ink-muted'>
        {note ? (
          <>
            <span>{t(`${k}.notes.${note}`)}</span>
            {note === 'footer_undecided' && (
              <span>{t(`${k}.footerAction`)}</span>
            )}
          </>
        ) : (
          <>
            <span>{t(`${k}.lacking`)}</span>
            <ul className='flex flex-col gap-0.5'>
              {missing.items.slice(0, SHOWN).map((item, i) => {
                const label = missingLabel(t, missing.key, item);
                return (
                  <li key={i}>
                    {target ? (
                      <button
                        type='button'
                        className={`${linkBtn} text-left`}
                        onClick={() =>
                          open(
                            missingTarget(
                              target,
                              missing.gate,
                              missing.key,
                              item,
                            ),
                          )
                        }
                      >
                        {label}
                      </button>
                    ) : (
                      label
                    )}
                  </li>
                );
              })}
            </ul>
            {missing.items.length > SHOWN && (
              <span>{t(`${k}.more`, { n: missing.items.length - SHOWN })}</span>
            )}
          </>
        )}
      </div>
    </details>
  );
}

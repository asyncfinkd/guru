import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type { NavigatorMissing } from '@guru/api-client';

import { useTranslation } from 'react-i18next';

import type { NavTarget } from './navigator-anchors';
import { linkBtn } from './ui';
import { missingTarget, missingLabel, k } from './navigator-missing-model';
/** How many lines «Не хватает:» shows (crates/domain navigator::missing::SHOWN). */
const SHOWN = 3;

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
    <RememberedDetails
      preference={`missing:${missing.gate}:${missing.key}`}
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
              {withListKeys(missing.items.slice(0, SHOWN)).map(
                ({ item: item, key }) => {
                  const label = missingLabel(t, missing.key, item);
                  return (
                    <li key={key}>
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
                },
              )}
            </ul>
            {missing.items.length > SHOWN && (
              <span>{t(`${k}.more`, { n: missing.items.length - SHOWN })}</span>
            )}
          </>
        )}
      </div>
    </RememberedDetails>
  );
}

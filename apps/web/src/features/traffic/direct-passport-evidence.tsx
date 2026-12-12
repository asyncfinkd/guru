import type { TrafficReadiness } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

const k = 'traffic.directPassport';
const link = 'text-xs font-medium underline underline-offset-2';

export function DirectPersonalAccessGuide({
  status,
}: {
  status: TrafficReadiness['direct_passport']['personal'];
}) {
  const { t } = useTranslation();
  const guide = `${k}.personalGuide`;
  return (
    <>
      <h5 className='font-semibold'>{t(`${guide}.what`)}</h5>
      <p>{t(`${guide}.purpose`)}</p>
      <h5 className='font-semibold'>{t(`${guide}.where`)}</h5>
      <p>{t(`${guide}.action.${status}`)}</p>
      <h5 className='font-semibold'>{t(`${guide}.reconciliation`)}</h5>
      <p>{t(`${guide}.check.${status}`)}</p>
    </>
  );
}

export function DirectPassportEvidence({
  projectId,
  evidence,
  personal,
}: {
  projectId: string;
  evidence: TrafficReadiness['direct_passport'];
  personal: boolean;
}) {
  const { t, i18n } = useTranslation();
  const status = personal ? evidence.personal : evidence.cabinet;
  const role =
    personal && status === 'confirmed' ? evidence.personal_role : null;
  const roleKey = role?.toLowerCase().replace(/[-_]/g, '');
  const timestamp = status === 'confirmed' && evidence.checked_at;
  const message =
    status === 'other_user' && evidence.cabinet !== 'confirmed'
      ? 'other_user_unconfirmed'
      : status;
  return (
    <div className='text-sm'>
      <p>
        {t(`${k}.${personal ? 'personal' : 'cabinet'}.${message}`, {
          id: evidence.cabinet_id,
        })}
      </p>
      {role && (
        <p>
          {t(`${k}.role`, {
            role: t(`${k}.roles.${roleKey}`, { defaultValue: role }),
          })}
        </p>
      )}
      {timestamp && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.source`, {
            at: new Date(timestamp).toLocaleString(i18n.language),
          })}
        </p>
      )}
      {personal && status === 'other_user' ? (
        <a
          href='https://direct.yandex.ru/'
          target='_blank'
          rel='noopener noreferrer'
          className={link}
        >
          {t(`${k}.openDirect`)}
        </a>
      ) : status !== 'confirmed' && !(personal && status === 'denied') ? (
        <Link
          to='/projects/$projectId/passport'
          params={{ projectId }}
          className={link}
        >
          {t(`${k}.openPassport`)}
        </Link>
      ) : null}
    </div>
  );
}

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import type { EvaluationTool } from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { exportGuide, type GuidePlace, type GuideScope } from './export-guide';

const g = 'evaluation.guide';
const link = 'text-xs font-medium underline underline-offset-2';
const sub = 'rounded-md border border-line';
const subSummary = 'cursor-pointer px-3 py-2 text-xs font-medium';

/** «Как выгрузить и импортировать отчёт»: built when first opened, as live does. */
export function GuidePanel({
  tool,
  place,
  scope,
}: {
  tool: EvaluationTool;
  place: GuidePlace;
  scope: GuideScope;
}) {
  const { t } = useTranslation();
  const [opened, setOpened] = useState(false);
  return (
    <RememberedDetails
      preference={`export-guide:${tool}`}
      className='rounded-lg border border-line'
      data-export-guide={tool}
      onToggle={(e) => e.currentTarget.open && setOpened(true)}
    >
      <summary className='cursor-pointer px-3 py-2 text-sm font-medium'>
        {t(`${g}.title`)}
      </summary>
      {opened && <GuideBody tool={tool} place={place} scope={scope} />}
    </RememberedDetails>
  );
}

function GuideBody({
  tool,
  place,
  scope,
}: {
  tool: EvaluationTool;
  place: GuidePlace;
  scope: GuideScope;
}) {
  const { t } = useTranslation();
  const guide = exportGuide(t, tool, place, scope);
  return (
    <div className='flex flex-col gap-2 border-t border-line px-3 py-3 text-sm'>
      <p className='text-xs text-ink-muted'>{guide.context}</p>
      {guide.reports.map((r) => (
        <RememberedDetails
          preference={`export-report:${r.id}`}
          key={r.id}
          className={sub}
          data-export-report={r.id}
        >
          <summary className={subSummary}>{r.title}</summary>
          <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
            <RememberedDetails
              preference='guide-panel:GuideBody:2'
              className={sub}
            >
              <summary className={subSummary}>{t(`${g}.what`)}</summary>
              <div className='flex flex-col gap-1 border-t border-line px-3 py-2'>
                {r.what.map((p) => (
                  <p key={p}>{p}</p>
                ))}
              </div>
            </RememberedDetails>
            <RememberedDetails
              preference='guide-panel:GuideBody:3'
              className={sub}
            >
              <summary className={subSummary}>{t(`${g}.where`)}</summary>
              <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
                {r.service ? (
                  <a
                    href={r.service}
                    target='_blank'
                    rel='noopener noreferrer'
                    className={link}
                  >
                    {t(`${g}.openService`)}
                  </a>
                ) : (
                  <p>{t(`${g}.noService`)}</p>
                )}
                <ol className='list-decimal pl-5'>
                  {r.steps.map((s) => (
                    <li key={s}>{s}</li>
                  ))}
                </ol>
                {r.help.map((h) => (
                  <a
                    key={h.url}
                    href={h.url}
                    target='_blank'
                    rel='noopener noreferrer'
                    className={link}
                  >
                    {h.label}
                  </a>
                ))}
                <p className='text-xs text-ink-muted'>
                  {t(`${g}.helpChecked`)}
                </p>
              </div>
            </RememberedDetails>
            <RememberedDetails
              preference='guide-panel:GuideBody:4'
              className={sub}
            >
              <summary className={subSummary}>{t(`${g}.check`)}</summary>
              <ol className='list-decimal border-t border-line py-2 pr-3 pl-8'>
                {r.checks.map((c) => (
                  <li key={c}>{c}</li>
                ))}
              </ol>
            </RememberedDetails>
          </div>
        </RememberedDetails>
      ))}
    </div>
  );
}

import { ApiError, type GateDefinition, type GateSlug } from '@guru/api-client';
import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Button } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { attachmentName, fileSize, seconds } from './export-format';

type Downloaded = { blob: Blob; name: string };

async function fetchFile(
  call: Promise<{ data?: Blob; error?: unknown; response: Response }>,
  fallback: string,
): Promise<Downloaded> {
  const { data, error, response } = await call;
  if (!response.ok || !data)
    throw new ApiError(response.status, error as never);
  return {
    blob: data,
    name: attachmentName(response.headers.get('Content-Disposition'), fallback),
  };
}

function save({ blob, name }: Downloaded) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.rel = 'noopener';
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1500);
}

type Panel =
  | { tone: 'progress' }
  | { tone: 'done'; file: Downloaded; gates: number; ms: number }
  | { tone: 'error'; error: string };

/**
 * The gate header exports «Экспорт структуры и контента» and «Экспорт всего проекта» (docs/domain/03 «Gate header
 * exports»): the server assembles the JSON file; the browser saves it under the server's name.
 */
export function GateExports({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const k = 'gates.export';
  const label = `${gate.display_number}. ${gate.title}`;
  const [panel, setPanel] = useState<Panel | null>(null);
  const running = useRef(false);

  const exportGate = async () => {
    try {
      save(
        await fetchFile(
          api.GET('/api/projects/{id}/export/gates/{gate}', {
            params: { path: { id: projectId, gate: gate.slug as GateSlug } },
            parseAs: 'blob',
          }),
          `${gate.slug}.json`,
        ),
      );
    } catch (e) {
      window.alert(
        t(`${k}.gateFailed`, { error: errorMessage(e, t('errors.generic')) }),
      );
    }
  };

  const exportProject = async () => {
    if (running.current) return;
    running.current = true;
    const started = performance.now();
    setPanel({ tone: 'progress' });
    try {
      const file = await fetchFile(
        api.GET('/api/projects/{id}/export/project', {
          params: { path: { id: projectId } },
          parseAs: 'blob',
        }),
        'guru-project-all.json',
      );
      const gates = Number(
        (JSON.parse(await file.blob.text()) as { gate_count?: number })
          .gate_count ?? 0,
      );
      save(file);
      setPanel({ tone: 'done', file, gates, ms: performance.now() - started });
    } catch (e) {
      setPanel({ tone: 'error', error: errorMessage(e, t('errors.generic')) });
    } finally {
      running.current = false;
    }
  };

  return (
    <div className='mt-4 flex flex-col gap-3'>
      <div className='flex flex-wrap gap-2'>
        <Button
          variant='secondary'
          title={t(`${k}.gateTitle`, { gate: label })}
          aria-label={t(`${k}.gateLabel`, { gate: label })}
          onClick={() => void exportGate()}
        >
          {t(`${k}.gate`)}
        </Button>
        <Button
          variant='secondary'
          title={t(`${k}.projectTitle`)}
          aria-label={t(`${k}.projectLabel`)}
          disabled={panel?.tone === 'progress'}
          onClick={() => void exportProject()}
        >
          {t(`${k}.project`)}
        </Button>
      </div>
      {panel && (
        <section
          role='status'
          aria-live='polite'
          className='flex max-w-xl flex-col gap-1 rounded-lg border border-line bg-surface px-4 py-3 text-sm'
        >
          {panel.tone === 'progress' && (
            <>
              <strong>{t(`${k}.progressTitle`)}</strong>
              <p className='text-ink-muted'>{t(`${k}.progressLine`)}</p>
            </>
          )}
          {panel.tone === 'done' && (
            <>
              <strong>
                {t(`${k}.doneTitle`, {
                  file: panel.file.name,
                  size: t(`${k}.${fileSize(panel.file.blob.size).key}`, {
                    n: fileSize(panel.file.blob.size).n,
                  }),
                })}
              </strong>
              <p className='text-ink-muted'>{t(`${k}.doneLine`)}</p>
              <p className='text-ink-muted'>
                {t(`${k}.summary`, {
                  count: panel.gates,
                  seconds: seconds(panel.ms),
                })}
              </p>
            </>
          )}
          {panel.tone === 'error' && (
            <>
              <strong className='text-status-problem'>
                {t(`${k}.errorTitle`)}
              </strong>
              <p className='text-ink-muted'>
                {t(`${k}.errorLine`, { error: panel.error })}
              </p>
              <p className='text-ink-muted'>{t(`${k}.unchanged`)}</p>
            </>
          )}
          {panel.tone !== 'progress' && (
            <div className='mt-2 flex flex-wrap gap-2'>
              {panel.tone === 'done' && (
                <Button variant='secondary' onClick={() => save(panel.file)}>
                  {t(`${k}.again`)}
                </Button>
              )}
              <Button variant='ghost' onClick={() => setPanel(null)}>
                {t(`${k}.close`)}
              </Button>
            </div>
          )}
        </section>
      )}
    </div>
  );
}

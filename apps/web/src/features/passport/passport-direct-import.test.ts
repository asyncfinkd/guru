import type { DirectImportJob, DirectImportStatus } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  directImportCoverage,
  directImportLine,
  importBusy,
} from './passport-direct-import';
import { updatedText } from './passport-source-panels-model';

const job = (over: Partial<DirectImportJob>): DirectImportStatus => ({
  job: {
    id: 'j',
    status: 'queued',
    note: null,
    error: null,
    run_at: '2026-12-06T10:00:00Z',
    exhausted: false,
    requested_at: '2026-12-06T10:00:00Z',
    finished_at: null,
    imports: [],
    ...over,
  },
  updated_at: null,
  data_through: null,
});

describe('passport Direct «Обновить» (docs/integrations/yandex.md «Direct report import»)', () => {
  it('is busy while the job is queued fresh or running', () => {
    expect(importBusy(job({}))).toBe(true);
    expect(importBusy(job({ status: 'running' }))).toBe(true);
    expect(importBusy(job({ note: 'report_pending' }))).toBe(false);
    expect(importBusy(job({ status: 'done' }))).toBe(false);
    expect(importBusy(undefined)).toBe(false);
    expect(directImportLine(job({ status: 'running' }), true)).toBeNull();
  });

  it('says why a queued job waits', () => {
    expect(directImportLine(job({ note: 'report_pending' }), false)).toEqual({
      key: 'directImport.pending',
      error: false,
    });
    expect(directImportLine(job({ error: 'rate_limit' }), false)?.key).toBe(
      'directImport.rateLimit',
    );
    expect(
      directImportLine(
        job({ note: 'report_pending', error: 'api_unavailable' }),
        false,
      ),
    ).toEqual({
      key: 'directImport.retry',
      code: 'api_unavailable',
      error: true,
    });
  });

  it('shows failures, exhausted retries, no data and «Данные обновлены.» only after a click here', () => {
    expect(
      directImportLine(
        job({ status: 'failed', error: 'binding_mismatch' }),
        true,
      )?.key,
    ).toBe('directImport.failed');
    expect(
      directImportLine(
        job({ status: 'failed', error: 'api_unavailable', exhausted: true }),
        true,
      )?.key,
    ).toBe('directImport.exhausted');
    expect(
      directImportLine(job({ status: 'done', note: 'no_statistics' }), true)
        ?.key,
    ).toBe('actions.no_statistics');
    const done = job({
      status: 'done',
      imports: [
        {
          slice: 'search_perf',
          import_id: 'i',
          outcome: 'imported',
          failed: false,
        },
      ],
    });
    expect(directImportLine(done, true)).toEqual({
      key: 'directImport.updated',
      error: false,
    });
    expect(directImportLine(done, false)).toBeNull();
    expect(
      directImportLine(
        job({
          status: 'done',
          imports: [
            ...done.job!.imports,
            { slice: 'rsya_perf', import_id: null, failed: true },
          ],
        }),
        true,
      )?.key,
    ).toBe('directImport.partial');
    const refused = job({
      status: 'done',
      imports: [
        { slice: 'search_perf', import_id: 'i', outcome: null, failed: true },
      ],
    });
    expect(directImportLine(refused, true)?.error).toBe(true);
  });

  it('«Последнее обновление» is the newest API import with «данные по»', () => {
    const t = (key: string, o?: Record<string, unknown>) =>
      `${key}|${o?.date ?? ''}`;
    expect(updatedText(undefined, t, 'ru')).toBeNull();
    expect(updatedText(job({}), t, 'ru')).toBeNull();
    const s = {
      ...job({}),
      updated_at: '2026-12-06T10:00:00Z',
      data_through: '2026-12-05',
    };
    expect(updatedText(s, t, 'ru')).toBe(
      'passportSources.directImport.through|2026-12-05',
    );
    expect(updatedText({ ...s, data_through: null }, t, 'ru')).toMatch(
      /2026|06\.12/,
    );
  });

  it('shows actual coverage only after a passport-period result', () => {
    const window = {
      from: '2026-12-07',
      to: '2026-12-11',
      requested_to: '2026-12-13',
    };
    expect(directImportCoverage(job({ window }))).toBeNull();
    expect(directImportCoverage(job({ status: 'done', window }))).toEqual({
      from: '2026-12-07',
      through: '2026-12-11',
      end: '2026-12-13',
      partial: true,
    });
    expect(
      directImportCoverage(
        job({ status: 'done', window: { ...window, to: '2026-12-06' } }),
      ),
    ).toBeNull();
    expect(
      directImportLine(job({ status: 'done', note: 'reused' }), false)?.key,
    ).toBe('directImport.reused');
  });
});

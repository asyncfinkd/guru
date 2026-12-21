import type { DirectImportStatus, Schemas } from '@guru/api-client';
import { render, screen, within } from '@testing-library/react';

import { DirectAuxiliaryStatus } from './passport-direct-auxiliary';

const report: Schemas['AuxiliaryReport'] = {
  kind: 'gallery',
  campaign_id: '714675375',
  placement: 'yandex_search',
  goal_id: null,
  from: '2026-12-05',
  to: '2026-12-18',
  status: 'received',
  reason: null,
  http_status: null,
  retained: false,
};

const status: DirectImportStatus = {
  job: {
    id: 'job',
    status: 'done',
    note: 'partial_auxiliary',
    error: null,
    run_at: '2026-12-21T10:00:00Z',
    exhausted: false,
    requested_at: '2026-12-21T10:00:00Z',
    finished_at: '2026-12-21T10:00:00Z',
    imports: [
      {
        slice: 'search_perf',
        import_id: 'import',
        outcome: 'updated',
        failed: false,
      },
    ],
    main_reports_ready: true,
    auxiliary: [
      report,
      {
        ...report,
        kind: 'goal',
        campaign_id: '717673264',
        goal_id: '485607064',
        status: 'incomplete',
        reason: 'missing_goal_row',
      },
    ],
  },
  updated_at: '2026-12-21T10:00:00Z',
  data_through: '2026-12-18',
};

it('shows core success and independent confirmed or missing auxiliary rows', () => {
  render(<DirectAuxiliaryStatus status={status} />);
  expect(screen.getByText('Основные отчёты обновлены.')).toBeInTheDocument();
  const rows = screen.getAllByRole('listitem');
  expect(within(rows[0]!).getByText('Получено')).toBeInTheDocument();
  expect(
    within(rows[0]!).getByText('Получено за 2026-12-05 — 2026-12-18'),
  ).toBeInTheDocument();
  expect(within(rows[1]!).getByText('Неполные данные')).toBeInTheDocument();
  expect(
    within(rows[1]!).getByText(/717673264.*485607064/),
  ).toBeInTheDocument();
  expect(
    within(rows[1]!).getByText(
      'Яндекс не вернул строку этой кампании и площадки для выбранной цели.',
    ),
  ).toBeInTheDocument();
});

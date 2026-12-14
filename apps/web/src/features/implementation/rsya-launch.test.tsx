import type { ProductPaidTools, RsyaLaunchGroup } from '@guru/api-client';
import { render, screen, within } from '@testing-library/react';
import { expect, it } from 'vitest';

import { LaunchGroup } from './rsya-launch';

it("shows only the current group's saved interests, including after an update", () => {
  const group: RsyaLaunchGroup = {
    id: 'group',
    ads: [],
    callouts: [],
    fixed: false,
    keywords: '',
    audience: {
      keywords: '',
      segment: 'Ретаргетинг',
      include: 'Посмотрел карточку',
      exclude: 'Оформил заказ',
      domains: 'one.example\ntwo.example\nthree.example',
      autotargeting: false,
    },
    name: 'Группа',
    number: 1,
    sitelinks: [],
    status: 'in_progress',
  };
  const data = (interests: string) =>
    ({
      rsya: {
        groups: [
          { id: 'other', interests: 'Другая группа' },
          { id: group.id, interests },
        ],
        launch: { competitor_domains: ['competitor.ru'] },
      },
    }) as unknown as ProductPaidTools;
  const { rerender } = render(
    <LaunchGroup data={data('  \n ')} group={group} />,
  );
  expect(screen.getByText('Шаг 2 · Группа 1')).toBeVisible();
  expect(
    screen.getByText('Фразы отключены для этой группы'),
  ).toBeInTheDocument();
  expect(screen.getByText('Посмотрел карточку')).toBeInTheDocument();
  expect(screen.getByText('Оформил заказ')).toBeInTheDocument();
  expect(screen.getByText('Выключен')).toBeInTheDocument();
  const row = within(screen.getByText('6. Интересы и привычки').parentElement!);
  expect(row.getByText('Не заполнять')).toBeInTheDocument();
  expect(row.queryByText('competitor.ru')).not.toBeInTheDocument();

  rerender(
    <LaunchGroup data={data('Садоводство, подарки\nДекор')} group={group} />,
  );
  expect(row.getByText('3 из 30')).toBeInTheDocument();
  expect(row.getByText(/Садоводство, подарки/)).toBeInTheDocument();
  expect(
    row.queryByText(/competitor\.ru|Другая группа/),
  ).not.toBeInTheDocument();

  rerender(<LaunchGroup data={data('')} group={{ ...group, number: 2 }} />);
  expect(screen.getByText('Шаг 2 · Группа 2')).toBeVisible();
  expect(row.getByText('Не заполнять')).toBeInTheDocument();
});

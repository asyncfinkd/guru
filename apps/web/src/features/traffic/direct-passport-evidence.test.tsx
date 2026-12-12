import type { TrafficReadiness } from '@guru/api-client';
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import {
  DirectPassportEvidence,
  DirectPersonalAccessGuide,
} from './direct-passport-evidence';

it('shows the cabinet proof and limits the personal role to the confirmed user', () => {
  const evidence: TrafficReadiness['direct_passport'] = {
    cabinet: 'confirmed',
    personal: 'confirmed',
    cabinet_id: '12',
    checked_at: '2026-01-01T12:00:00Z',
    personal_role: 'READ_ONLY',
  };
  const { rerender } = render(
    <DirectPassportEvidence
      projectId='p'
      evidence={evidence}
      personal={false}
    />,
  );
  expect(
    screen.getByText(/кабинет №12 и доступ через API подтверждены/),
  ).toBeVisible();
  expect(screen.getByText(/Источник: Паспорт проекта/)).toBeVisible();

  rerender(
    <DirectPassportEvidence projectId='p' evidence={evidence} personal />,
  );
  expect(screen.getByText('Доступ подтверждён.')).toBeVisible();
  expect(screen.getByText('Роль: Только чтение.')).toBeVisible();

  const other = {
    ...evidence,
    personal: 'other_user' as const,
    personal_role: null,
  };
  rerender(<DirectPassportEvidence projectId='p' evidence={other} personal />);
  expect(
    screen.getByText(/Кабинет проекта подключён, ваш доступ не подтверждён/),
  ).toBeVisible();
  expect(screen.queryByText(/Только чтение/)).not.toBeInTheDocument();

  const denied = {
    ...evidence,
    personal: 'denied' as const,
    personal_role: null,
  };
  rerender(<DirectPassportEvidence projectId='p' evidence={denied} personal />);
  expect(
    screen.getByText(
      /Нет доступа. Запросите доступ к кабинету у главного представителя/,
    ),
  ).toBeVisible();
});

it.each([
  ['confirmed', /Дополнительных действий не требуется/],
  ['other_user', /Откройте Директ под своим Яндекс ID/],
  ['unconfirmed', /проверьте там доступ через API/],
  ['missing', /подключите Директ под своим Яндекс ID/],
  ['reauthorize', /авторизуйтесь заново под своим Яндекс ID/],
  ['denied', /попросите предоставить доступ вашему Яндекс ID/],
] as const)(
  'shows guidance for the %s personal access status',
  (status, action) => {
    const { container } = render(<DirectPersonalAccessGuide status={status} />);
    expect(screen.getByRole('heading', { name: 'Сверка' })).toBeVisible();
    expect(screen.getByText(action)).toBeVisible();
    expect(container).not.toHaveTextContent(
      /список пользователей|Добавить представителя|Удалить представителя/,
    );
    if (status === 'confirmed') {
      expect(container).not.toHaveTextContent(
        /авторизуйтесь заново|Обратитесь к главному представителю/,
      );
    }
  },
);

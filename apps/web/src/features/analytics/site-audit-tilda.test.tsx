import type { TildaBlock } from '@guru/api-client';
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';

import { SectionFrame } from './site-audit-parts';
import { TildaBlocks } from './site-audit-parts-model';

const block = 'home:hero';
const saved = 'Изменения записаны';
type Result = { tilda: TildaBlock[] } | null;
type Save = (block: string, rows: string[]) => Promise<Result>;

beforeAll(() => {
  Object.defineProperty(HTMLDialogElement.prototype, 'showModal', {
    configurable: true,
    value(this: HTMLDialogElement) {
      this.open = true;
    },
  });
});

afterAll(() =>
  Reflect.deleteProperty(HTMLDialogElement.prototype, 'showModal'),
);

function open(save: Save) {
  render(
    <TildaBlocks value={{ blocks: [], save }}>
      <SectionFrame
        title='Hero'
        tilda='Tilda: ST340'
        status='not_started'
        block={block}
      >
        <div />
      </SectionFrame>
    </TildaBlocks>,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Изменить коды Tilda' }));
  const dialog = within(screen.getByRole('dialog'));
  const input = dialog.getByRole('textbox', { name: 'Код блока Tilda' });
  return {
    dialog,
    input,
    edit(value: string) {
      fireEvent.change(input, { target: { value } });
      fireEvent.blur(input);
    },
    close() {
      const buttons = dialog.getAllByRole('button', { name: 'Закрыть' });
      fireEvent.click(buttons[buttons.length - 1]!);
    },
  };
}

it('keeps the dialog open when closing during a failed save and retries the same codes', async () => {
  let finish!: (result: Result) => void;
  const first = new Promise<Result>((resolve) => {
    finish = resolve;
  });
  const save = vi
    .fn<Save>()
    .mockReturnValueOnce(first)
    .mockResolvedValueOnce({ tilda: [{ block, codes: ['ST101'] }] });
  const { dialog, input, edit, close } = open(save);

  edit('ST101');
  close();
  expect(save).toHaveBeenCalledTimes(1);
  expect(dialog.queryByText(saved)).toBeNull();

  await act(async () => finish(null));
  expect(input).toHaveValue('ST101');
  expect(dialog.getByRole('alert')).toHaveTextContent(
    'Не удалось сохранить коды Tilda',
  );
  expect(dialog.queryByText(saved)).toBeNull();

  fireEvent.click(dialog.getByRole('button', { name: 'Повторить сохранение' }));
  expect(await dialog.findByText(saved)).toBeVisible();
  expect(save.mock.calls).toEqual([
    [block, ['ST101']],
    [block, ['ST101']],
  ]);

  close();
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(save).toHaveBeenCalledTimes(2);
});

it('keeps later input open when an older save succeeds and reports a saved invalid draft separately', async () => {
  let finishFirst!: (result: Result) => void;
  const first = new Promise<Result>((resolve) => {
    finishFirst = resolve;
  });
  let finishSecond!: (result: Result) => void;
  const second = new Promise<Result>((resolve) => {
    finishSecond = resolve;
  });
  const save = vi
    .fn<Save>()
    .mockReturnValueOnce(first)
    .mockImplementationOnce(() => first.then(() => second));
  const { dialog, input, edit, close } = open(save);
  edit('ST200');
  close();
  edit('ST?');

  await act(async () => finishFirst({ tilda: [{ block, codes: ['ST200'] }] }));
  expect(input).toHaveValue('ST?');
  expect(dialog.queryByText(saved)).toBeNull();
  expect(screen.getByRole('dialog')).toBeVisible();

  await act(async () =>
    finishSecond({ tilda: [{ block, draft: ['ST?'], invalid: 'ST?' }] }),
  );
  expect(dialog.getByRole('alert')).toHaveTextContent('Проверьте код «ST?»');
  expect(dialog.queryByText(saved)).toBeNull();
  expect(
    dialog.queryByRole('button', { name: 'Повторить сохранение' }),
  ).toBeNull();
  close();
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(save.mock.calls).toEqual([
    [block, ['ST200']],
    [block, ['ST?']],
  ]);
});

import { useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import {
  Alert,
  Button,
  Card,
  Popover,
  SelectField,
  Skeleton,
  TextAreaField,
  TextField,
} from '../../src/components/ui';
import {
  Disclosure,
  ProjectDisclosureScope,
} from '../../src/components/disclosure';
import { StatusPill } from '../../src/features/starting-point/status-pill';
import '../../src/i18n';
import '../../src/styles.css';

const longText =
  'Керамическая фигурка ручной работы в подарочной упаковке. Доставка по Москве и всей России.';

function Reactive() {
  const [active, setActive] = useState(false);
  return (
    <main className='mx-auto max-w-3xl px-6 py-10' id='ui-fixture'>
      <Card className='flex flex-col gap-5 p-5'>
        <Button
          className='self-start'
          variant={active ? 'primary' : 'secondary'}
          onClick={() => setActive(!active)}
        >
          Переключить
        </Button>
        <ProjectDisclosureScope
          userId='fixture-user'
          projectId='fixture-project'
        >
          <Disclosure
            id='reactive-detail'
            preference='reactive-detail'
            open={active}
            className='rounded-lg border border-line'
          >
            <summary className='cursor-pointer px-3 py-2 text-sm font-medium'>
              Подробности
            </summary>
            <p className='px-3 py-2 text-sm'>Информация о продукте</p>
          </Disclosure>
        </ProjectDisclosureScope>
      </Card>
    </main>
  );
}

function Extras() {
  const [confirmed, setConfirmed] = useState(0);
  return (
    <main className='mx-auto max-w-3xl px-6 py-10' id='ui-fixture'>
      <Card className='flex flex-col gap-5 p-5'>
        <div className='flex flex-wrap gap-2'>
          <Button variant='ghost' title='Редактировать запись'>
            Редактировать
          </Button>
          <Button
            variant='secondary'
            onClick={() => {
              if (window.confirm('Удалить запись?'))
                setConfirmed((value) => value + 1);
            }}
          >
            Удалить
          </Button>
        </div>
        <output data-confirmed>{confirmed}</output>
        <div className='overflow-x-auto'>
          <table className='w-full text-left text-xs'>
            <thead>
              <tr className='border-b border-line text-ink-muted uppercase'>
                <th scope='col' className='px-2 py-1.5 font-medium'>
                  Показатель
                </th>
                <th scope='col' className='px-2 py-1.5 font-medium'>
                  Значение
                </th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td colSpan={2} className='px-2 py-1.5 text-ink-muted'>
                  Нет данных
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </Card>
    </main>
  );
}

function Overlays() {
  const [picked, setPicked] = useState(false);
  const [popover, setPopover] = useState(false);
  const [dialog, setDialog] = useState(false);
  const anchor = useRef<HTMLButtonElement>(null);
  return (
    <>
      <div className='flex gap-2' role='group' aria-label='Фильтр'>
        {(
          [
            ['Все', false],
            ['Заполнены', true],
          ] as const
        ).map(([label, value]) => (
          <button
            key={label}
            type='button'
            aria-pressed={picked === value}
            onClick={() => setPicked(value)}
            className='rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand'
          >
            {label}
          </button>
        ))}
      </div>
      <ProjectDisclosureScope userId='fixture-user' projectId='fixture-project'>
        <Disclosure
          preference='fixture-detail'
          id='fixture-detail'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-3 py-2 text-sm font-medium'>
            Подробности
          </summary>
          <div className='px-3 py-2 text-sm'>Информация о продукте</div>
        </Disclosure>
      </ProjectDisclosureScope>
      <div className='overflow-x-auto'>
        <table className='w-full text-left text-xs'>
          <thead>
            <tr className='border-b border-line text-ink-muted uppercase'>
              <th scope='col' className='px-2 py-1.5 font-medium'>
                Показатель
              </th>
              <th scope='col' className='px-2 py-1.5 font-medium'>
                Значение
              </th>
            </tr>
          </thead>
          <tbody>
            <tr className='border-b border-line last:border-0'>
              <td className='px-2 py-1.5'>Цена</td>
              <td className='px-2 py-1.5'>1200 ₽</td>
            </tr>
          </tbody>
        </table>
      </div>
      <div className='flex flex-wrap gap-2'>
        <button
          type='button'
          ref={anchor}
          className='inline-flex h-10 items-center justify-center gap-2 rounded-lg px-4 text-sm font-medium transition-colors disabled:cursor-not-allowed bg-brand text-on-brand hover:bg-brand-hover disabled:opacity-60'
          onClick={() => setPopover(!popover)}
        >
          Открыть меню
        </button>
        <Button variant='secondary' onClick={() => setDialog(true)}>
          Открыть диалог
        </Button>
      </div>
      <Popover
        anchor={anchor}
        open={popover}
        onClose={() => setPopover(false)}
        className='w-56'
        role='dialog'
        aria-label='Меню'
      >
        <p className='text-sm'>Информация о продукте</p>
        <Button variant='ghost' onClick={() => setPopover(false)}>
          Закрыть меню
        </Button>
      </Popover>
      {dialog && (
        <dialog
          ref={(element) => {
            if (element && !element.open) element.showModal();
          }}
          aria-labelledby='fixture-dialog-title'
          onCancel={() => setDialog(false)}
          className='m-auto max-w-lg rounded-xl border border-line bg-surface p-6 text-ink backdrop:bg-black/30'
        >
          <h2
            id='fixture-dialog-title'
            className='mt-1 text-base font-semibold'
          >
            Подтвердить действие
          </h2>
          <p className='mt-3 text-sm'>Информация о продукте</p>
          <Button
            variant='secondary'
            className='mt-4'
            onClick={() => setDialog(false)}
          >
            Закрыть диалог
          </Button>
        </dialog>
      )}
    </>
  );
}

function Reference() {
  const [plain, setPlain] = useState(longText);
  const [email, setEmail] = useState('fixture@example.test');
  const [description, setDescription] = useState(
    'Описание продукта.\nУсловия доставки.',
  );
  const [choice, setChoice] = useState('product');
  const [checked, setChecked] = useState(false);
  const [submissions, setSubmissions] = useState(0);
  return (
    <main className='mx-auto max-w-3xl px-6 py-10' id='ui-fixture'>
      <Card className='flex flex-col gap-5 p-5'>
        <div className='flex flex-wrap gap-2'>
          <Button>Сохранить</Button>
          <Button variant='secondary'>Отмена</Button>
          <Button variant='ghost'>Закрыть</Button>
          <Button disabled>Сохранить</Button>
          <Button variant='secondary' disabled>
            Отмена
          </Button>
          <Button variant='ghost' disabled>
            Закрыть
          </Button>
        </div>
        <form
          className='flex flex-col gap-4'
          onSubmit={(event) => {
            event.preventDefault();
            setSubmissions((value) => value + 1);
          }}
        >
          <TextField
            label='Email'
            type='email'
            required
            autoComplete='email'
            value={email}
            onChange={(event) => setEmail(event.target.value)}
          />
          <TextField
            label='Название'
            hint='Введите название продукта.'
            value={plain}
            onChange={(event) => setPlain(event.target.value)}
          />
          <TextField
            label='Пароль'
            type='password'
            error='Не короче 10 символов'
            value='short'
            onChange={() => {}}
          />
          <TextField
            label='Цена, ₽'
            inputMode='decimal'
            value='1200'
            onChange={() => {}}
          />
          <TextAreaField
            label='Описание'
            hint='Опишите продукт.'
            hintAbove
            value={description}
            onChange={(event) => setDescription(event.target.value)}
          />
          <SelectField
            label='Тип продукта'
            value={choice}
            onChange={(event) => setChoice(event.target.value)}
          >
            <option value='product'>Продукт</option>
            <option value='service'>Услуга</option>
          </SelectField>
          <label className='flex items-center gap-2 text-sm text-ink-muted'>
            <input
              type='checkbox'
              className='accent-brand'
              checked={checked}
              onChange={(event) => setChecked(event.target.checked)}
            />
            <span>Показать архивные</span>
          </label>
          <Button type='submit' className='self-start'>
            Сохранить
          </Button>
          <output data-submissions>{submissions}</output>
        </form>
        <div className='flex flex-wrap items-center gap-2'>
          <StatusPill status='not_started' label='Не начато' />
          <StatusPill status='in_progress' label='В работе' />
          <StatusPill status='ready' label='Готово' />
          <StatusPill status='problem' label='Проблема' />
          <StatusPill status='not_required' label='Не требуется' />
        </div>
        <Alert>Не удалось сохранить данные.</Alert>
        <Skeleton className='h-10 w-full' />
        <Overlays />
      </Card>
    </main>
  );
}

createRoot(document.getElementById('root')!).render(
  new URLSearchParams(location.search).has('reactive') ? (
    <Reactive />
  ) : new URLSearchParams(location.search).has('extras') ? (
    <Extras />
  ) : (
    <Reference />
  ),
);

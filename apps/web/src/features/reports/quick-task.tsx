import { useProjectDisclosureIdentity } from '../../components/disclosure';
import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { setSectionOpen } from './journal-open';
import { useAddTask } from './journal-query';

const k = 'reports.quick';

/**
 * «+ Новая задача» in the sidebar (docs/domain/03 «Task journal · Adding»): from any page, a task with the typed
 * title goes to the top of «Новые», due today; «Новые» opens on the journal.
 */
export function QuickTask({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const identity = useProjectDisclosureIdentity() ?? projectId;
  const [open, setOpen] = useState(false);
  const [text, setText] = useState('');
  const input = useRef<HTMLTextAreaElement>(null);
  const add = useAddTask(projectId);

  const close = () => {
    setOpen(false);
    setText('');
    add.reset();
  };
  const save = () => {
    const title = text.trim();
    if (!title) {
      input.current?.focus();
      return;
    }
    add.mutate(
      { section: 'new', task: title },
      {
        onSuccess: () => {
          setSectionOpen(identity, 'new', true);
          close();
        },
      },
    );
  };

  if (!open) {
    return (
      <button
        type='button'
        onClick={() => setOpen(true)}
        className='mb-2 block w-full rounded-lg px-2 py-2 text-left text-sm text-ink-muted hover:bg-canvas hover:text-ink'
      >
        {t(`${k}.open`)}
      </button>
    );
  }
  return (
    <div className='mb-2 flex flex-col gap-2 rounded-lg border border-line bg-canvas p-2'>
      <label
        htmlFor='quick-task-input'
        className='text-xs font-medium text-ink'
      >
        {t(`${k}.label`)}
      </label>
      <textarea
        id='quick-task-input'
        ref={input}
        rows={3}
        // The composer opens to be typed into, as on live.
        // The composer mounts from the New task button and moves focus to the new field.
        // react-doctor-disable-next-line react-doctor/no-autofocus
        autoFocus
        value={text}
        placeholder={t(`${k}.placeholder`)}
        onChange={(e) => setText(e.target.value)}
        className='resize-y rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none'
      />
      {add.isError && (
        <Alert>{errorMessage(add.error, t('errors.generic'))}</Alert>
      )}
      <div className='flex gap-2'>
        <button
          type='button'
          onClick={save}
          disabled={add.isPending}
          className='rounded-md bg-brand px-3 py-1.5 text-xs font-medium text-on-brand hover:bg-brand-hover disabled:opacity-60'
        >
          {t(`${k}.save`)}
        </button>
        <button
          type='button'
          onClick={close}
          className='rounded-md border border-line bg-surface px-3 py-1.5 text-xs text-ink hover:bg-canvas'
        >
          {t(`${k}.close`)}
        </button>
      </div>
    </div>
  );
}

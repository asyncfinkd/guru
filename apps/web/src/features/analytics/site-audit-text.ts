import { type FocusEvent, useLayoutEffect, useRef } from 'react';

/** Retain text entered or submitted after an earlier inline save. */
export function useSiteAuditText(
  value: string,
  onSave: (value: string) => void,
) {
  const input = useRef<HTMLInputElement | HTMLTextAreaElement | null>(null);
  const edited = useRef(false);
  const submitted = useRef<string[]>([]);

  useLayoutEffect(() => {
    const saves = submitted.current;
    const acknowledged = saves.indexOf(value);
    // Keep a newer draft or queued edit when an older save is confirmed.
    saves.splice(0, acknowledged === -1 ? saves.length : acknowledged + 1);
    if (!edited.current && saves.length === 0 && input.current) {
      input.current.value = value;
    }
  }, [value]);

  const submit = (next: string) => {
    edited.current = false;
    if (submitted.current.at(-1) !== next) submitted.current.push(next);
    onSave(next);
  };
  return {
    inputProps: {
      ref: (element: HTMLInputElement | HTMLTextAreaElement | null) => {
        input.current = element;
      },
      defaultValue: value,
      onChange: () => {
        edited.current = true;
      },
      onBlur: (event: FocusEvent<HTMLInputElement | HTMLTextAreaElement>) => {
        const next = event.target.value;
        const previous = submitted.current.at(-1);
        const changedSinceSubmit =
          edited.current && previous !== undefined && next !== previous;
        edited.current = false;
        if (next !== value || changedSinceSubmit) submit(next);
      },
    },
    submit,
  };
}

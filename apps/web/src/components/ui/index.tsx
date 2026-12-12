import type {
  ButtonHTMLAttributes,
  ChangeEvent,
  InputHTMLAttributes,
  KeyboardEvent,
  ReactNode,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from 'react';
import { type RefObject, useId, useLayoutEffect, useRef } from 'react';

type ButtonVariant = 'primary' | 'secondary' | 'ghost';

const buttonStyles: Record<ButtonVariant, string> = {
  primary: 'bg-brand text-on-brand hover:bg-brand-hover disabled:opacity-60',
  secondary:
    'border border-line bg-surface text-ink hover:bg-canvas disabled:opacity-60',
  ghost: 'text-ink-muted hover:bg-canvas hover:text-ink',
};

export function Button({
  variant = 'primary',
  className = '',
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: ButtonVariant }) {
  return (
    <button
      type='button'
      className={`inline-flex h-10 items-center justify-center gap-2 rounded-lg px-4 text-sm font-medium transition-colors disabled:cursor-not-allowed ${buttonStyles[variant]} ${className}`}
      {...props}
    />
  );
}

/** Input types that hold short structured values; these stay a one-line <input>. Plain text wraps and grows. */
const FIXED_INPUT_TYPES = new Set([
  'email',
  'password',
  'date',
  'number',
  'url',
  'tel',
  'search',
]);

export function TextField({
  label,
  hint,
  error,
  className = '',
  ...props
}: InputHTMLAttributes<HTMLInputElement> & {
  label: string;
  hint?: string;
  error?: string;
}) {
  const id = useId();
  const fixed =
    (props.type !== undefined && FIXED_INPUT_TYPES.has(props.type)) ||
    props.inputMode === 'decimal' ||
    props.inputMode === 'numeric';
  return (
    <FieldShell
      id={id}
      label={label}
      error={error}
      hint={hint}
      className={className}
    >
      {fixed ? (
        <input
          id={id}
          aria-invalid={error ? true : undefined}
          aria-describedby={describedBy(id, error, hint)}
          className={`${fieldClass} h-10`}
          {...props}
        />
      ) : (
        <SingleLineText
          id={id}
          invalid={!!error}
          describedBy={describedBy(id, error, hint)}
          {...props}
        />
      )}
    </FieldShell>
  );
}

/**
 * A one-line text value shown in a textarea, so long text wraps and the field grows instead of scrolling sideways.
 * It keeps input behaviour: Enter submits the form, and pasted line breaks become spaces.
 */
function SingleLineText({
  id,
  invalid,
  describedBy: describedById,
  onChange,
  onKeyDown,
  ...props
}: InputHTMLAttributes<HTMLInputElement> & {
  id: string;
  invalid: boolean;
  describedBy?: string;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  useAutoGrow(ref, props.value);
  const textareaProps = props as TextareaHTMLAttributes<HTMLTextAreaElement>;
  return (
    <textarea
      ref={ref}
      id={id}
      aria-invalid={invalid ? true : undefined}
      aria-describedby={describedById}
      className={`${fieldClass} ${autoGrowClass}`}
      {...textareaProps}
      rows={1}
      onInput={(e) => fit(e.currentTarget)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' && !e.nativeEvent.isComposing) {
          e.preventDefault();
          e.currentTarget.form?.requestSubmit();
        }
        onKeyDown?.(e as unknown as KeyboardEvent<HTMLInputElement>);
      }}
      onChange={(e) => {
        if (/[\r\n]/.test(e.target.value))
          e.target.value = e.target.value.replace(/\r?\n/g, ' ');
        onChange?.(e as unknown as ChangeEvent<HTMLInputElement>);
      }}
    />
  );
}

export function Alert({ children }: { children: ReactNode }) {
  return (
    <div
      role='alert'
      className='rounded-lg border border-status-problem/30 bg-status-problem/5 px-3 py-2 text-sm text-status-problem'
    >
      {children}
    </div>
  );
}

export function Card({
  children,
  className = '',
  id,
}: {
  children: ReactNode;
  className?: string;
  id?: string;
}) {
  return (
    <div
      id={id}
      className={`rounded-xl border border-line bg-surface ${className}`}
    >
      {children}
    </div>
  );
}

/** One line tall when short (the height of a one-line input), taller as the text wraps. */
const autoGrowClass = 'min-h-10 resize-none overflow-hidden py-[9px] leading-5';

const fieldClass =
  'rounded-lg border border-line bg-surface px-3 text-sm text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none aria-[invalid]:border-status-problem';

function FieldShell({
  id,
  label,
  error,
  hint,
  children,
  className = '',
  hintAbove = false,
}: {
  id: string;
  label: string;
  error?: string;
  hint?: string;
  children: ReactNode;
  className?: string;
  hintAbove?: boolean;
}) {
  return (
    <div className={`flex flex-col gap-1.5 ${className}`}>
      {hintAbove && hint && (
        <p id={`${id}-hint`} className='text-xs text-ink-muted'>
          {hint}
        </p>
      )}
      <label htmlFor={id} className='text-sm font-medium text-ink'>
        {label}
      </label>
      {children}
      {error ? (
        <p id={`${id}-error`} className='text-sm text-status-problem'>
          {error}
        </p>
      ) : hint && !hintAbove ? (
        <p id={`${id}-hint`} className='text-xs text-ink-muted'>
          {hint}
        </p>
      ) : null}
    </div>
  );
}

const describedBy = (id: string, error?: string, hint?: string) =>
  error ? `${id}-error` : hint ? `${id}-hint` : undefined;

/**
 * Grows a textarea to fit its text, never below its `rows` height (or its min-height). Re-measures when the value changes and when
 * the textarea's width changes (window resize, or a closed block it sits in being opened).
 */
export function useAutoGrow(
  ref: RefObject<HTMLTextAreaElement | null>,
  value: unknown,
) {
  useLayoutEffect(() => {
    const el = ref.current;
    if (el) fit(el);
  }, [ref, value]);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    let width = el.clientWidth;
    const observer = new ResizeObserver(() => {
      if (el.clientWidth === width) return;
      width = el.clientWidth;
      fit(el);
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, [ref]);
}

function fit(el: HTMLTextAreaElement) {
  el.style.height = 'auto';
  // scrollHeight excludes borders; add them back so the last line is not clipped.
  const borders = el.offsetHeight - el.clientHeight;
  el.style.height = `${el.scrollHeight + borders}px`;
}

export function TextAreaField({
  label,
  error,
  hint,
  className = '',
  onInput,
  hintAbove,
  ...props
}: TextareaHTMLAttributes<HTMLTextAreaElement> & {
  label: string;
  error?: string;
  hint?: string;
  hintAbove?: boolean;
}) {
  const id = useId();
  const ref = useRef<HTMLTextAreaElement>(null);
  useAutoGrow(ref, props.value);
  return (
    <FieldShell
      id={id}
      label={label}
      error={error}
      hint={hint}
      className={className}
      hintAbove={hintAbove}
    >
      <textarea
        ref={ref}
        id={id}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy(id, error, hint)}
        className={`${fieldClass} ${autoGrowClass}`}
        onInput={(e) => {
          fit(e.currentTarget);
          onInput?.(e);
        }}
        {...props}
        // Height follows the text from one line up, so callers' `rows` is ignored.
        rows={1}
      />
    </FieldShell>
  );
}

export function SelectField({
  label,
  error,
  hint,
  className = '',
  children,
  ...props
}: SelectHTMLAttributes<HTMLSelectElement> & {
  label: string;
  error?: string;
  hint?: string;
}) {
  const id = useId();
  return (
    <FieldShell
      id={id}
      label={label}
      error={error}
      hint={hint}
      className={className}
    >
      <select
        id={id}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy(id, error, hint)}
        className={`${fieldClass} h-10`}
        {...props}
      >
        {children}
      </select>
    </FieldShell>
  );
}

/** A grey placeholder shaped like the content that is still loading. */
export function Skeleton({ className = '' }: { className?: string }) {
  return (
    <div
      aria-hidden
      className={`animate-pulse rounded-md bg-line/70 ${className}`}
    />
  );
}
export { Popover } from './popover';

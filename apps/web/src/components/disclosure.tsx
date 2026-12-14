import {
  type ComponentPropsWithRef,
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';

const Scope = createContext<string | null>(null);
const ProjectIdentity = createContext<string | null>(null);
const subscribers = new Map<string, Set<() => void>>();
const memory = new Map<string, string>();

export function ProjectDisclosureScope({
  userId,
  projectId,
  children,
}: {
  userId: string | undefined;
  projectId: string;
  children: ReactNode;
}) {
  const identity = userId ? JSON.stringify([userId, projectId]) : null;
  return (
    <ProjectIdentity.Provider value={identity}>
      <Scope.Provider value={identity}>{children}</Scope.Provider>
    </ProjectIdentity.Provider>
  );
}

export const useProjectDisclosureIdentity = () => useContext(ProjectIdentity);

export function DisclosureScope({
  name,
  children,
}: {
  name: string | null;
  children: ReactNode;
}) {
  const scope = useContext(Scope);
  const next = scope && name ? scope + '/' + encodeURIComponent(name) : scope;
  return (
    <Scope.Provider value={next} key={next}>
      {children}
    </Scope.Provider>
  );
}

export function useDisclosureStorageKey(name: string | undefined) {
  const scope = useContext(Scope);
  return scope && name
    ? `guru:disclosure:${scope}/${encodeURIComponent(name)}`
    : null;
}

function read(key: string) {
  const cached = memory.get(key);
  if (cached !== undefined) return cached;
  try {
    return localStorage.getItem(key) ?? '';
  } catch {
    return '';
  }
}

function listen(key: string, listener: () => void) {
  const listeners = subscribers.get(key) ?? new Set();
  subscribers.set(key, listeners);
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
    if (!listeners.size) subscribers.delete(key);
  };
}

function parse<T>(raw: string): T | undefined {
  try {
    return raw ? (JSON.parse(raw) as T) : undefined;
  } catch {
    return undefined;
  }
}

/** Remember an explicit choice, including false and null. Calls to reveal a card do not use this setter. */
export function useDisclosurePreference<T>(name: string | undefined) {
  const key = useDisclosureStorageKey(name);
  const [unscoped, setUnscoped] = useState<T>();
  const subscribe = useCallback(
    (listener: () => void) => (key ? listen(key, listener) : () => {}),
    [key],
  );
  const raw = useSyncExternalStore(subscribe, () => (key ? read(key) : ''));
  const set = (value: T) => {
    if (!key) return setUnscoped(value);
    const serialized = JSON.stringify(value);
    memory.set(key, serialized);
    try {
      localStorage.setItem(key, serialized);
    } catch {
      // The preference remains available in this tab.
    }
    subscribers.get(key)?.forEach((fn) => fn());
  };
  return [key ? parse<T>(raw) : unscoped, set] as const;
}

/** Capture native summary clicks, including keyboard activation, without recording programmatic opens. */
export function useDetailsActivation() {
  const ref = useRef<HTMLDetailsElement>(null);
  const manual = useRef<boolean | undefined>(undefined);
  useLayoutEffect(() => {
    const details = ref.current;
    if (!details) return;
    const record = (event: MouseEvent) => {
      const target = event.target;
      if (
        !event.defaultPrevented &&
        target instanceof Element &&
        target.closest('summary')?.parentElement === details &&
        !target.closest(
          'a, button, input, select, textarea, label, [role=button]',
        )
      ) {
        manual.current = !details.open;
      }
    };
    details.addEventListener('click', record);
    return () => details.removeEventListener('click', record);
  }, []);
  return [ref, manual] as const;
}

/** A native details element whose user-initiated changes are remembered under a stable key. */
export function Disclosure({
  preference,
  id,
  open,
  ref,
  onToggle,
  onManualToggle,
  scopeChildren = true,
  children,
  ...props
}: ComponentPropsWithRef<'details'> & {
  preference?: string;
  scopeChildren?: boolean;
  onManualToggle?: (details: HTMLDetailsElement) => void;
}) {
  const name = preference ?? id;
  const [saved, remember] = useDisclosurePreference<boolean>(name);
  const [details, manual] = useDetailsActivation();
  useImperativeHandle(ref, () => details.current!, [details]);

  return (
    <details
      {...props}
      id={id}
      open={saved ?? open}
      ref={details}
      onToggle={(event) => {
        // A nested disclosure's React toggle bubbles even though the native event does not.
        if (event.target !== event.currentTarget) return;
        const next = event.currentTarget.open;
        if (manual.current === next) {
          remember(next);
          onManualToggle?.(event.currentTarget);
        }
        manual.current = undefined;
        onToggle?.(event);
      }}
    >
      <DisclosureScope name={scopeChildren ? (name ?? null) : null}>
        {children}
      </DisclosureScope>
    </details>
  );
}

/** For disclosures implemented as buttons or mutually exclusive selections. */
export function useRememberedDisclosure<T>(name: string, initial: T) {
  const [saved, remember] = useDisclosurePreference<T>(name);
  const value = saved === undefined ? initial : saved;
  const set = (next: T | ((current: T) => T)) => {
    remember(
      typeof next === 'function' ? (next as (current: T) => T)(value) : next,
    );
  };
  return [value, set] as const;
}

import type { ReactNode, RefObject } from 'react';
import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';

const GAP = 8;
const EDGE = 8;

type Place = { top: number; left: number; maxHeight: number };

/**
 * A floating panel anchored to a trigger. It is rendered into `document.body` with fixed positioning,
 * so table wrappers with `overflow` never clip it or make it scroll. It opens below the trigger, or
 * above when there is more room there, and stays inside the viewport. Outside click and Escape close it.
 */
export function Popover({
  anchor,
  open,
  onClose,
  align = 'start',
  className = '',
  children,
  ...aria
}: {
  anchor: RefObject<HTMLElement | null>;
  open: boolean;
  onClose: () => void;
  align?: 'start' | 'end';
  className?: string;
  children: ReactNode;
  id?: string;
  role?: string;
  'aria-label'?: string;
}) {
  const panel = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState<Place | null>(null);

  const measure = useCallback(() => {
    const a = anchor.current?.getBoundingClientRect();
    const p = panel.current;
    if (!a || !p) return;
    const vw = document.documentElement.clientWidth;
    const vh = window.innerHeight;
    const width = p.offsetWidth;
    const height = p.scrollHeight;
    const below = vh - a.bottom - GAP - EDGE;
    const above = a.top - GAP - EDGE;
    const up = height > below && above > below;
    const maxHeight = Math.max(up ? above : below, 120);
    const top = up
      ? Math.max(EDGE, a.top - GAP - Math.min(height, maxHeight))
      : a.bottom + GAP;
    const wanted = align === 'end' ? a.right - width : a.left;
    const left = Math.min(
      Math.max(EDGE, wanted),
      Math.max(EDGE, vw - width - EDGE),
    );
    setPlace((old) =>
      old && old.top === top && old.left === left && old.maxHeight === maxHeight
        ? old
        : { top, left, maxHeight },
    );
  }, [anchor, align]);

  useLayoutEffect(() => {
    if (!open) {
      setPlace(null);
      return;
    }
    measure();
    // The content can change size while open (e.g. switching to the edit form): place it again.
    const content = panel.current;
    if (!content || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    for (const child of content.children) observer.observe(child);
    observer.observe(content);
    return () => observer.disconnect();
  }, [open, measure]);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      const target = e.target as Node;
      if (!panel.current?.contains(target) && !anchor.current?.contains(target))
        onClose();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    document.addEventListener('mousedown', onDown);
    document.addEventListener('keydown', onKey);
    window.addEventListener('scroll', measure, true);
    window.addEventListener('resize', measure);
    return () => {
      document.removeEventListener('mousedown', onDown);
      document.removeEventListener('keydown', onKey);
      window.removeEventListener('scroll', measure, true);
      window.removeEventListener('resize', measure);
    };
  }, [open, onClose, anchor, measure]);

  if (!open) return null;
  return createPortal(
    <div
      ref={panel}
      {...aria}
      style={{
        position: 'fixed',
        top: place?.top ?? 0,
        left: place?.left ?? 0,
        maxHeight: place?.maxHeight,
        visibility: place ? 'visible' : 'hidden',
      }}
      className={`z-50 overflow-y-auto rounded-xl border border-line bg-surface p-3 text-left shadow-lg ${className}`}
    >
      {children}
    </div>,
    document.body,
  );
}

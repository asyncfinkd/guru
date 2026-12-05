import { type ReactNode, useState } from "react";

/**
 * A collapsible block whose body mounts on the first open, so its requests go out only when the user opens it.
 * It stays mounted after that, so collapsing does not drop what the user typed.
 */
export function LazyDetails({
  className,
  summary,
  bodyClassName,
  children,
}: {
  className: string;
  summary: ReactNode;
  bodyClassName: string;
  children: ReactNode;
}) {
  const [opened, setOpened] = useState(false);
  return (
    <details className={className} onToggle={(e) => e.currentTarget.open && setOpened(true)}>
      {summary}
      <div className={bodyClassName}>{opened && children}</div>
    </details>
  );
}

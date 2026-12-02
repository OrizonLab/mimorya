import type { ReactNode } from 'react';
import { Help } from './help';

/**
 * A screen's title, its description in one sentence a technician
 * understands, and the detail folded beneath it (ADR-229).
 */
export function PageHeader({
  title,
  description,
  help,
  actions,
}: {
  title: string;
  description?: string;
  help?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <div className="mb-6 flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
      <div>
        <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
        {description && <p className="mt-1 max-w-2xl text-sm text-muted">{description}</p>}
        {help && <Help>{help}</Help>}
      </div>
      {actions}
    </div>
  );
}

import type { ReactNode } from 'react';
import { Help } from '@/components/ui';

/** A tab's description in one sentence, and its detail folded beneath (ADR-229). */
export function TabIntro({ description, help }: { description: string; help?: ReactNode }) {
  return (
    <div className="mb-6">
      <p className="max-w-2xl text-sm text-muted">{description}</p>
      {help && <Help>{help}</Help>}
    </div>
  );
}

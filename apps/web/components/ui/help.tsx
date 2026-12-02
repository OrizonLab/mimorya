import type { ReactNode } from 'react';

/**
 * The detail of a screen, folded under « Comment ça marche ? » (ADR-229):
 * its description stays one sentence, what it does in depth is a click
 * away. A native disclosure: reached and opened with the keyboard.
 */
export function Help({ children }: { children: ReactNode }) {
  return (
    <details className="group mt-2 max-w-2xl text-sm">
      <summary className="w-fit cursor-pointer rounded text-accent hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
        Comment ça marche ?
      </summary>
      <div className="mt-2 flex flex-col gap-2 text-muted">{children}</div>
    </details>
  );
}

'use client';

import { useEffect, useRef, type ReactNode } from 'react';

/** Where a viewer's browser remembers whether the advanced settings are open. */
const REMEMBERED = 'mimorya.llm.advanced-open';

/**
 * Every setting of the model a preset does not choose for the company
 * (ADR-230), folded under « Réglages avancés »; opened from « Personnalisé »
 * (`opening` changes), and left open or folded as this browser last left
 * it, a viewer's convenience only.
 */
export function AdvancedSettings({ opening, children }: { opening: number; children: ReactNode }) {
  const details = useRef<HTMLDetailsElement>(null);

  useEffect(() => {
    try {
      if (details.current && window.localStorage.getItem(REMEMBERED) === 'open') {
        details.current.open = true;
      }
    } catch {
      // Storage refused (a private window): folded, as by default.
    }
  }, []);

  useEffect(() => {
    if (opening > 0 && details.current) {
      details.current.open = true;
      const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      details.current.scrollIntoView({ block: 'start', behavior: still ? 'auto' : 'smooth' });
    }
  }, [opening]);

  return (
    <details
      ref={details}
      className="group rounded-lg border border-line"
      onToggle={(event) => {
        try {
          window.localStorage.setItem(REMEMBERED, event.currentTarget.open ? 'open' : 'folded');
        } catch {
          // Not remembered: nothing else depends on it.
        }
      }}
    >
      <summary className="cursor-pointer rounded-lg px-4 py-3 font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
        Réglages avancés
      </summary>
      <div className="flex flex-col gap-6 border-t border-line p-4">{children}</div>
    </details>
  );
}

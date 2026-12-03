'use client';

import { Check } from 'lucide-react';
import { Button, cx } from '@/components/ui';
import { ADMIN_SECTIONS, type AdminSectionKey } from '@/lib/admin-sections';
import type { GettingStarted as Steps } from '@/lib/api';
import { STEPS } from './steps';

const LABELS = new Map<AdminSectionKey, string>(ADMIN_SECTIONS.map((s) => [s.key, s.label]));

/**
 * The « Mise en route » of the administration (ADR-237): the steps of the
 * company's start its reader takes, each leading to its tab, and how many
 * are done (`useGettingStarted`).
 */
export function GettingStarted({
  steps,
  onOpen,
  onHide,
  hiding,
}: {
  steps: Steps;
  onOpen: (section: AdminSectionKey) => void;
  onHide: () => void;
  hiding: boolean;
}) {
  const done = steps.steps.filter((s) => s.done).length;
  const total = steps.steps.length;
  return (
    <section
      aria-labelledby="getting-started-title"
      className="mb-6 rounded-xl border border-line bg-surface p-4"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 id="getting-started-title" className="text-base font-semibold">
            Mise en route
          </h2>
          <p className="text-sm text-muted">
            {done === total
              ? 'Votre entreprise est prête : toutes les étapes sont faites.'
              : `${done} étape${done > 1 ? 's' : ''} faite${done > 1 ? 's' : ''} sur ${total}.`}
          </p>
        </div>
        <Button variant="ghost" loading={hiding} onClick={onHide}>
          Masquer la mise en route
        </Button>
      </div>
      <div
        role="progressbar"
        aria-label="Étapes faites"
        aria-valuemin={0}
        aria-valuemax={total}
        aria-valuenow={done}
        className="mt-3 flex gap-1"
      >
        {steps.steps.map(({ step, done: finished }) => (
          <span
            key={step}
            className={cx('h-1.5 flex-1 rounded-full', finished ? 'bg-ok' : 'bg-surface-2')}
          />
        ))}
      </div>
      <ol className="mt-4 flex flex-col gap-3">
        {steps.steps.map(({ step, done: finished }, index) => {
          const { title, text, section: tab } = STEPS[step];
          const label = LABELS.get(tab) ?? tab;
          return (
            <li key={step} className="flex flex-wrap items-start gap-3">
              <span
                aria-hidden
                className={
                  finished
                    ? 'flex size-6 shrink-0 items-center justify-center rounded-full bg-ok-soft text-ok'
                    : 'flex size-6 shrink-0 items-center justify-center rounded-full bg-surface-2 text-xs font-medium text-muted'
                }
              >
                {finished ? <Check className="size-4" /> : index + 1}
              </span>
              <div className="min-w-0 flex-1">
                <p className={finished ? 'text-sm font-medium text-muted' : 'text-sm font-medium'}>
                  {title}
                  {finished && <span className="sr-only"> : fait</span>}
                </p>
                {!finished && <p className="text-sm text-muted">{text}</p>}
              </div>
              {!finished && (
                <button
                  type="button"
                  onClick={() => onOpen(tab)}
                  className="rounded-md text-sm font-medium text-fg underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                >
                  Ouvrir « {label} »
                </button>
              )}
            </li>
          );
        })}
      </ol>
    </section>
  );
}

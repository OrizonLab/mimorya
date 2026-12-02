import type { ReactNode } from 'react';
import { AutomationTabs } from '@/components/automations';
import { PageHeader } from '@/components/ui';

/** « Automatisations » (ADR-229): its missions, scheduled tasks and triggers. */
export default function AutomationsLayout({ children }: { children: ReactNode }) {
  return (
    <div className="mx-auto w-full max-w-4xl px-4 py-8">
      <PageHeader
        title="Automatisations"
        description="Ce que l’assistant fait pour vous sans attendre un message : un long travail, une demande à heure fixe ou un envoi de vos autres outils."
      />
      <AutomationTabs />
      {children}
    </div>
  );
}

import { Card } from '@/components/ui';
import { ValueReportScreen } from './value-report-screen';

/**
 * « Mon bilan » in « Mon compte » (ADR-246): what the assistant brought the
 * signed-in person, theirs alone, in hours; no one else reads it.
 */
export function OwnValueReport() {
  return (
    <Card className="p-4">
      <section aria-labelledby="own-value-report-title" className="flex flex-col gap-3">
        <h2 id="own-value-report-title" className="font-medium">
          Mon bilan
        </h2>
        <p className="max-w-2xl text-sm text-muted">
          Ce que l’assistant vous a apporté : vos demandes traitées, le temps qu’elles vous ont fait
          gagner, estimé, et ce que l’IA a coûté pour elles. Ce bilan n’est visible que par vous.
        </p>
        <ValueReportScreen own />
      </section>
    </Card>
  );
}

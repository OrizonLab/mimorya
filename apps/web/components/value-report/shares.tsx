import { Card } from '@/components/ui';
import type { ValueFigures } from '@/lib/api';
import { formatNumber, formatShare } from '@/lib/format';

/**
 * The actions validated and refused, and the requests answered on
 * (ADR-246): each said in words and figures, the bar beneath only drawing
 * what they say.
 */
export function Shares({ figures }: { figures: ValueFigures }) {
  const decided = figures.actionsApproved + figures.actionsRefused;
  const approved = formatShare(figures.actionsApproved, decided);
  const refused = formatShare(figures.actionsRefused, decided);
  const answered = formatShare(figures.answered, figures.answerable);
  return (
    <section aria-labelledby="value-shares" className="flex flex-col gap-2">
      <h2 id="value-shares" className="font-medium">
        Validations et avis
      </h2>
      <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
        <Card className="flex flex-col gap-2 p-4">
          <p className="text-sm text-muted">Actions soumises à validation</p>
          {approved === null || refused === null ? (
            <p className="text-sm">Aucune action soumise à validation sur cette période.</p>
          ) : (
            <>
              <p className="text-sm">
                Validées : {approved} ({formatNumber(figures.actionsApproved)}) · Refusées :{' '}
                {refused} ({formatNumber(figures.actionsRefused)})
              </p>
              <Proportion part={figures.actionsApproved} whole={decided} />
            </>
          )}
        </Card>
        <Card className="flex flex-col gap-2 p-4">
          <p className="text-sm text-muted">Demandes avec un avis sur le temps gagné</p>
          {answered === null ? (
            <p className="text-sm">Aucune demande ne pouvait recevoir d’avis sur cette période.</p>
          ) : (
            <>
              <p className="text-sm">
                {answered} ({formatNumber(figures.answered)} sur {formatNumber(figures.answerable)})
              </p>
              <Proportion part={figures.answered} whole={figures.answerable} />
            </>
          )}
        </Card>
      </div>
    </section>
  );
}

/** `part` of `whole` as a bar, beside the words that say it. */
function Proportion({ part, whole }: { part: number; whole: number }) {
  const width = whole > 0 ? (part / whole) * 100 : 0;
  return (
    <div aria-hidden className="h-2 overflow-hidden rounded-full bg-surface-2">
      <div
        className="h-full rounded-full bg-accent forced-colors:bg-[CanvasText]"
        style={{ width: `${width}%` }}
      />
    </div>
  );
}

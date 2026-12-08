import { ScrollText } from 'lucide-react';
import type { HistorySummary } from '@/lib/api';

/**
 * Where a conversation's earlier messages stop being reread word for word
 * (ADR-145, ADR-146): the assistant rereads their summary instead, which its
 * owner may read too. Shown after the last message the summary covers, or
 * first when that message is no longer among those shown; in between, it
 * says when some of the messages it covers are no longer shown above it.
 * A summary that lags says how many of the messages after it are neither
 * summarised nor reread yet, until the assistant's next answers catch up
 * (ADR-149). A summary whose text the retention erased, with older messages
 * it reflected, says that the messages it covers are no longer reread at
 * all; one written afresh since, which of them it reflects (ADR-256).
 */
export function HistorySummaryNote({
  summary,
  shown,
}: {
  summary: HistorySummary;
  /** How many of the messages it covers are shown above it; `null` when none. */
  shown: number | null;
}) {
  const text = summary.summary;
  const reflected = summary.foldedMessages;
  const erased = summary.notReflected;
  const covered = reflected + erased;
  const lagging = summary.notReplayed;
  const behind =
    lagging > 1
      ? ` Les ${lagging} messages suivants ne sont pas encore résumés, et l’assistant ne les relit pas : ils le seront après ses prochaines réponses.`
      : lagging === 1
        ? ' Le message suivant n’est pas encore résumé, et l’assistant ne le relit pas : il le sera après sa prochaine réponse.'
        : '';
  const retention =
    'avec les messages plus anciens, selon la durée de conservation fixée par votre entreprise';
  let said: string;
  if (text === null) {
    const its = covered > 1 ? 'leur' : 'son';
    said = `L’assistant ne relit plus ${which(covered, shown)}. La plateforme a effacé ${its} résumé ${retention}.`;
  } else if (erased > 0) {
    const last = reflected > 1 ? `les ${reflected} derniers d’entre eux` : 'le dernier d’entre eux';
    const first = erased > 1 ? `des ${erased} premiers` : 'du premier';
    said = `L’assistant ne relit plus mot pour mot ${which(covered, shown)} : il relit ${last} à travers un résumé, établi par la plateforme. Elle a effacé le résumé ${first} ${retention}.`;
  } else {
    said = `${subject(covered, shown)} ${covered > 1 ? 'sont résumés' : 'est résumé'} pour l’assistant : il ne ${covered > 1 ? 'les' : 'le'} relit plus mot pour mot, mais à travers ce résumé, établi par la plateforme.`;
  }
  return (
    <div
      role="note"
      className="flex flex-col gap-2 rounded-lg border border-line bg-surface-2 px-3 py-2 text-xs text-muted"
    >
      <p className="flex items-start gap-2">
        <ScrollText className="mt-0.5 size-3.5 shrink-0" aria-hidden />
        <span>
          {said}
          {behind}
        </span>
      </p>
      {text !== null && (
        <details>
          <summary className="cursor-pointer select-none">Voir le résumé</summary>
          <p className="mt-2 whitespace-pre-wrap text-sm text-fg">{text}</p>
        </details>
      )}
    </div>
  );
}

/** The `count` messages up to the last the summary covers, as placed. */
function which(count: number, shown: number | null): string {
  if (shown === null) {
    return count > 1
      ? `les ${count} premiers messages de cette conversation`
      : 'le premier message de cette conversation';
  }
  if (shown >= count) return count > 1 ? `les ${count} messages ci-dessus` : 'le message ci-dessus';
  return `les ${count} premiers messages de cette conversation, jusqu’au message ci-dessus`;
}

/** The same, opening a sentence; an apposition closed before its verb. */
function subject(count: number, shown: number | null): string {
  const words = which(count, shown);
  const opened = words.charAt(0).toUpperCase() + words.slice(1);
  return shown !== null && shown < count ? `${opened},` : opened;
}

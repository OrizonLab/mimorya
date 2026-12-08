import { Eraser } from 'lucide-react';
import { formatDate } from '@/lib/format';

/**
 * Up to when a conversation still active lost its messages to the
 * retention (ADR-256): those written before its company's duration are
 * deleted, with the requests they started, while the conversation goes on.
 * The instant is shown with its time: messages of that day written after it
 * are kept.
 */
export function PurgedMessagesNote({ before }: { before: string }) {
  return (
    <p
      role="note"
      className="flex items-start gap-2 rounded-lg border border-line bg-surface-2 px-3 py-2 text-xs text-muted"
    >
      <Eraser className="mt-0.5 size-3.5 shrink-0" aria-hidden />
      <span>
        La plateforme a supprimé les messages de cette conversation antérieurs au{' '}
        {formatDate(before)}, avec les demandes qu’ils avaient lancées, selon la durée de
        conservation fixée par votre entreprise.
      </span>
    </p>
  );
}

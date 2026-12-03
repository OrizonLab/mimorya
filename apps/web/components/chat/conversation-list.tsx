import { Archive, MessageSquarePlus, MessagesSquare } from 'lucide-react';
import Link from 'next/link';
import { cx, Failure, ListCut, Spinner } from '@/components/ui';
import type { ConversationSummary } from '@/lib/api';
import { gatewayLabel } from '@/lib/labels';
import { conversationHref } from './use-conversation';

/** Conversation list: a column on large screens, a drawer on small ones. */
export function ConversationList({
  conversations,
  cutAt,
  archived,
  onArchived,
  error,
  onRetry,
  activeId,
  open,
  onClose,
}: {
  conversations: ConversationSummary[] | null;
  /** How many are listed at most, when older ones are left out (ADR-238). */
  cutAt: number | null;
  /** The archived ones are listed instead of the others. */
  archived: boolean;
  onArchived: (archived: boolean) => void;
  error: string | null;
  onRetry: () => void;
  activeId: string | null;
  open: boolean;
  onClose: () => void;
}) {
  return (
    <>
      <aside
        aria-label="Liste des conversations"
        className={cx(
          'w-72 shrink-0 flex-col border-r border-line bg-surface',
          open ? 'fixed inset-y-0 left-0 z-40 flex shadow-xl' : 'hidden md:flex',
        )}
      >
        <div className="flex items-center justify-between gap-2 p-3">
          <span className="text-sm font-semibold">
            {archived ? 'Conversations archivées' : 'Conversations'}
          </span>
          <Link
            href="/chat"
            onClick={onClose}
            className="inline-flex items-center gap-1.5 rounded-lg px-2 py-1 text-sm text-accent hover:bg-accent-soft"
          >
            <MessageSquarePlus className="size-4" aria-hidden /> Nouvelle
          </Link>
        </div>
        <ul className="flex-1 overflow-y-auto px-2 pb-3">
          {error && (
            <li className="px-2 py-2">
              <Failure message={error} onRetry={onRetry} />
            </li>
          )}
          {conversations === null && !error && <Spinner />}
          {conversations?.length === 0 && (
            <li className="px-2 py-4 text-sm text-muted">
              {archived ? 'Aucune conversation archivée.' : 'Aucune conversation pour le moment.'}
            </li>
          )}
          {conversations?.map((c) => (
            <li key={c.id}>
              <Link
                href={conversationHref(c.id, archived)}
                onClick={onClose}
                aria-current={c.id === activeId ? 'page' : undefined}
                className={cx(
                  'flex items-center gap-2 rounded-lg px-3 py-2 text-sm',
                  c.id === activeId
                    ? 'bg-accent-soft text-accent'
                    : 'text-muted hover:bg-surface-2 hover:text-fg',
                )}
              >
                <span className="truncate">{c.title}</span>
                {/* Held on the company's Slack application, Telegram bot or Teams bot (ADR-128, ADR-135, ADR-140). */}
                {c.gateway && (
                  <span className="ml-auto shrink-0 rounded border border-line px-1.5 text-[0.7rem]">
                    <span className="sr-only">tenue dans </span>
                    {gatewayLabel(c.gateway)}
                  </span>
                )}
              </Link>
            </li>
          ))}
          {conversations && cutAt !== null && (
            <li className="px-3 py-2">
              <ListCut>
                {archived
                  ? `Seules les ${cutAt} conversations archivées modifiées le plus récemment sont listées.`
                  : `Seules les ${cutAt} conversations modifiées le plus récemment sont listées.`}
              </ListCut>
            </li>
          )}
        </ul>
        <div className="border-t border-line p-2">
          <button
            type="button"
            onClick={() => onArchived(!archived)}
            className="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm text-muted hover:bg-surface-2 hover:text-fg"
          >
            {archived ? (
              <MessagesSquare className="size-4" aria-hidden />
            ) : (
              <Archive className="size-4" aria-hidden />
            )}
            {archived ? 'Revenir aux conversations' : 'Voir les archivées'}
          </button>
        </div>
      </aside>
      {open && (
        <button
          type="button"
          aria-label="Fermer la liste"
          className="fixed inset-0 z-30 bg-black/30 md:hidden"
          onClick={onClose}
        />
      )}
    </>
  );
}

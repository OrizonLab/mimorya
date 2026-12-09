'use client';

import { PanelLeft } from 'lucide-react';
import { Fragment, useEffect, useRef, useState } from 'react';
import { ApprovalCard } from '@/components/approvals';
import { cx, ErrorNote, Failure, ListCut, Spinner } from '@/components/ui';
import type { ConversationDetail, RequestFeedback } from '@/lib/api';
import { useCan, useMe } from '@/lib/me-context';
import { ActivityPanel } from './activity-panel';
import { Composer } from './composer';
import { ConversationHeader } from './conversation-header';
import { ConversationList } from './conversation-list';
import { GatewayNote } from './gateway-note';
import { HistorySummaryNote } from './history-summary-note';
import { MessageItem } from './message-item';
import { PurgedMessagesNote } from './purged-messages-note';
import { TimeSavedQuestion } from './time-saved-question';
import { useAttachments } from './use-attachments';
import { useConversation } from './use-conversation';
import { Welcome } from './welcome';

export function ChatView({
  conversationId,
  archived,
}: {
  conversationId: string | null;
  /** The archived conversations are listed instead of the others. */
  archived: boolean;
}) {
  const me = useMe();
  // Without the right to converse, nothing is sent: the composer says so.
  const mayConverse = useCan('agent:use');
  const chat = useConversation(conversationId, archived);
  const { detail, activity, busy, pendingApprovals } = chat;
  const [input, setInput] = useState('');
  // The files joined to the message being written (ADR-262).
  const files = useAttachments();
  const [listOpen, setListOpen] = useState(false);
  const bottomRef = useRef<HTMLDivElement>(null);
  // Shown after the last message it covers, or first when that one is no
  // longer among the messages loaded (ADR-146).
  const summary = detail?.historySummary ?? null;
  const covered = summary
    ? (detail?.messages.findIndex((m) => m.id === summary.throughMessageId) ?? -1)
    : -1;
  // How many of the messages it covers are shown above it.
  const shownAbove = covered >= 0 ? covered + 1 : null;
  // The question about the time saved goes under the last answer of each
  // request that came to its end (ADR-245).
  const asked = askedAfter(detail);

  // What appears at the bottom is brought into view, failures included.
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth', block: 'end' });
  }, [
    detail?.messages.length,
    activity.steps.length,
    activity.draft,
    activity.lost,
    pendingApprovals.length,
    chat.approvalsError,
  ]);

  async function send() {
    if (files.joining || files.refused) return;
    if (await chat.send(input, files.joined)) {
      setInput('');
      files.clear();
    }
  }

  return (
    <div className="flex min-h-0 flex-1">
      <ConversationList
        conversations={chat.conversations}
        cutAt={chat.conversationsCut}
        archived={archived}
        onArchived={chat.listArchived}
        error={chat.listError}
        onRetry={chat.reloadConversations}
        activeId={conversationId}
        open={listOpen}
        onClose={() => setListOpen(false)}
      />
      <section className="flex min-w-0 flex-1 flex-col">
        <div
          className={cx(
            'flex items-center gap-2 border-b border-line px-4 py-2',
            !detail && 'md:hidden',
          )}
        >
          <button
            type="button"
            onClick={() => setListOpen(true)}
            aria-label={detail ? 'Conversations' : undefined}
            className="flex items-center gap-2 text-sm text-muted md:hidden"
          >
            <PanelLeft className="size-4" aria-hidden />
            {!detail && 'Conversations'}
          </button>
          {detail && (
            <ConversationHeader
              key={detail.conversation.id}
              conversation={detail.conversation}
              onChanged={chat.changed}
            />
          )}
        </div>
        <div className="flex-1 overflow-y-auto">
          <div className="mx-auto flex max-w-3xl flex-col gap-5 px-4 py-6">
            {!conversationId && <Welcome onPick={setInput} />}
            {conversationId && !detail && !chat.error && <Spinner />}
            {detail?.conversation.archived && (
              <p
                role="note"
                className="rounded-lg border border-line bg-surface-2 px-3 py-2 text-xs text-muted"
              >
                Cette conversation est archivée : elle n’est plus dans la liste de vos
                conversations, mais parmi les archivées. Désarchivez-la pour y écrire de nouveau.
              </p>
            )}
            {detail?.conversation.gateway && <GatewayNote gateway={detail.conversation.gateway} />}
            {detail?.messagesPurgedBefore && (
              <PurgedMessagesNote before={detail.messagesPurgedBefore} />
            )}
            {detail && detail.messagesLeftOut > 0 && (
              <ListCut>
                {detail.messagesLeftOut > 1
                  ? `Les ${detail.messagesLeftOut} premiers messages de cette conversation ne sont pas affichés : seuls les ${detail.messages.length} derniers le sont.`
                  : `Le premier message de cette conversation n’est pas affiché : seuls les ${detail.messages.length} derniers le sont.`}
              </ListCut>
            )}
            {summary && shownAbove === null && (
              <HistorySummaryNote summary={summary} shown={null} />
            )}
            {detail?.messages.map((m) => {
              const feedback = asked.get(m.id);
              return (
                <Fragment key={m.id}>
                  <MessageItem message={m} />
                  {feedback && <TimeSavedQuestion key={feedback.runId} feedback={feedback} />}
                  {summary?.throughMessageId === m.id && (
                    <HistorySummaryNote summary={summary} shown={shownAbove} />
                  )}
                </Fragment>
              );
            })}
            {busy && <ActivityPanel activity={activity} />}
            {busy && activity.lost && (
              <Failure
                message="Le suivi en direct de la demande est interrompu."
                onRetry={chat.reconnectRun}
              />
            )}
            {pendingApprovals.map((a) => (
              <ApprovalCard key={a.id} approval={a} onDecided={() => chat.dismissApproval(a.id)} />
            ))}
            {activity.status === 'awaiting_approval' &&
              pendingApprovals.length === 0 &&
              busy &&
              (chat.approvalsError ? (
                <Failure message={chat.approvalsError} onRetry={chat.reloadApprovals} />
              ) : (
                <p className="text-sm text-muted">Chargement de la demande de validation…</p>
              ))}
            {chat.error && <ErrorNote message={chat.error} />}
            <div ref={bottomRef} />
          </div>
        </div>
        <Composer
          value={input}
          onChange={setInput}
          onSend={() => void send()}
          files={files}
          busy={busy}
          sending={chat.sending}
          disabled={!me.assistant.available || !mayConverse || !!detail?.conversation.archived}
        />
      </section>
    </div>
  );
}

/** Each request's feedback, by the id of its last answer shown. */
function askedAfter(detail: ConversationDetail | null): Map<string, RequestFeedback> {
  const asked = new Map<string, RequestFeedback>();
  if (!detail) return asked;
  const lastAnswer = new Map<string, string>();
  for (const m of detail.messages) {
    if (m.role === 'assistant' && m.runId) lastAnswer.set(m.runId, m.id);
  }
  for (const f of detail.feedback) {
    const id = lastAnswer.get(f.runId);
    if (id) asked.set(id, f);
  }
  return asked;
}

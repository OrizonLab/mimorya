'use client';

import { useRouter } from 'next/navigation';
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  api,
  ApiError,
  loadFailure,
  type Approval,
  type ApprovalList,
  type ConversationCreated,
  type ConversationDetail,
  type ConversationList,
  type ConversationSummary,
  type Message,
  type MessageAccepted,
  type MessageAttachment,
  type NewMessage,
  type RunStatus,
} from '@/lib/api';
import { useRunStream } from './use-run-stream';

/** A run the conversation still follows: waiting for a worker, under way, or paused. */
const ACTIVE: ReadonlySet<RunStatus> = new Set<RunStatus>([
  'queued',
  'running',
  'awaiting_approval',
]);

/**
 * State of the chat screen: the conversation list, the open conversation,
 * its active run (streamed) and the approvals that run is waiting for. The
 * archived conversations are listed instead of the others while the address
 * says so (`?archived=1`), kept from one conversation to the next.
 */
export function useConversation(conversationId: string | null, showArchived: boolean) {
  const router = useRouter();
  const [conversations, setConversations] = useState<ConversationSummary[] | null>(null);
  // How many are listed at most, when older ones are left out (ADR-238).
  const [conversationsCut, setConversationsCut] = useState<number | null>(null);
  const [detail, setDetail] = useState<ConversationDetail | null>(null);
  const [activeRunId, setActiveRunId] = useState<string | null>(null);
  const [approvals, setApprovals] = useState<Approval[]>([]);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [listError, setListError] = useState<string | null>(null);
  const [approvalsError, setApprovalsError] = useState<string | null>(null);

  // Only the latest load is shown: the list may be switched meanwhile.
  const listLoad = useRef(0);
  const loadConversations = useCallback(() => {
    const load = ++listLoad.current;
    setListError(null);
    api
      .get<ConversationList>(showArchived ? '/conversations?archived=true' : '/conversations')
      .then((r) => {
        if (load !== listLoad.current) return;
        setConversations(r.conversations);
        setConversationsCut(r.cutAt);
      })
      // Said as such: an empty list would claim there is no conversation.
      .catch((e: unknown) => {
        if (load === listLoad.current) setListError(loadFailure(e));
      });
  }, [showArchived]);

  /** Lists the archived conversations, or the others, by the address. */
  const listArchived = useCallback(
    (archived: boolean) => {
      setConversations(null);
      setConversationsCut(null);
      router.replace(conversationHref(conversationId, archived));
    },
    [conversationId, router],
  );

  // A failure is kept apart: the run waits on these, which can be loaded
  // again. Loaded when the run's stream announces a wait, live or replayed
  // when a waiting conversation is opened: a run that waited more than once
  // replays each wait, so loads may overlap; only the latest one is shown.
  const approvalsLoad = useRef(0);
  const loadApprovals = useCallback(async (runId: string) => {
    const load = ++approvalsLoad.current;
    setApprovalsError(null);
    try {
      const r = await api.get<ApprovalList>('/approvals');
      if (load !== approvalsLoad.current) return;
      setApprovals(r.approvals.filter((a) => a.runId === runId));
    } catch (e) {
      if (load === approvalsLoad.current) setApprovalsError(loadFailure(e));
    }
  }, []);

  const loadDetail = useCallback(async () => {
    if (!conversationId) return;
    try {
      const d = await api.get<ConversationDetail>(`/conversations/${conversationId}`);
      setDetail(d);
      const active = d.runs.find((r) => ACTIVE.has(r.status));
      setActiveRunId(active?.id ?? null);
      // A run waiting for a validation announces it again on its stream, which
      // replays its events: its approvals are loaded then, not twice.
      setApprovals([]);
    } catch (e) {
      setError(
        e instanceof ApiError && e.status === 404 ? 'Conversation introuvable' : loadFailure(e),
      );
    }
  }, [conversationId]);

  useEffect(loadConversations, [loadConversations]);
  useEffect(() => {
    setDetail(null);
    setError(null);
    void loadDetail();
  }, [loadDetail]);

  const onRunFinished = useCallback(
    (status: RunStatus) => {
      if (status === 'awaiting_approval' && activeRunId) {
        void loadApprovals(activeRunId);
        return;
      }
      void loadDetail();
      loadConversations();
    },
    [activeRunId, loadApprovals, loadDetail, loadConversations],
  );
  const { activity, reconnect } = useRunStream(activeRunId, onRunFinished);

  /**
   * Sends a message with the files joined to it (ADR-262), creating the
   * conversation first if needed; true once accepted.
   */
  const send = useCallback(
    async (text: string, attachments: MessageAttachment[] = []): Promise<boolean> => {
      const content = text.trim();
      if ((!content && attachments.length === 0) || sending) return false;
      setSending(true);
      setError(null);
      try {
        let id = conversationId;
        if (!id) {
          const created = await api.post<ConversationCreated>('/conversations');
          id = created.conversation.id;
        }
        const started = await api.post<MessageAccepted>(`/conversations/${id}/messages`, {
          content,
          attachmentIds: attachments.map((a) => a.id),
        } satisfies NewMessage);
        if (id !== conversationId) {
          router.push(`/chat/${id}`);
          return true;
        }
        setDetail((d) =>
          d
            ? {
                ...d,
                messages: [...d.messages, localMessage(content, attachments, started.runId)],
              }
            : d,
        );
        setActiveRunId(started.runId);
        setApprovals([]);
        return true;
      } catch (e) {
        setError(e instanceof ApiError ? e.message : 'Envoi impossible');
        return false;
      } finally {
        setSending(false);
      }
    },
    [conversationId, router, sending],
  );

  const dismissApproval = useCallback(
    (approvalId: string) => setApprovals((list) => list.filter((a) => a.id !== approvalId)),
    [],
  );

  /**
   * The open conversation renamed, archived or restored: its title and
   * state read again, and the list. Its messages, its request under way and
   * the validations that request waits for are left as they are.
   */
  const changed = useCallback(async () => {
    loadConversations();
    if (!conversationId) return;
    try {
      const d = await api.get<ConversationDetail>(`/conversations/${conversationId}`);
      setDetail((shown) => (shown ? { ...shown, conversation: d.conversation } : shown));
    } catch (e) {
      setError(loadFailure(e));
    }
  }, [conversationId, loadConversations]);

  return {
    conversations,
    conversationsCut,
    listArchived,
    changed,
    listError,
    reloadConversations: loadConversations,
    detail,
    error,
    approvalsError,
    reloadApprovals: () => void (activeRunId && loadApprovals(activeRunId)),
    sending,
    busy: activeRunId !== null,
    activity,
    reconnectRun: reconnect,
    pendingApprovals: approvals.filter((a) => a.status === 'pending'),
    send,
    dismissApproval,
  };
}

/** Optimistic copy of the user's message until the conversation is reloaded. */
function localMessage(content: string, attachments: MessageAttachment[], runId: string): Message {
  return {
    id: `local-${Date.now()}`,
    role: 'user',
    content,
    runId,
    createdAt: new Date().toISOString(),
    metadata: {},
    attachments,
  };
}

/** The address of a conversation, or of a new one, with the archived listed or not. */
export function conversationHref(id: string | null, archived: boolean): string {
  const path = id ? `/chat/${id}` : '/chat';
  return archived ? `${path}?archived=1` : path;
}

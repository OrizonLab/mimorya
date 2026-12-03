'use client';

import { Archive, ArchiveRestore, Pencil } from 'lucide-react';
import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Button, ErrorNote, Input } from '@/components/ui';
import { api, useAction, type ConversationChanges, type ConversationSummary } from '@/lib/api';

/**
 * Title of the open conversation, renamed or archived by its owner (issue
 * #304, ADR-239): an archived one leaves the list of conversations for the
 * archived ones, until restored. Its form closed, the focus goes back to
 * « Renommer ».
 */
export function ConversationHeader({
  conversation,
  onChanged,
}: {
  conversation: ConversationSummary;
  onChanged: () => Promise<void>;
}) {
  const [renaming, setRenaming] = useState(false);
  const [title, setTitle] = useState(conversation.title);
  const action = useAction();
  const renameButton = useRef<HTMLButtonElement>(null);
  const backToRename = useRef(false);

  useEffect(() => {
    if (renaming || !backToRename.current) return;
    backToRename.current = false;
    renameButton.current?.focus();
  }, [renaming]);

  async function change(body: ConversationChanges): Promise<boolean> {
    const done = await action.run(() => api.patch(`/conversations/${conversation.id}`, body));
    if (done === null) return false;
    await onChanged();
    return true;
  }

  function closeForm() {
    backToRename.current = true;
    setRenaming(false);
  }

  async function rename(event: FormEvent) {
    event.preventDefault();
    if (await change({ title } satisfies ConversationChanges)) closeForm();
  }

  const heading = (
    <h1 className={renaming ? 'sr-only' : 'min-w-0 flex-1 truncate text-sm font-semibold'}>
      {conversation.title}
    </h1>
  );

  if (renaming) {
    return (
      <div className="flex min-w-0 flex-1">
        {heading}
        <form onSubmit={rename} className="flex min-w-0 flex-1 flex-wrap items-center gap-2">
          <label htmlFor="conversation-title" className="sr-only">
            Titre de la conversation
          </label>
          <Input
            id="conversation-title"
            required
            maxLength={120}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            className="min-w-0 flex-1"
            autoFocus
          />
          <Button type="submit" loading={action.pending}>
            Enregistrer
          </Button>
          <Button type="button" variant="ghost" disabled={action.pending} onClick={closeForm}>
            Annuler
          </Button>
          {action.error && <ErrorNote message={action.error} />}
        </form>
      </div>
    );
  }

  const archived = conversation.archived;
  return (
    <div className="flex min-w-0 flex-1 flex-wrap items-center gap-2">
      {heading}
      <Button
        ref={renameButton}
        variant="ghost"
        className="px-2 py-1"
        disabled={action.pending}
        onClick={() => {
          setTitle(conversation.title);
          setRenaming(true);
        }}
      >
        <Pencil className="size-4" aria-hidden /> Renommer
      </Button>
      <Button
        variant="ghost"
        className="px-2 py-1"
        loading={action.pending}
        onClick={() => void change({ archived: !archived } satisfies ConversationChanges)}
      >
        {archived ? (
          <ArchiveRestore className="size-4" aria-hidden />
        ) : (
          <Archive className="size-4" aria-hidden />
        )}
        {archived ? 'Désarchiver' : 'Archiver'}
      </Button>
      {action.error && <ErrorNote message={action.error} />}
    </div>
  );
}

import { Paperclip, Send } from 'lucide-react';
import { useRef, useState } from 'react';
import type { ClipboardEvent, DragEvent, FormEvent, KeyboardEvent } from 'react';
import { Button, cx } from '@/components/ui';
import { AttachmentChips } from './attachment-chips';
import { ACCEPTED_FILES } from './attachment-files';
import type { useAttachments } from './use-attachments';

const MAX_ROWS = 6;

/**
 * Message input: Enter sends, Shift+Enter adds a line. Files are joined by
 * the paper clip, pasted or dropped (ADR-262); the message goes once they
 * are joined, with or without words. Disabled, nothing is sent, a
 * suggestion picked included (ADR-227).
 */
export function Composer({
  value,
  onChange,
  onSend,
  files,
  busy,
  sending,
  disabled,
}: {
  value: string;
  onChange: (value: string) => void;
  onSend: () => void;
  files: ReturnType<typeof useAttachments>;
  busy: boolean;
  sending: boolean;
  disabled: boolean;
}) {
  const picker = useRef<HTMLInputElement>(null);
  const [dragging, setDragging] = useState(false);
  const closed = busy || disabled;
  const ready =
    !closed && !files.joining && !files.refused && (!!value.trim() || files.joined.length > 0);

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (ready) onSend();
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      if (ready) onSend();
    }
  }

  /** A screenshot or a file pasted is joined; text is pasted as usual. */
  function onPaste(event: ClipboardEvent<HTMLTextAreaElement>) {
    const pasted = Array.from(event.clipboardData.files);
    if (pasted.length === 0 || closed) return;
    event.preventDefault();
    files.add(pasted);
  }

  function onDragOver(event: DragEvent) {
    if (closed || !event.dataTransfer.types.includes('Files')) return;
    event.preventDefault();
    setDragging(true);
  }

  function onDrop(event: DragEvent) {
    setDragging(false);
    if (closed) return;
    event.preventDefault();
    files.add(Array.from(event.dataTransfer.files));
  }

  return (
    <form
      onSubmit={onSubmit}
      onDragOver={onDragOver}
      onDragLeave={() => setDragging(false)}
      onDrop={onDrop}
      className={cx(
        'border-t border-line bg-surface px-4 py-3',
        dragging && 'outline-2 -outline-offset-4 outline-accent outline-dashed',
      )}
    >
      <AttachmentChips items={files.items} onRemove={files.remove} />
      <div className="mx-auto flex max-w-3xl items-end gap-2">
        <input
          ref={picker}
          type="file"
          multiple
          accept={ACCEPTED_FILES}
          aria-label="Fichiers à joindre"
          className="hidden"
          onChange={(e) => {
            files.add(Array.from(e.target.files ?? []));
            // The same file may be picked again once removed.
            e.target.value = '';
          }}
        />
        <Button
          type="button"
          variant="ghost"
          onClick={() => picker.current?.click()}
          disabled={closed}
          aria-label="Joindre un fichier ou une photo"
          title="Joindre un fichier ou une photo"
        >
          <Paperclip className="size-4" aria-hidden />
        </Button>
        <label htmlFor="composer" className="sr-only">
          Votre message
        </label>
        <textarea
          id="composer"
          rows={Math.min(MAX_ROWS, Math.max(1, value.split('\n').length))}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          onKeyDown={onKeyDown}
          onPaste={onPaste}
          placeholder={
            busy
              ? 'Traitement en cours…'
              : dragging
                ? 'Déposez vos fichiers ici'
                : 'Écrivez votre demande…'
          }
          disabled={closed}
          className="min-h-[2.75rem] flex-1 resize-none rounded-xl border border-line bg-bg px-3 py-2.5 text-[0.95rem] outline-none focus:border-accent disabled:opacity-60"
        />
        <Button type="submit" loading={sending} disabled={!ready} aria-label="Envoyer">
          <Send className="size-4" aria-hidden />
        </Button>
      </div>
    </form>
  );
}

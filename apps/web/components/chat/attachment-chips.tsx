import { FileText, Loader2, X } from 'lucide-react';
import type { Joining } from './use-attachments';

/** The files joined to the message being written, each removable (ADR-262). */
export function AttachmentChips({
  items,
  onRemove,
}: {
  items: Joining[];
  onRemove: (key: string) => void;
}) {
  if (items.length === 0) return null;
  return (
    <ul aria-label="Fichiers joints" className="mx-auto mb-2 flex max-w-3xl flex-wrap gap-2">
      {items.map((item) => (
        <li
          key={item.key}
          className={
            item.error
              ? 'flex max-w-full items-center gap-2 rounded-lg border border-danger/40 bg-surface-2 px-2 py-1.5 text-xs'
              : 'flex max-w-full items-center gap-2 rounded-lg border border-line bg-surface-2 px-2 py-1.5 text-xs'
          }
        >
          {item.preview ? (
            // The photo as it goes: a local object, never fetched.
            <img src={item.preview} alt="" className="size-8 rounded object-cover" />
          ) : (
            <FileText className="size-4 shrink-0 text-muted" aria-hidden />
          )}
          <span className="flex min-w-0 flex-col">
            <span className="truncate font-medium">{item.name}</span>
            {item.error ? (
              <span role="alert" className="text-danger">
                {item.error}
              </span>
            ) : (
              !item.attachment && (
                <span className="flex items-center gap-1 text-muted">
                  <Loader2 className="size-3 animate-spin" aria-hidden />
                  Envoi du fichier…
                </span>
              )
            )}
          </span>
          <button
            type="button"
            onClick={() => onRemove(item.key)}
            aria-label={`Retirer « ${item.name} »`}
            className="rounded p-0.5 text-muted hover:text-fg"
          >
            <X className="size-3.5" aria-hidden />
          </button>
        </li>
      ))}
    </ul>
  );
}

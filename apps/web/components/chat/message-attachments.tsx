import { FileText } from 'lucide-react';
import type { MessageAttachment } from '@/lib/api';
import { formatBytes } from '@/lib/format';
import { attachmentFileUrl, isImage } from './attachment-files';

/**
 * The files joined to a message (ADR-262): a photo shown, opened whole in a
 * new tab; a document named, saved when chosen. Only their author reads
 * them.
 */
export function MessageAttachments({ attachments }: { attachments: MessageAttachment[] }) {
  if (attachments.length === 0) return null;
  return (
    <ul aria-label="Fichiers joints" className="flex max-w-[85%] flex-wrap justify-end gap-2">
      {attachments.map((file) => (
        <li key={file.id}>
          {isImage(file.kind) ? (
            <a
              href={attachmentFileUrl(file.id)}
              target="_blank"
              rel="noopener"
              aria-label={`Ouvrir l’image « ${file.fileName} »`}
            >
              <img
                src={attachmentFileUrl(file.id)}
                alt={file.fileName}
                width={file.imageWidth ?? undefined}
                height={file.imageHeight ?? undefined}
                loading="lazy"
                className="max-h-48 w-auto max-w-full rounded-xl border border-line object-contain"
              />
            </a>
          ) : (
            <a
              href={attachmentFileUrl(file.id)}
              download
              aria-label={`Télécharger « ${file.fileName} »`}
              className="flex items-center gap-2 rounded-xl border border-line bg-surface px-3 py-2 text-xs hover:border-accent"
            >
              <FileText className="size-4 shrink-0 text-muted" aria-hidden />
              <span className="flex min-w-0 flex-col">
                <span className="truncate font-medium">{file.fileName}</span>
                <span className="text-muted">
                  {file.pageCount
                    ? `${file.pageCount} page${file.pageCount > 1 ? 's' : ''} · `
                    : ''}
                  {formatBytes(file.byteSize)}
                </span>
              </span>
            </a>
          )}
        </li>
      ))}
    </ul>
  );
}

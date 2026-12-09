'use client';

import { useCallback, useEffect, useRef, useState } from 'react';
import { api, ApiError, type AttachmentJoined, type MessageAttachment } from '@/lib/api';
import { MAX_FILES, prepared } from './attachment-files';

/** A file being joined to the message to come, joined, or refused. */
export type Joining = {
  key: string;
  name: string;
  /** Shown while it is joined: the photo as it goes. */
  preview: string | null;
  attachment: MessageAttachment | null;
  error: string | null;
};

let counter = 0;

/**
 * The files joined to the message being written (ADR-262): each prepared
 * and sent as it is picked, pasted or dropped, kept by the platform until
 * the message goes, withdrawn when removed. Those joined go with the
 * message, in their order; a refused one says why until it is removed.
 */
export function useAttachments() {
  const [items, setItems] = useState<Joining[]>([]);
  const previews = useRef(new Set<string>());
  /** Removed before the platform took them: withdrawn once it has. */
  const removed = useRef(new Set<string>());

  const update = useCallback(
    (key: string, change: Partial<Joining>) =>
      setItems((list) => list.map((item) => (item.key === key ? { ...item, ...change } : item))),
    [],
  );

  const add = useCallback(
    (files: File[]) => {
      const room = MAX_FILES - items.length;
      const taken = files.slice(0, Math.max(0, room));
      const refused: Joining[] = files.slice(taken.length).map((file) => ({
        key: `file-${++counter}`,
        name: file.name,
        preview: null,
        attachment: null,
        error: `Un message porte ${MAX_FILES} fichiers au plus.`,
      }));
      const joining = taken.map((file) => ({ key: `file-${++counter}`, file }));
      setItems((list) => [
        ...list,
        ...joining.map(({ key, file }) => ({
          key,
          name: file.name,
          preview: null,
          attachment: null,
          error: null,
        })),
        ...refused,
      ]);
      for (const { key, file } of joining) {
        void (async () => {
          const { name, blob } = await prepared(file);
          const preview = blob.type.startsWith('image/') ? URL.createObjectURL(blob) : null;
          if (preview) previews.current.add(preview);
          update(key, { name, preview });
          try {
            const joined = await api.upload<AttachmentJoined>(
              `/attachments?name=${encodeURIComponent(name)}`,
              blob,
            );
            if (removed.current.has(key)) {
              // Removed while it went: withdrawn now that it is kept.
              void api.delete(`/attachments/${joined.attachment.id}`).catch(() => undefined);
              return;
            }
            update(key, { attachment: joined.attachment });
          } catch (e) {
            update(key, {
              error: e instanceof ApiError ? e.message : 'Envoi du fichier impossible',
            });
          }
        })();
      }
    },
    [items.length, update],
  );

  /**
   * Removes a file; one joined is withdrawn from the platform, one still
   * going once it is kept. Unsent, it would go after a day anyway (ADR-262).
   */
  const remove = useCallback(
    (key: string) => {
      removed.current.add(key);
      const attachment = items.find((i) => i.key === key)?.attachment;
      if (attachment) {
        void api.delete(`/attachments/${attachment.id}`).catch(() => undefined);
      }
      setItems((list) => list.filter((i) => i.key !== key));
    },
    [items],
  );

  /** Forgets the files, sent with their message. */
  const clear = useCallback(() => setItems([]), []);

  // The previews go with the screen.
  useEffect(() => {
    const shown = previews.current;
    return () => {
      for (const url of shown) URL.revokeObjectURL(url);
      shown.clear();
    };
  }, []);

  const joined = items.flatMap((item) => (item.attachment ? [item.attachment] : []));
  return {
    items,
    joined,
    /** Some file is still being prepared or sent. */
    joining: items.some((item) => !item.attachment && !item.error),
    /** Some file was refused: removed before the message goes. */
    refused: items.some((item) => item.error !== null),
    add,
    remove,
    clear,
  };
}

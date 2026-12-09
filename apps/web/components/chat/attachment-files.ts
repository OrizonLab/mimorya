/**
 * Files joined to a message (ADR-262), as the browser prepares them: what
 * the file picker offers, and a photo made lighter before it goes. A photo
 * taken by a telephone weighs several megabytes and is far wider than the
 * model reads; it is redrawn at most `LONGEST_SIDE` pixels wide or high, as
 * a JPEG, which also turns a HEIC photo the browser can read into one the
 * platform takes. A GIF stays as it is (it may move), and so does any image
 * the browser cannot redraw: the platform says why it refuses one.
 */

/** What the file picker offers: the kinds the platform takes. */
export const ACCEPTED_FILES =
  '.pdf,.docx,.md,.markdown,.txt,.png,.jpg,.jpeg,.gif,.webp,.heic,.heif,image/*';

/** The files a message carries at most, as the platform bounds them. */
export const MAX_FILES = 5;

/** The longest side of a photo once redrawn: what the model reads at most. */
const LONGEST_SIDE = 1568;
/** An image lighter and narrower than this goes as it is. */
const LIGHT_ENOUGH = 1_500_000;
const JPEG_QUALITY = 0.85;

/** The file as it goes: its name, and its bytes. */
export type Prepared = { name: string; blob: Blob };

const REDRAWN = /\.(png|jpe?g|webp|heic|heif)$/i;

/** `file`, a photo made lighter when it is heavy or wide; otherwise as it is. */
export async function prepared(file: File): Promise<Prepared> {
  const kept = { name: file.name, blob: file as Blob };
  if (!REDRAWN.test(file.name)) return kept;
  const heic = /\.(heic|heif)$/i.test(file.name);
  try {
    const bitmap = await createImageBitmap(file);
    const longest = Math.max(bitmap.width, bitmap.height);
    if (!heic && longest <= LONGEST_SIDE && file.size <= LIGHT_ENOUGH) {
      bitmap.close();
      return kept;
    }
    const scale = Math.min(1, LONGEST_SIDE / longest);
    const width = Math.max(1, Math.round(bitmap.width * scale));
    const height = Math.max(1, Math.round(bitmap.height * scale));
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext('2d');
    if (!context) {
      bitmap.close();
      return kept;
    }
    // A JPEG has no transparency: what is transparent turns white, not black.
    context.fillStyle = '#ffffff';
    context.fillRect(0, 0, width, height);
    context.drawImage(bitmap, 0, 0, width, height);
    bitmap.close();
    const blob = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, 'image/jpeg', JPEG_QUALITY),
    );
    if (!blob) return kept;
    return { name: file.name.replace(REDRAWN, '.jpg'), blob };
  } catch {
    return kept;
  }
}

/** Whether a file of `kind` is an image, shown as one. */
export function isImage(kind: string): boolean {
  return kind === 'png' || kind === 'jpeg' || kind === 'gif' || kind === 'webp';
}

/** Where a joined file is read: shown in the page if an image, saved otherwise. */
export function attachmentFileUrl(id: string): string {
  return `/api/attachments/${id}/file`;
}

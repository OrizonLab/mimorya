// Files joined to a message (ADR-262): Lucas joins a wide photo and a note
// to his question. The browser redraws the photo narrower, as a JPEG, before
// it goes; both reach the model with his words, which says so in its answer
// (`e2e_server/attachments.rs`). They stay shown under his message once the
// page is reloaded, the photo at the width it went, the note downloaded as
// joined, and nobody else finds either. A file the platform refuses says
// why, and goes with no message. A screenshot pasted in the message and a
// note dropped on it are joined as picked ones are. A file removed while it
// goes is withdrawn once the platform kept it. The conversation is archived
// after each test, even when it fails.
import { Buffer } from 'node:buffer';
import type { Page } from '@playwright/test';
import type { AttachmentJoined, ConversationChanges } from '../lib/api/contract';
import { drop } from './support/drop';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };

/** The question and the answer the server's model plays (`e2e_server/attachments.rs`). */
const ASKED = 'Que montrent les fichiers joints ?';
const ANSWERED = 'Photos lues : 1 ; le relevé joint indique 0,4 bar.';
const NOTE_FILE = 'releve.md';
const NOTE_TEXT = '# Relevé du local technique\n\nPression de la chaudière : 0,4 bar\n';

/** The conversation the test made, archived after it. */
let made: { page: Page; id: string } | undefined;

test.afterEach(async () => {
  if (made) {
    await made.page.request.patch(`/api/conversations/${made.id}`, {
      headers: WRITE,
      data: { archived: true } satisfies ConversationChanges,
    });
  }
  made = undefined;
});

/** A PNG `width` by `height`, drawn by the browser of `page`. */
async function photo(page: Page, width: number, height: number): Promise<Buffer> {
  const encoded = await page.evaluate(
    ({ width, height }) => {
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      const context = canvas.getContext('2d');
      if (!context) throw new Error('no canvas');
      context.fillStyle = '#c03020';
      context.fillRect(0, 0, width, height);
      return canvas.toDataURL('image/png').split(',')[1] ?? '';
    },
    { width, height },
  );
  return Buffer.from(encoded, 'base64');
}

/** Pastes in `page`'s message the PNG `png`, as a screenshot is pasted. */
async function paste(page: Page, png: Buffer) {
  await page.getByLabel('Votre message').evaluate((area, encoded) => {
    const bytes = Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0));
    const clipboardData = new DataTransfer();
    clipboardData.items.add(new File([bytes], 'image.png', { type: 'image/png' }));
    area.dispatchEvent(
      new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }),
    );
  }, png.toString('base64'));
}

/** Sends `ASKED` with the files joined, once each went: the conversation made. */
async function ask(page: Page) {
  const joined = page.getByRole('list', { name: 'Fichiers joints' });
  await expect(joined.getByText('Envoi du fichier…')).toHaveCount(0);
  await page.getByLabel('Votre message').fill(ASKED);
  await page.getByRole('button', { name: 'Envoyer' }).click();
  await expect(page.getByText(ANSWERED)).toBeVisible({ timeout: 30_000 });
  await page.waitForURL(/\/chat\/[0-9a-f-]{36}$/);
  made = { page, id: new URL(page.url()).pathname.split('/').pop() ?? '' };
}

test('a photo and a note go with a message, and stay shown under it', async ({
  page,
  newContext,
}) => {
  await signIn(page, demo.lucas);
  const files = page.getByLabel('Fichiers à joindre');
  const joined = page.getByRole('list', { name: 'Fichiers joints' });

  // Refused for what it is: said, and never sent.
  await files.setInputFiles({
    name: 'schema.svg',
    mimeType: 'image/svg+xml',
    buffer: Buffer.from('<svg xmlns="http://www.w3.org/2000/svg"/>'),
  });
  await expect(joined.getByRole('alert')).toHaveText(
    'Ce type de fichier ne se joint pas : PDF, Word (.docx), Markdown, texte, ou image PNG, JPEG, GIF ou WebP.',
  );
  await joined.getByRole('button', { name: 'Retirer « schema.svg »' }).click();
  await expect(joined).toHaveCount(0);

  // A photo 2 000 pixels wide goes 1 568 wide, as a JPEG.
  await files.setInputFiles([
    { name: 'panne.png', mimeType: 'image/png', buffer: await photo(page, 2000, 1000) },
    { name: NOTE_FILE, mimeType: 'text/markdown', buffer: Buffer.from(NOTE_TEXT) },
  ]);
  await expect(joined.getByText('panne.jpg', { exact: true })).toBeVisible();
  await expect(joined.getByText(NOTE_FILE, { exact: true })).toBeVisible();
  await ask(page);

  // As the API keeps them, under the message.
  await page.reload();
  const sent = page.getByRole('list', { name: 'Fichiers joints' });
  const image = sent.getByRole('img', { name: 'panne.jpg' });
  await expect(image).toBeVisible();
  await expect
    .poll(() => image.evaluate((shown: HTMLImageElement) => shown.naturalWidth))
    .toBe(1568);
  const note = sent.getByRole('link', { name: `Télécharger « ${NOTE_FILE} »` });
  await expect(note).toContainText(`${Buffer.byteLength(NOTE_TEXT)} o`);
  const href = (await note.getAttribute('href')) ?? '';
  const file = await page.request.get(href);
  expect(file.status()).toBe(200);
  expect((await file.body()).toString()).toBe(NOTE_TEXT);
  await noError(page);

  // Nobody else finds them.
  const julien = await (await newContext()).newPage();
  await signIn(julien, demo.julien);
  expect((await julien.request.get(href)).status()).toBe(404);
  const imageHref = (await image.getAttribute('src')) ?? '';
  expect((await julien.request.get(imageHref)).status()).toBe(404);
});

test('a pasted screenshot and a dropped note are joined as picked ones are', async ({ page }) => {
  await signIn(page, demo.lucas);
  const message = page.getByLabel('Votre message');
  const joined = page.getByRole('list', { name: 'Fichiers joints' });

  // Pasted: joined, under its own name, the text of the field untouched.
  await paste(page, await photo(page, 320, 200));
  await expect(joined.getByText('image.png', { exact: true })).toBeVisible();
  await expect(message).toHaveValue('');

  // Dragged over, the field says where to drop; dropped, the note is joined.
  const transfer = await page.evaluateHandle(() => {
    const dragged = new DataTransfer();
    dragged.items.add(new File([''], 'vide.md', { type: 'text/markdown' }));
    return dragged;
  });
  await message.dispatchEvent('dragover', { dataTransfer: transfer });
  await expect(message).toHaveAttribute('placeholder', 'Déposez vos fichiers ici');
  await drop(message, NOTE_FILE, NOTE_TEXT);
  await expect(message).toHaveAttribute('placeholder', 'Écrivez votre demande…');
  await expect(joined.getByText(NOTE_FILE, { exact: true })).toBeVisible();
  await ask(page);

  // As the API keeps them, under the message.
  await page.reload();
  const kept = page.getByRole('list', { name: 'Fichiers joints' });
  await expect(kept.getByRole('img', { name: 'image.png' })).toBeVisible();
  await expect(kept.getByRole('link', { name: `Télécharger « ${NOTE_FILE} »` })).toBeVisible();
  await noError(page);
});

test('a file removed while it goes is withdrawn once the platform keeps it', async ({ page }) => {
  await signIn(page, demo.lucas);
  const joined = page.getByRole('list', { name: 'Fichiers joints' });
  // The file is held on its way until it was removed.
  let release = () => {};
  const released = new Promise<void>((resolve) => (release = resolve));
  await page.route(
    (url) => url.pathname === '/api/attachments' && url.searchParams.has('name'),
    async (route) => {
      await released;
      await route.continue();
    },
  );
  await page.getByLabel('Fichiers à joindre').setInputFiles({
    name: 'brouillon.md',
    mimeType: 'text/markdown',
    buffer: Buffer.from('# Brouillon\n'),
  });
  await expect(joined.getByText('Envoi du fichier…')).toBeVisible();
  await joined.getByRole('button', { name: 'Retirer « brouillon.md »' }).click();
  await expect(joined).toHaveCount(0);

  // Kept by the platform once it arrives, then withdrawn at once.
  const kept = page.waitForResponse(
    (response) =>
      response.request().method() === 'POST' &&
      new URL(response.url()).pathname === '/api/attachments',
  );
  const withdrawn = page.waitForRequest((request) => request.method() === 'DELETE');
  release();
  const id = ((await (await kept).json()) as AttachmentJoined).attachment.id;
  expect(new URL((await withdrawn).url()).pathname).toBe(`/api/attachments/${id}`);
  await expect
    .poll(async () => (await page.request.get(`/api/attachments/${id}/file`)).status())
    .toBe(404);
  await noError(page);
});

// Files joined to a message (ADR-262): Lucas joins a wide photo and a note
// to his question. The browser redraws the photo narrower, as a JPEG, before
// it goes; both reach the model with his words, which says so in its answer
// (`e2e_server/attachments.rs`). They stay shown under his message once the
// page is reloaded, the photo at the width it went, the note downloaded as
// joined, and nobody else finds either. A file the platform refuses says
// why, and goes with no message. The conversation is archived after the
// test, even when it fails.
import { Buffer } from 'node:buffer';
import type { Page } from '@playwright/test';
import type { ConversationChanges } from '../lib/api/contract';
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
  await expect(joined.getByText('Envoi du fichier…')).toHaveCount(0);
  await page.getByLabel('Votre message').fill(ASKED);
  await page.getByRole('button', { name: 'Envoyer' }).click();
  await expect(page.getByText(ANSWERED)).toBeVisible({ timeout: 30_000 });
  await page.waitForURL(/\/chat\/[0-9a-f-]{36}$/);
  made = { page, id: new URL(page.url()).pathname.split('/').pop() ?? '' };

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

// A conversation renamed and archived by its owner (issue #304): its new
// title kept by the API, archived it leaves the list for the archived
// ones and takes no message, restored it comes back. The conversation the
// test makes is left archived, out of the way of the next tests.
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };

let made: string | null = null;

test.afterEach(async ({ page }) => {
  if (!made) return;
  await page.request.patch(`/api/conversations/${made}`, {
    headers: WRITE,
    data: { archived: true },
  });
  made = null;
});

test('a conversation is renamed, archived and restored', async ({ page }) => {
  await signIn(page, demo.marc);
  const created = await page.request.post('/api/conversations', {
    headers: WRITE,
    data: { title: 'Essai à renommer' },
  });
  expect(created.status()).toBe(201);
  made = ((await created.json()) as { conversation: { id: string } }).conversation.id;
  await page.goto(`/chat/${made}`);

  const list = page.locator('aside');
  const title = (name: string) => page.getByRole('heading', { level: 1, name });
  await expect(title('Essai à renommer')).toBeVisible();
  await page.getByRole('button', { name: 'Renommer' }).click();
  await page.getByLabel('Titre de la conversation').fill('Essai renommé');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(title('Essai renommé')).toBeVisible();
  await page.reload();
  await expect(title('Essai renommé')).toBeVisible();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toBeVisible();

  // Archived: out of the list, no message written in it.
  await page.getByRole('button', { name: 'Archiver' }).click();
  await expect(
    page.getByRole('note').filter({ hasText: 'Cette conversation est archivée' }),
  ).toBeVisible();
  await expect(page.getByLabel('Votre message')).toBeDisabled();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toHaveCount(0);
  await list.getByRole('button', { name: 'Conversations archivées' }).click();
  await expect(list.getByText('Conversations archivées', { exact: true })).toBeVisible();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toBeVisible();

  // Restored: back among the conversations, open to messages again.
  await page.getByRole('button', { name: 'Désarchiver' }).click();
  await expect(
    page.getByRole('note').filter({ hasText: 'Cette conversation est archivée' }),
  ).toHaveCount(0);
  await expect(page.getByLabel('Votre message')).toBeEnabled();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toHaveCount(0);
  await list.getByRole('button', { name: 'Retour aux conversations' }).click();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Archiver' })).toBeVisible();
  await noError(page);
});

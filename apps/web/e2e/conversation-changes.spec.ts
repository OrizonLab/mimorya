// A conversation renamed and archived by its owner (issue #304, ADR-239):
// its new title kept by the API, archived it leaves the list for the
// archived ones and takes no message, restored it comes back; a validation
// it waits for stays shown and decidable all along. The conversations the
// tests make are left archived, out of the way of the next tests, and a
// validation they leave waiting is refused, even when a test fails; the
// others Marc has, such as his interrupted run's, are left to their tests.
import { refuseWaitingIn } from './support/approvals';
import { demo, expect, noError, signIn, test } from './support/fixtures';
import { REFERENCE_REQUEST } from './support/scenario';

const WRITE = { 'X-Mimorya-Request': '1' };

let made: string | null = null;

test.afterEach(async ({ page }) => {
  if (!made) return;
  await refuseWaitingIn(page, made);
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
  await list.getByRole('button', { name: 'Voir les archivées' }).click();
  await expect(list.getByText('Conversations archivées', { exact: true })).toBeVisible();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toBeVisible();

  // Restored: back among the conversations, open to messages again.
  await page.getByRole('button', { name: 'Désarchiver' }).click();
  await expect(
    page.getByRole('note').filter({ hasText: 'Cette conversation est archivée' }),
  ).toHaveCount(0);
  await expect(page.getByLabel('Votre message')).toBeEnabled();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toHaveCount(0);
  await list.getByRole('button', { name: 'Revenir aux conversations' }).click();
  await expect(list.getByRole('link', { name: 'Essai renommé' })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Archiver' })).toBeVisible();
  await noError(page);
});

test('a validation waiting stays shown while its conversation changes', async ({ page }) => {
  await signIn(page, demo.marc);
  await page.getByLabel('Votre message').fill(REFERENCE_REQUEST);
  await page.getByRole('button', { name: 'Envoyer' }).click();
  await page.waitForURL(/\/chat\/[0-9a-f-]{36}$/);
  made = page.url().split('/').pop() ?? null;
  const card = page.getByText('Validation requise');
  await expect(card).toBeVisible({ timeout: 30_000 });

  // Renamed, archived, restored: the card and its choice stay.
  await page.getByRole('button', { name: 'Renommer' }).click();
  await page.getByLabel('Titre de la conversation').fill('Planning en attente');
  await page.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Planning en attente' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Renommer' })).toBeFocused();
  await expect(card).toBeVisible();
  await page.getByRole('button', { name: 'Archiver' }).click();
  await expect(page.getByRole('button', { name: 'Désarchiver' })).toBeVisible();
  await expect(card).toBeVisible();
  await expect(page.getByRole('button', { name: 'Refuser' })).toBeEnabled();
  await page.getByRole('button', { name: 'Désarchiver' }).click();
  await expect(page.getByRole('button', { name: 'Archiver' })).toBeVisible();

  await page.getByRole('button', { name: 'Refuser' }).click();
  await expect(
    page.getByText('Le planning est inchangé : la validation a été refusée.'),
  ).toBeVisible({ timeout: 30_000 });
  await noError(page);
});

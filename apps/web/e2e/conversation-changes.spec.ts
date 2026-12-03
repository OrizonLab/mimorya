// A conversation renamed and archived by its owner (issue #304, ADR-239):
// its new title kept by the API, archived it leaves the list for the
// archived ones and takes no message, restored it comes back; the archived
// stay listed from one opened to the next; a validation it waits for stays
// shown and decidable all along. The conversations the
// tests make are left archived, out of the way of the next tests, and a
// validation they leave waiting is refused, even when a test fails; the
// others Marc has, such as his interrupted run's, are left to their tests.
import type { Page } from '@playwright/test';
import type {
  ConversationChanges,
  ConversationCreated,
  NewConversation,
} from '../lib/api/contract';
import { refuseWaitingIn } from './support/approvals';
import { demo, expect, noError, signIn, test } from './support/fixtures';
import { REFERENCE_REQUEST } from './support/scenario';

const WRITE = { 'X-Mimorya-Request': '1' };

/** The conversations the test made, archived after it. */
let made: string[] = [];

test.afterEach(async ({ page }) => {
  for (const id of made) {
    await refuseWaitingIn(page, id);
    await page.request.patch(`/api/conversations/${id}`, {
      headers: WRITE,
      data: { archived: true },
    });
  }
  made = [];
});

/** A conversation of the signed-in user, named `title`, archived after the test. */
async function conversation(page: Page, title: string): Promise<string> {
  const created = await page.request.post('/api/conversations', {
    headers: WRITE,
    data: { title } satisfies NewConversation,
  });
  expect(created.status()).toBe(201);
  const id = ((await created.json()) as ConversationCreated).conversation.id;
  made.push(id);
  return id;
}

test('a conversation is renamed, archived and restored', async ({ page }) => {
  await signIn(page, demo.marc);
  const id = await conversation(page, 'Essai à renommer');
  const other = await conversation(page, 'Autre archivée');
  const archived = await page.request.patch(`/api/conversations/${other}`, {
    headers: WRITE,
    data: { archived: true } satisfies ConversationChanges,
  });
  expect(archived.status()).toBe(200);
  await page.goto(`/chat/${id}`);

  const list = page.getByRole('complementary', { name: 'Liste des conversations' });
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

  // Another archived one opened: the archived stay listed, it is marked.
  await list.getByRole('link', { name: 'Autre archivée' }).click();
  await expect(title('Autre archivée')).toBeVisible();
  await expect(list.getByText('Conversations archivées', { exact: true })).toBeVisible();
  await expect(list.getByRole('link', { name: 'Autre archivée' })).toHaveAttribute(
    'aria-current',
    'page',
  );
  await page.reload();
  await expect(list.getByText('Conversations archivées', { exact: true })).toBeVisible();
  await list.getByRole('link', { name: 'Essai renommé' }).click();
  await expect(title('Essai renommé')).toBeVisible();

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
  await expect(list.getByText('Conversations archivées', { exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Archiver' })).toBeVisible();
  await noError(page);
});

test('a validation waiting stays shown while its conversation changes', async ({ page }) => {
  await signIn(page, demo.marc);
  // Made first, so that a failure before the run waits is cleaned up too.
  await page.goto(`/chat/${await conversation(page, 'Planning à valider')}`);
  await page.getByLabel('Votre message').fill(REFERENCE_REQUEST);
  await page.getByRole('button', { name: 'Envoyer' }).click();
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

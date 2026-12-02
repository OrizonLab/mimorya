// The conversations' welcome (ADR-227). Whether the company has a model is
// read again at the next screen: one set meanwhile, by an administrator in
// another tab, opens the conversations without a reload. Without one, a
// suggestion picked fills the message but nothing can be sent. A reading
// that fails keeps the profile shown; one that finds the session ended
// leads to the sign-in page. A company other than the demo one is
// suggested requests that name none of the demo's data. Each test changes
// only what the browser is shown of the API's /auth/me, nothing the API
// keeps.
import type { Page } from '@playwright/test';
import type { Me } from '../lib/api/contract';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const DISABLED = 'Aucun modèle d’IA n’est disponible pour votre entreprise';

/** /auth/me as the API answers it, changed by `change` while `changing()` says so. */
async function showMe(page: Page, change: (me: Me) => Me, changing: () => boolean) {
  await page.route('**/api/auth/me', async (route) => {
    const response = await route.fetch();
    const me = (await response.json()) as Me;
    await route.fulfill({ response, json: changing() ? change(me) : me });
  });
}

test('a model set meanwhile opens the conversations at the next screen', async ({ page }) => {
  await signIn(page, demo.marc);
  let modelless = true;
  await showMe(
    page,
    (me) => ({ ...me, assistant: { ...me.assistant, available: false } }),
    () => modelless,
  );
  await page.reload();
  const message = page.getByLabel('Votre message');
  await expect(page.getByText(DISABLED)).toBeVisible();
  await expect(message).toBeDisabled();
  // A suggestion picked fills the message, which cannot be sent.
  await page.getByRole('button', { name: /^Retiens que je préfère/ }).click();
  await expect(message).toHaveValue(/^Retiens que je préfère/);
  await expect(page.getByRole('button', { name: 'Envoyer' })).toBeDisabled();

  // The model set, the next screen reads it, then the conversations open.
  modelless = false;
  await twoScreens(page);
  await expect(message).toBeEnabled();
  await expect(page.getByText(DISABLED)).toHaveCount(0);
  await message.fill('Bonjour');
  await expect(page.getByRole('button', { name: 'Envoyer' })).toBeEnabled();
  await noError(page);
});

test('a company other than the demo one is suggested requests of its own', async ({ page }) => {
  await signIn(page, demo.marc);
  // The demo company is suggested requests on its fictional interventions.
  await expect(page.getByRole('button', { name: /interventions de cette semaine/ })).toBeVisible();

  await showMe(
    page,
    (me) => ({ ...me, tenant: { ...me.tenant, demo: false } }),
    () => true,
  );
  await page.reload();
  await expect(page.getByRole('button', { name: /^Aide-moi à rédiger un e-mail/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Retiens que je préfère/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /interventions/ })).toHaveCount(0);
  await noError(page);
});

/** From the conversations to the memory, then back: two later readings. */
async function twoScreens(page: Page) {
  await page.getByRole('link', { name: 'Mémoire' }).click();
  await page.waitForURL('**/memory');
  await page.getByRole('link', { name: 'Conversations' }).click();
  await page.waitForURL('**/chat');
}

test('a profile that cannot be read again keeps the screen as it was', async ({ page }) => {
  await signIn(page, demo.marc);
  await page.route('**/api/auth/me', (route) =>
    route.fulfill({
      status: 503,
      json: { error: { code: 'unavailable', message: 'Service indisponible' } },
    }),
  );
  // Each screen's reading answered, the screen is still the one read first.
  const refused = () =>
    page.waitForResponse((r) => r.url().endsWith('/api/auth/me') && r.status() === 503);
  const memory = refused();
  await page.getByRole('link', { name: 'Mémoire' }).click();
  await page.waitForURL('**/memory');
  await memory;
  const chat = refused();
  await page.getByRole('link', { name: 'Conversations' }).click();
  await page.waitForURL('**/chat');
  await chat;
  await expect(page.getByRole('heading', { name: /^Bonjour Marc/ })).toBeVisible();
  await expect(page.getByLabel('Votre message')).toBeEnabled();
  await noError(page);
});

test('a session found ended at the next screen leads to the sign-in page', async ({ page }) => {
  await signIn(page, demo.marc);
  await page.route('**/api/auth/me', (route) =>
    route.fulfill({
      status: 401,
      json: { error: { code: 'unauthenticated', message: 'Session expirée' } },
    }),
  );
  await page.getByRole('link', { name: 'Mémoire' }).click();
  await page.waitForURL('**/login');
});

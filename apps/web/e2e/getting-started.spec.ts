// The administration's « Mise en route » (ADR-237). Paul, the demo company's
// only administrator of the whole company, reads its six steps as the API
// says them, the second administrator still to name; its link opens the
// « Utilisateurs » tab, as an address opens the tab it names. Hidden, it
// stays hidden after a reload, as the API recorded it, until shown again
// from the header; whatever happens, it is shown again afterwards. A
// reading that fails is said, the steps read before kept; a refusal leaves
// the panel out, saying nothing, and, hidden, offers no way to show it,
// where another failure does. Marc, who takes no step, sees none of it.
// Without a model, the welcome leads whoever may set one to its tab, the
// profile changed only as the browser is shown it.
import type { Page } from '@playwright/test';
import type { GettingStarted, InterfaceChange, Me } from '../lib/api/contract';
import { administrationView } from './support/admin';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
const STEPS = ['model', 'organization', 'accounts', 'secondAdministrator', 'skills', 'connectors'];

/** The company without a model, as `page` is shown its profile. */
async function modelless(page: Page) {
  await page.route('**/api/auth/me', async (route) => {
    const response = await route.fetch();
    const me = (await response.json()) as Me;
    await route.fulfill({
      response,
      json: { ...me, assistant: { ...me.assistant, available: false } },
    });
  });
}

async function hideGettingStarted(page: Page, hidden: boolean) {
  const chosen = await page.request.put('/api/account/interface', {
    headers: WRITE,
    data: { gettingStartedHidden: hidden } satisfies InterfaceChange,
  });
  expect(chosen.status()).toBe(200);
}

test.afterEach(async ({ page }) => {
  // 401: the test never signed in, so changed nothing.
  if ((await page.request.get('/api/auth/me')).status() === 401) return;
  await hideGettingStarted(page, false);
});

test('the getting started leads to its steps’ tabs, hidden then shown again', async ({ page }) => {
  await signIn(page, demo.paul);
  await administrationView(page, false);
  await hideGettingStarted(page, false);
  await page.goto('/admin');
  const start = page.getByRole('region', { name: 'Mise en route' });
  const read = await page.request.get('/api/admin/getting-started');
  const { steps } = (await read.json()) as GettingStarted;
  expect(steps.map((s) => s.step)).toEqual(STEPS);
  // Paul administers the whole company alone.
  expect(steps.find((s) => s.step === 'secondAdministrator')?.done).toBe(false);
  const done = steps.filter((s) => s.done).length;
  await expect(start.getByRole('progressbar', { name: 'Étapes faites' })).toHaveAttribute(
    'aria-valuenow',
    String(done),
  );
  await expect(start.getByRole('listitem')).toHaveCount(STEPS.length);
  await expect(start.getByText(`sur ${STEPS.length}.`)).toBeVisible();
  // Each step not done leads to its tab; one done says so.
  await expect(start.getByRole('button', { name: /^Ouvrir/ })).toHaveCount(STEPS.length - done);
  await expect(start.getByText(': fait')).toHaveCount(done);

  const second = start.getByRole('listitem').filter({ hasText: 'Nommer un second administrateur' });
  await second.getByRole('button', { name: 'Ouvrir « Utilisateurs »' }).click();
  const users = page.getByRole('tab', { name: 'Utilisateurs' });
  await expect(users).toHaveAttribute('aria-selected', 'true');
  await expect(users).toBeFocused();

  // Hidden, as the API recorded it, after a reload too.
  await start.getByRole('button', { name: 'Masquer la mise en route' }).click();
  await expect(start).toHaveCount(0);
  const me = (await (await page.request.get('/api/auth/me')).json()) as Me;
  expect(me.gettingStartedHidden).toBe(true);
  await page.reload();
  const show = page.getByRole('button', { name: 'Afficher la mise en route' });
  await expect(show).toBeVisible();
  await expect(start).toHaveCount(0);

  await show.click();
  await expect(start).toBeVisible();
  await expect(show).toHaveCount(0);
  await page.reload();
  await expect(start).toBeVisible();
  await noError(page);
});

test('a reading that fails is said, a refusal leaves the getting started out', async ({ page }) => {
  await signIn(page, demo.paul);
  await administrationView(page, false);
  await hideGettingStarted(page, false);
  await page.goto('/admin');
  const start = page.getByRole('region', { name: 'Mise en route' });
  await expect(start).toBeVisible();
  const failure = page.getByRole('alert').filter({ hasText: 'Service indisponible' });

  // The API unavailable: said, the steps read before kept.
  let answer = 503;
  await page.route('**/api/admin/getting-started', (route) =>
    route.fulfill({
      status: answer,
      json: { error: { code: 'unavailable', message: 'Service indisponible' } },
    }),
  );
  await page.getByRole('tab', { name: 'Utilisateurs' }).click();
  await expect(failure).toBeVisible();
  await expect(start).toBeVisible();

  // Refused: left out, and the former failure no longer said.
  answer = 403;
  await page.getByRole('tab', { name: 'Organisation' }).click();
  await expect(start).toHaveCount(0);
  await expect(failure).toHaveCount(0);

  // Read again: shown again.
  await page.unroute('**/api/admin/getting-started');
  await page.getByRole('tab', { name: 'Utilisateurs' }).click();
  await expect(start).toBeVisible();
  await noError(page);
});

test('hidden, a getting started that cannot be read may still be shown', async ({ page }) => {
  await signIn(page, demo.paul);
  await administrationView(page, false);
  await hideGettingStarted(page, true);
  const start = page.getByRole('region', { name: 'Mise en route' });
  const show = page.getByRole('button', { name: 'Afficher la mise en route' });
  let answer = 503;
  await page.route('**/api/admin/getting-started', (route) =>
    route.fulfill({
      status: answer,
      json: { error: { code: 'unavailable', message: 'Service indisponible' } },
    }),
  );

  // Refused: neither the panel nor a way to show it.
  answer = 403;
  await page.goto('/admin');
  await expect(page.getByRole('tab', { name: 'Organisation' })).toBeVisible();
  await expect(start).toHaveCount(0);
  await expect(show).toHaveCount(0);

  // Unavailable: hidden, it is not said, but it may be shown again, which
  // reads it anew.
  answer = 503;
  await page.reload();
  await expect(show).toBeVisible();
  await expect(start).toHaveCount(0);
  await page.unroute('**/api/admin/getting-started');
  await show.click();
  await expect(start).toBeVisible();
  await expect(show).toHaveCount(0);
  await noError(page);
});

test('an address names the tab the administration opens', async ({ page }) => {
  await signIn(page, demo.paul);
  await administrationView(page, false);
  // A tab of the advanced view, shown beside the simple ones and chosen.
  await page.goto('/admin?tab=roles');
  const roles = page.getByRole('tab', { name: 'Rôles' });
  await expect(roles).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('tab', { name: 'Politiques d’accès' })).toHaveCount(0);
  // A name that is none of them: the first tab, as without one.
  await page.goto('/admin?tab=inconnu');
  await expect(page.getByRole('tab', { name: 'Organisation' })).toHaveAttribute(
    'aria-selected',
    'true',
  );
  await expect(roles).toHaveCount(0);
  await noError(page);
});

test('whoever takes no step sees no getting started', async ({ page }) => {
  await signIn(page, demo.marc);
  await page.goto('/admin');
  await expect(page.getByRole('tab', { name: 'Organisation' })).toBeVisible();
  await expect(page.getByText('Chargement…')).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Mise en route' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Afficher la mise en route' })).toHaveCount(0);
  await noError(page);
});

test('without a model, the welcome leads whoever may set one to its tab', async ({
  page,
  newContext,
}) => {
  await modelless(page);
  await signIn(page, demo.paul);
  const choose = page.getByRole('link', { name: 'Choisir le modèle d’IA' });
  await choose.click();
  await page.waitForURL('**/admin?tab=llm');
  await expect(page.getByRole('tab', { name: 'Modèle d’IA' })).toHaveAttribute(
    'aria-selected',
    'true',
  );

  // Marc may not set it: told to ask, not led.
  const marc = await (await newContext()).newPage();
  await modelless(marc);
  await signIn(marc, demo.marc);
  await expect(marc.getByText('Aucun modèle d’IA n’est disponible')).toBeVisible();
  await expect(marc.getByRole('link', { name: 'Choisir le modèle d’IA' })).toHaveCount(0);
  // Marc's page shows the model's absence as an error, as it should.
  await noError(page);
});

// The administration's two views (ADR-231). Paul opens the simple one, its
// six tabs; the advanced one, kept for his account after a reload, shows
// every tab. A shortening of the retention that waits is said in the simple
// view, and its alert opens « Conservation des données », the focus on its
// tab. An authorisation Claire proposes is said to Paul likewise; Claire, who
// administers only the policies, sees her tabs directly, as does a data
// protection officer: neither administers anything of the simple view (the
// directory every collaborator reads aside). Who manages the accounts does,
// and chooses. On a phone, nothing is wider than the screen. Whatever
// happens, the durations are back to the platform's values, not their origin
// (the conversations' stays the company's choice, ADR-196), no proposal
// waits, Paul is in the simple view, and the account and role a test made
// are gone.
import type { Page } from '@playwright/test';
import type {
  Created,
  Me,
  NewPolicyProposal,
  RetentionUpdate,
  RetentionView,
} from '../lib/api/contract';
import {
  activate,
  grantCompanyWide,
  makeAccount,
  makeRole,
  retire,
  type MadeAccounts,
} from './support/accounts';
import { administrationView } from './support/admin';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
const SIMPLE = [
  'Organisation',
  'Utilisateurs',
  'Modèle d’IA',
  'Connecteurs',
  'Compétences',
  'Consommation',
];
const ADVANCED = 'Afficher l’administration avancée';
const BACK = 'Revenir à l’administration simple';

/** What the tests made or changed, for their cleanup. */
const made: MadeAccounts & { paul?: Page; shortened?: boolean; proposal?: string } = {
  roles: [],
};

test.afterEach(async () => {
  const paul = made.paul;
  if (!paul) return;
  made.paul = undefined;
  try {
    // Back to the platform's 24 months, chosen by the company from then
    // on: no route forgets its choice (retention.spec.ts reads only the
    // fields it changes).
    if (made.shortened) await durations(paul, 24);
    made.shortened = false;
    if (made.proposal) {
      const refused = await paul.request.post(
        `/api/admin/policy-proposals/${made.proposal}/rejection`,
        { headers: WRITE },
      );
      expect.soft(refused.status()).toBe(200);
    }
    made.proposal = undefined;
    await administrationView(paul, false);
  } finally {
    await retire(paul, made);
  }
});

/** Sets the conversations' retention to `months`, the others the platform's. */
async function durations(page: Page, months: number) {
  const read = (await (await page.request.get('/api/admin/retention')).json()) as RetentionView;
  const set = await page.request.put('/api/admin/retention', {
    headers: WRITE,
    data: {
      conversationMonths: months,
      episodeMonths: 12,
      departedDays: 30,
      replaces: read.version,
    } satisfies RetentionUpdate,
  });
  expect(set.status()).toBe(200);
}

function tabs(page: Page) {
  return page.getByRole('tablist').getByRole('tab');
}

async function openAdministration(page: Page) {
  await page.goto('/admin');
  await expect(page.getByText('Chargement…')).toHaveCount(0);
}

test('the simple view, the advanced one kept, and an alert leading to its tab', async ({
  page,
}) => {
  await signIn(page, demo.paul);
  made.paul = page;
  await administrationView(page, false);
  await openAdministration(page);
  await expect(tabs(page)).toHaveText(SIMPLE);
  await expect(page.getByRole('region', { name: 'Points à traiter' })).toHaveCount(0);

  // The advanced view, as his account records it.
  await page.getByRole('button', { name: ADVANCED }).click();
  await expect(page.getByRole('tab', { name: 'Rôles' })).toBeVisible();
  const me = (await (await page.request.get('/api/auth/me')).json()) as Me;
  expect(me.advancedAdministration).toBe(true);
  await page.reload();
  await expect(page.getByRole('tab', { name: 'Journal d’audit' })).toBeVisible();
  await page.getByRole('button', { name: BACK }).click();
  await expect(tabs(page)).toHaveText(SIMPLE);

  // A shortening waits: the simple view says it, and leads to it.
  made.shortened = true;
  await durations(page, 6);
  await openAdministration(page);
  const alerts = page.getByRole('region', { name: 'Points à traiter' });
  await expect(alerts).toContainText('Conservation des données : Une durée raccourcie');
  await alerts.getByRole('button', { name: 'Ouvrir « Conservation des données »' }).press('Enter');
  const retention = page.getByRole('tab', { name: 'Conservation des données' });
  await expect(retention).toHaveAttribute('aria-selected', 'true');
  await expect(retention).toBeFocused();
  await expect(page.getByRole('tab', { name: 'Rôles' })).toHaveCount(0);
  await noError(page);
});

test('an authorisation another administrator proposes is said in the simple view', async ({
  page,
  newContext,
}) => {
  await signIn(page, demo.paul);
  made.paul = page;
  await administrationView(page, false);
  const stamp = Date.now();
  const role = await makeRole(page, made, {
    name: `Politiques ${stamp} (e2e vues)`,
    description: 'Rôle du test des vues de l’administration',
    permissions: ['policy:manage'],
  });
  const email = `claire.vues.${stamp}@neo-maintenance.example`;
  const account = await makeAccount(page, made, { email, displayName: 'Claire Dumas' });
  await grantCompanyWide(page, account, role);
  const claire = await (await newContext()).newPage();
  await activate(claire, email, 'phrase-de-passe-vues-e2e');

  // Claire, who administers only the policies, sees her tabs directly.
  await openAdministration(claire);
  await expect(claire.getByRole('tab', { name: 'Politiques d’accès' })).toBeVisible();
  await expect(claire.getByRole('button', { name: ADVANCED })).toHaveCount(0);
  const description = `Interventions closes ${stamp} (e2e vues)`;
  const proposed = await claire.request.post('/api/admin/policy-proposals', {
    headers: WRITE,
    data: {
      description,
      permissions: ['intervention:read'],
      condition: {
        op: 'eq',
        left: { attr: 'resource.attributes.status' },
        right: { value: 'closed' },
      },
    } satisfies NewPolicyProposal,
  });
  expect(proposed.status()).toBe(201);
  made.proposal = ((await proposed.json()) as Created).id;

  // Paul, in the simple view, is told and led to the tab.
  await openAdministration(page);
  const alerts = page.getByRole('region', { name: 'Points à traiter' });
  // One proposal, or more if another test left some: the sentence agrees.
  await expect(alerts).toContainText(
    /Politiques d’accès : (Une autorisation proposée attend|\d+ autorisations proposées attendent) votre décision\./,
  );
  await alerts.getByRole('button', { name: 'Ouvrir « Politiques d’accès »' }).click();
  const policies = page.getByRole('tab', { name: 'Politiques d’accès' });
  await expect(policies).toHaveAttribute('aria-selected', 'true');
  await expect(policies).toBeFocused();
  // The proposal is there for him to decide.
  await expect(page.getByRole('button', { name: `Approuver « ${description} »` })).toBeVisible();
  await noError(page);
  await noError(claire);
});

test('who manages the accounts chooses the view, without any other simple tab', async ({
  page,
  newContext,
}) => {
  await signIn(page, demo.paul);
  made.paul = page;
  const stamp = Date.now();
  const role = await makeRole(page, made, {
    name: `Comptes et rôles ${stamp} (e2e vues)`,
    description: 'Rôle du test des vues de l’administration',
    permissions: ['user:manage', 'role:manage'],
  });
  const email = `comptes.vues.${stamp}@neo-maintenance.example`;
  const account = await makeAccount(page, made, { email, displayName: 'Hélène Roux' });
  await grantCompanyWide(page, account, role);
  const helene = await (await newContext()).newPage();
  await activate(helene, email, 'phrase-de-passe-vues-e2e');
  await openAdministration(helene);
  // Her new account opens on the simple view: the directory, managed.
  await expect(tabs(helene)).toHaveText(['Organisation', 'Utilisateurs']);
  await helene.getByRole('button', { name: ADVANCED }).click();
  await expect(tabs(helene)).toHaveText(['Organisation', 'Utilisateurs', 'Rôles']);
  await noError(helene);
});

test('a data protection officer sees their tab directly', async ({ page, newContext }) => {
  await signIn(page, demo.paul);
  made.paul = page;
  const stamp = Date.now();
  const officer = await makeRole(page, made, {
    name: `Délégué ${stamp} (e2e)`,
    description: 'Rôle du test des vues de l’administration',
    permissions: ['compliance:read'],
  });
  const email = `delegue.vues.${stamp}@neo-maintenance.example`;
  const account = await makeAccount(page, made, { email, displayName: 'Lina Perret' });
  await grantCompanyWide(page, account, officer);
  const lina = await (await newContext()).newPage();
  await activate(lina, email, 'phrase-de-passe-vues-e2e');
  await openAdministration(lina);
  // The directory every collaborator reads, and the register, side by side.
  await expect(tabs(lina)).toHaveText(['Organisation', 'Utilisateurs', 'Registre des traitements']);
  await expect(lina.getByRole('button', { name: ADVANCED })).toHaveCount(0);
  await noError(lina);
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 375, height: 740 } });

  test('the simple view fits the screen', async ({ page }) => {
    await signIn(page, demo.paul);
    made.paul = page;
    await administrationView(page, false);
    await openAdministration(page);
    await expect(page.getByRole('button', { name: ADVANCED })).toBeVisible();
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(375);
    await noError(page);
  });
});

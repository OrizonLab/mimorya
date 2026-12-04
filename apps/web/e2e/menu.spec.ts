// The menu (ADR-229): eight entries for an administrator, the automations
// gathered under one with its tabs, what the assistant did under
// « Historique », what it brought the company under « Bilan » (ADR-246). The former
// addresses of the screens it moved, kept in e-mails already sent, reach
// them; the triggers' tab is shown to who holds their right only, and its
// screen says why to anyone else; on a phone, the tabs scroll sideways and
// are reached from the menu's drawer.
import type { Page } from '@playwright/test';
import type { InboundHookList, NewInboundHook, RunList } from '../lib/api/contract';
import {
  activate,
  grantCompanyWide,
  makeAccount,
  makeRole,
  retire,
  revokeAssignments,
  type MadeAccounts,
} from './support/accounts';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };

/** What the test of a right lost made, for its cleanup. */
const made: MadeAccounts & { paul?: Page } = { roles: [] };

test.afterEach(async () => {
  const paul = made.paul;
  if (!paul) return;
  made.paul = undefined;
  await retire(paul, made);
});

const MENU = [
  'Conversations',
  // Followed by the number of actions waiting, if any.
  /^Validations\s*\d*$/,
  'Automatisations',
  'Historique',
  'Mémoire',
  'Documents',
  'Bilan',
  'Administration',
];

function tabs(page: Page) {
  return page.getByRole('navigation', { name: 'Automatisations' });
}

test('the menu has its eight entries, and the automations their tabs', async ({ page }) => {
  await signIn(page, demo.paul);
  const menu = page.getByRole('navigation', { name: 'Navigation principale' });
  await expect(menu.getByRole('link')).toHaveText([...MENU, /Paul Renaud/]);
  await menu.getByRole('link', { name: 'Automatisations' }).click();
  // The first tab its reader sees opens.
  await page.waitForURL('**/automations/missions');
  await expect(tabs(page).getByRole('link')).toHaveText([
    'Missions',
    'Tâches planifiées',
    'Déclencheurs',
  ]);
  await expect(menu.getByRole('link', { name: 'Automatisations' })).toHaveAttribute(
    'aria-current',
    'page',
  );
  // Each screen says in one sentence what it is for, its detail folded.
  const help = page.getByText('Comment ça marche ?');
  await expect(help).toBeVisible();
  await help.press('Enter');
  await expect(page.getByText(/Chaque étape a un budget limité/)).toBeVisible();
  await noError(page);
});

test('the former addresses reach the screens they moved to', async ({ page }) => {
  await signIn(page, demo.marc);
  const moved: [string, string][] = [
    ['/operations', '/history'],
    ['/missions', '/automations/missions'],
    ['/scheduled-tasks', '/automations/scheduled-tasks'],
    ['/inbound-hooks', '/automations/triggers'],
  ];
  for (const [former, now] of moved) {
    await page.goto(former);
    await page.waitForURL(`**${now}`);
  }
  // A request's own page, as a link sent before kept it: Marc's request interrupted at the start is in his history (ADR-199).
  const runs = (await (await page.request.get('/api/runs')).json()) as RunList;
  const id = runs.runs[0]?.id;
  expect(id).toBeDefined();
  await page.goto(`/operations/${id}`);
  await page.waitForURL(`**/history/${id}`);
  await expect(page.getByRole('link', { name: 'Historique' }).first()).toBeVisible();
  await noError(page);
});

test('without the right to triggers, their tab is hidden and their screen says why', async ({
  page,
}) => {
  // Claire converses but holds no right to triggers.
  await signIn(page, demo.claire);
  await page.goto('/automations');
  await page.waitForURL('**/automations/missions');
  await expect(tabs(page).getByRole('link')).toHaveText(['Missions', 'Tâches planifiées']);
  await page.goto('/automations/triggers');
  await expect(
    page.getByText(/Vous n’avez pas le droit de créer des déclencheurs : demandez-le/),
  ).toBeVisible();
  await expect(page.getByRole('button', { name: 'Créer' })).toHaveCount(0);
});

test('who lost the right to triggers keeps their tab while owning some, to stop them', async ({
  page,
  newContext,
}) => {
  await signIn(page, demo.paul);
  made.paul = page;
  const stamp = Date.now();
  const role = await makeRole(page, made, {
    name: `Déclencheurs ${stamp} (e2e)`,
    description: 'Rôle du test du menu',
    permissions: ['agent:use', 'hook:manage'],
  });
  const email = `declencheurs.${stamp}@neo-maintenance.example`;
  const account = await makeAccount(page, made, { email, displayName: 'Inès Garnier' });
  await grantCompanyWide(page, account, role);
  const ines = await (await newContext()).newPage();
  await activate(ines, email, 'phrase-de-passe-declencheurs-e2e');
  const title = `Alerte du test ${stamp}`;
  const created = await ines.request.post('/api/inbound-hooks', {
    headers: WRITE,
    data: { title, instruction: 'Résume l’alerte reçue.' } satisfies NewInboundHook,
  });
  expect(created.status()).toBe(201);

  // Every role taken away: the tab stays, since she owns one.
  await revokeAssignments(page, account);
  await ines.goto('/automations/scheduled-tasks');
  const triggers = tabs(ines).getByRole('link', { name: 'Déclencheurs' });
  await triggers.click();
  await expect(triggers).toHaveAttribute('aria-current', 'page');
  await expect(
    ines.getByText(/Vous n’avez pas le droit de créer des déclencheurs : demandez-le/),
  ).toBeVisible();
  const card = ines.getByRole('article', { name: title });
  // Only what the API takes from her is offered: neither a new token nor
  // changing the active trigger; once paused, it cannot be resumed.
  await expect(card.getByRole('button', { name: `Nouveau jeton pour « ${title} »` })).toHaveCount(
    0,
  );
  await expect(card.getByRole('button', { name: `Modifier « ${title} »` })).toHaveCount(0);
  await card.getByRole('button', { name: `Mettre en pause « ${title} »` }).click();
  await expect(card.getByText('En pause', { exact: true })).toBeVisible();
  await expect(card.getByRole('button', { name: `Reprendre « ${title} »` })).toHaveCount(0);
  await expect(card.getByRole('button', { name: `Modifier « ${title} »` })).toBeVisible();
  ines.once('dialog', (dialog) => void dialog.accept());
  await card.getByRole('button', { name: `Supprimer « ${title} »` }).click();
  await expect(card).toHaveCount(0);
  const left = (await (await ines.request.get('/api/inbound-hooks')).json()) as InboundHookList;
  expect(left.hooks).toHaveLength(0);

  // None left: the tab goes.
  await ines.goto('/automations/scheduled-tasks');
  await expect(tabs(ines).getByRole('link')).toHaveText(['Tâches planifiées']);
  await noError(ines);
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 375, height: 740 } });

  test('the automations are reached from the drawer, their tabs side by side', async ({ page }) => {
    await signIn(page, demo.lea);
    await page.getByRole('button', { name: 'Ouvrir le menu' }).click();
    const drawer = page.getByRole('navigation', { name: 'Navigation principale' }).last();
    await drawer.getByRole('link', { name: 'Automatisations' }).click();
    await page.waitForURL('**/automations/**');
    const triggers = tabs(page).getByRole('link', { name: 'Déclencheurs' });
    await triggers.click();
    await expect(triggers).toHaveAttribute('aria-current', 'page');
    // Nothing wider than the screen but the tabs, which scroll.
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(375);
    await noError(page);
  });
});

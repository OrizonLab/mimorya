// The menu (ADR-229): seven entries, the automations gathered under one
// with its tabs, what the assistant did under « Historique ». The former
// addresses of the screens it moved, kept in e-mails already sent, reach
// them; the triggers' tab is shown to who holds their right only, and its
// screen says why to anyone else; on a phone, the tabs scroll sideways and
// are reached from the menu's drawer.
import type { Page } from '@playwright/test';
import type { RunList } from '../lib/api/contract';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const MENU = [
  'Conversations',
  // Followed by the number of actions waiting, if any.
  /^Validations\s*\d*$/,
  'Automatisations',
  'Historique',
  'Mémoire',
  'Documents',
  'Administration',
];

function tabs(page: Page) {
  return page.getByRole('navigation', { name: 'Automatisations' });
}

test('the menu has its seven entries, and the automations their tabs', async ({ page }) => {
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

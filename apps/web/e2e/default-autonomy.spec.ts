// The level the company's requests start at, chosen in « Circuit de
// validation » (issue #304, ADR-240): Paul reads it unset, « Exécution après
// validation », among the three levels offered, chooses « Proposition » and
// reads it kept after a reload and from the API. The level is set back
// whatever happens. A level stored that is no longer offered is said, and
// none of the offered is taken for it. Who may set it, and the runs it starts, are tested on
// the API (`crates/api/tests/admin_autonomy.rs`).
import type { Page } from '@playwright/test';
import type { AutonomyUpdate, AutonomyView } from '../lib/api/contract';
import { openAdmin } from './support/admin';
import { expect, noError, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };

/** The page the test signed Paul in, for its cleanup. */
const left: { page?: Page } = {};

test.afterEach(async () => {
  const page = left.page;
  left.page = undefined;
  if (!page) return;
  const restored = await page.request.put('/api/admin/autonomy', {
    headers: WRITE,
    data: { level: 'execute_with_approval' } satisfies AutonomyUpdate,
  });
  expect(restored.status()).toBe(200);
});

test('an administrator chooses the level the requests start at', async ({ page }) => {
  await openAdmin(page, 'Circuit de validation');
  left.page = page;
  const card = page.getByRole('group', { name: 'Niveau d’autonomie de l’assistant' });
  const level = (name: string) => card.getByRole('radio', { name: new RegExp(`^${name}`) });
  await expect(card.getByRole('radio')).toHaveCount(3);
  await expect(level('Exécution après validation')).toBeChecked();
  await expect(level('Autonomie limitée')).toHaveCount(0);
  const save = page.getByRole('button', { name: 'Enregistrer le niveau' });
  await expect(save).toBeDisabled();

  await level('Proposition').check();
  await save.click();
  await expect(save).toBeDisabled();
  await page.reload();
  await page.getByRole('tab', { name: 'Circuit de validation' }).click();
  await expect(level('Proposition')).toBeChecked();
  const read = await page.request.get('/api/admin/autonomy');
  expect(((await read.json()) as AutonomyView).level).toBe('propose');
  await noError(page);
});

test('a level no longer offered is said, none chosen in its place', async ({ page }) => {
  const answer: AutonomyView = {
    level: 'autonomous_limited',
    offered: ['read_only', 'propose', 'execute_with_approval'],
  };
  await page.route('**/api/admin/autonomy', (route) => route.fulfill({ json: answer }));
  await openAdmin(page, 'Circuit de validation');
  const card = page.getByRole('group', { name: 'Niveau d’autonomie de l’assistant' });
  await expect(
    page.getByText('Le niveau actuel, « Autonomie limitée », n’est plus proposé'),
  ).toBeVisible();
  await expect(card.getByRole('radio')).toHaveCount(3);
  for (const radio of await card.getByRole('radio').all()) await expect(radio).not.toBeChecked();
  await expect(page.getByRole('button', { name: 'Enregistrer le niveau' })).toBeDisabled();
  await noError(page);
});

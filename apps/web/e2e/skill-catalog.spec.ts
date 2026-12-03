// The platform's catalogue of skills (ADR-233): Paul reads its three packs and
// adds « synthese-document » in one click. It is listed among the company's
// skills, active, and the catalogue says it is added, both read back after a
// reload. Retired, then deleted, it is offered again. Whatever happens, the
// skill is gone afterwards.
import type { SkillList } from '../lib/api/contract';
import { openAdmin } from './support/admin';
import { expect, noError, test } from './support/fixtures';

const NAME = 'synthese-document';
const WRITE = { 'X-Mimorya-Request': '1' };

test.beforeEach(({ page }) => {
  // Retiring and deleting ask for a confirmation.
  page.on('dialog', (dialog) => dialog.accept());
});

test.afterEach(async ({ page }) => {
  const listed = await page.request.get('/api/admin/skills');
  // 401: the test never signed in, so changed nothing.
  if (listed.status() === 401) return;
  const { skills } = (await listed.json()) as SkillList;
  for (const skill of skills.filter((s) => s.name === NAME)) {
    if (skill.status === 'active') {
      await page.request.delete(`/api/admin/skills/${skill.id}/activation`, { headers: WRITE });
    }
    const deleted = await page.request.delete(`/api/admin/skills/${skill.id}`, { headers: WRITE });
    expect(deleted.status()).toBe(200);
  }
});

test('a skill of the catalogue is added in one click, then retired and offered again', async ({
  page,
}) => {
  await openAdmin(page, 'Compétences');
  const catalog = page.getByRole('region', { name: 'Catalogue' });
  await expect(catalog.getByRole('heading', { level: 3 })).toHaveText([
    'Tous métiers',
    'BTP et maintenance',
    'Conseil et services',
    // The operator's own, after the platform's (ADR-234).
    'Procédures maison',
  ]);
  const pack = catalog.getByRole('region', { name: 'Tous métiers' });
  const item = pack.getByRole('listitem').filter({ hasText: NAME });
  await expect(item).toContainText('Par exemple : « Fais-moi la synthèse de ce document');
  await expect(item).toContainText('3 cas d’évaluation');

  await item.getByRole('button', { name: `Ajouter « ${NAME} »` }).click();
  await expect(item.getByText('Ajoutée', { exact: true })).toBeVisible();
  await expect(item.getByRole('button', { name: `Ajouter « ${NAME} »` })).toHaveCount(0);

  // As the API recorded it: the company's skill, active, read back.
  const { skills } = (await (await page.request.get('/api/admin/skills')).json()) as SkillList;
  expect(skills.find((s) => s.name === NAME)?.status).toBe('active');
  await page.reload();
  await page.getByRole('tab', { name: 'Compétences' }).click();
  const card = page
    .locator('div')
    .filter({ has: page.getByRole('button', { name: NAME, exact: true }) })
    .filter({ has: page.getByRole('button', { name: `Modifier la description de ${NAME}` }) })
    .last();
  await expect(card.getByText('Active', { exact: true })).toBeVisible();
  await expect(item.getByText('Ajoutée', { exact: true })).toBeVisible();

  // Its own from then on: retired, it is said so; deleted, offered again.
  await card.getByRole('button', { name: 'Retirer' }).click();
  await expect(item.getByText('Ajoutée, retirée', { exact: true })).toBeVisible();
  await card.getByRole('button', { name: `Supprimer ${NAME}` }).click();
  await expect(item.getByRole('button', { name: `Ajouter « ${NAME} »` })).toBeVisible();
  await page.reload();
  await page.getByRole('tab', { name: 'Compétences' }).click();
  await expect(item.getByRole('button', { name: `Ajouter « ${NAME} »` })).toBeVisible();
  await noError(page);
});

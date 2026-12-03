// A newer version of the catalogue (ADR-235): the demo company added
// « accueil-nouvel-arrivant » from the operator's pack « Procédures maison »
// at its version 1, since retired, and the pack is at its version 2
// (`catalog_updates`). Paul is told so and prepares it: it is the company's
// draft version 2, the skill still retired, read back after a reload, and
// the catalogue says which version to activate. The skill is deleted
// afterwards, whatever happens: no other test reads it.
import type { SkillDetail, SkillList } from '../lib/api/contract';
import { openAdmin } from './support/admin';
import { expect, noError, test } from './support/fixtures';

const NAME = 'accueil-nouvel-arrivant';
const WRITE = { 'X-Mimorya-Request': '1' };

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

test('the catalogue’s newer version of an added skill is prepared as a draft', async ({ page }) => {
  await openAdmin(page, 'Compétences');
  const catalog = page.getByRole('region', { name: 'Catalogue' });
  const newer = catalog.getByText('1 compétence que vous avez ajoutée a une nouvelle version');
  await expect(newer).toBeVisible();
  const item = catalog
    .getByRole('region', { name: 'Procédures maison' })
    .getByRole('listitem')
    .filter({ hasText: NAME });
  await expect(item.getByText('Ajoutée, retirée', { exact: true })).toBeVisible();
  await expect(item).toContainText('Le catalogue a une version 2 de cette compétence.');

  await item.getByRole('button', { name: `Préparer la version 2 de « ${NAME} »` }).click();
  const prepared =
    'Version 2 du catalogue préparée : évaluez puis activez la version 2 de la compétence';
  await expect(item).toContainText(prepared);
  await expect(newer).toHaveCount(0);

  // As the API recorded it: a draft beside the version taken first.
  const { skills } = (await (await page.request.get('/api/admin/skills')).json()) as SkillList;
  const skill = skills.find((s) => s.name === NAME);
  expect(skill?.status).toBe('retired');
  const detail = (await (
    await page.request.get(`/api/admin/skills/${skill?.id}`)
  ).json()) as SkillDetail;
  expect(detail.versions.map((v) => [v.version, v.status, v.changelog])).toEqual([
    [2, 'draft', 'Version 2 du catalogue « Procédures maison »'],
    [1, 'retired', 'Version 1 du catalogue « Procédures maison »'],
  ]);
  await page.reload();
  await page.getByRole('tab', { name: 'Compétences' }).click();
  await expect(item).toContainText(prepared);
  await noError(page);
});

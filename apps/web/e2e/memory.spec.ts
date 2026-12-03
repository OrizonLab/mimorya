// A user's own memory: what they add is kept, shown in their personal space,
// and deleted on request (right to erasure), once the deletion is confirmed;
// the assistant’s experience, which nothing writes yet, is not shown empty.
import { demo, expect, signIn, test } from './support/fixtures';

test('a user adds a personal memory, then deletes it', async ({ page }) => {
  const title = 'Format des rapports (e2e)';
  await signIn(page, demo.marc);
  await page.goto('/memory');
  await expect(page.getByText('Chargement…')).toHaveCount(0);
  await page.getByLabel('Intitulé').fill(title);
  await page.getByLabel('Contenu').fill('Rapports en PDF, une page au plus');
  await page.getByRole('button', { name: 'Ajouter', exact: true }).click();
  await expect(page.getByText(title, { exact: true })).toBeVisible();
  await expect(page.getByText('Rapports en PDF, une page au plus')).toBeVisible();

  // Dismissed, the deletion leaves it; confirmed, it goes.
  page.once('dialog', (dialog) => void dialog.dismiss());
  await page.getByRole('button', { name: `Supprimer « ${title} »` }).click();
  await expect(page.getByText(title, { exact: true })).toBeVisible();
  page.once('dialog', (dialog) => {
    expect(dialog.message()).toBe(`Supprimer « ${title} » ? L’assistant ne s’en servira plus.`);
    void dialog.accept();
  });
  await page.getByRole('button', { name: `Supprimer « ${title} »` }).click();
  await expect(page.getByText(title, { exact: true })).toHaveCount(0);
  await page.reload();
  await expect(page.getByText('Chargement…')).toHaveCount(0);
  await expect(page.getByText(title, { exact: true })).toHaveCount(0);
});

test('the assistant’s experience is shown only when it holds something', async ({ page }) => {
  // Nothing writes it in the demonstration company (issue #304).
  await signIn(page, demo.marc);
  await page.goto('/memory');
  await expect(page.getByText('Chargement…')).toHaveCount(0);
  for (const space of ['Ma mémoire', 'Équipes et services', 'Entreprise']) {
    await expect(page.getByRole('heading', { name: space, exact: true })).toBeVisible();
  }
  await expect(page.getByRole('heading', { name: 'Expérience de l’assistant' })).toHaveCount(0);
});

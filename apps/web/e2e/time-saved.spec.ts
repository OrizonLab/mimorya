// The time the assistant saves (ADR-245): under an answer that came to its
// end, a discreet question its person answers, then changes, at a
// telephone's width, read back after a reload; an administrator sets the
// time one use of a skill saves and the company's hourly cost, both read
// back after a reload. Whatever happens, the conversation is archived and
// the settings are given back their values.
import type { Page } from '@playwright/test';
import type {
  ConversationChanges,
  ConversationList,
  HourlyCostUpdate,
  SkillList,
  SkillTimeSaved,
} from '../lib/api/contract';
import { openAdmin } from './support/admin';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
/** A question the server's model answers (`e2e_server/manual.rs`). */
const ASKED = 'Où est-ce que je choisis le niveau d’autonomie de l’assistant ?';
const ANSWERED =
  /onglet « Circuit de validation » : la carte « Niveau d’autonomie de l’assistant »/;
const QUESTION = 'Cette réponse vous a-t-elle fait gagner du temps ?';
/** The demo company's skill (`crates/db/src/seed/skills.rs`). */
const SKILL = 'synthese-hebdo-interventions';

/** What the test changed, given back after it. */
const left: { asker?: Page; admin?: Page } = {};

test.afterEach(async () => {
  const { asker, admin } = left;
  left.asker = undefined;
  left.admin = undefined;
  if (asker) {
    const listed = await asker.request.get('/api/conversations');
    expect(listed.status()).toBe(200);
    for (const conversation of ((await listed.json()) as ConversationList).conversations) {
      if (conversation.title.length < 20 || !ASKED.startsWith(conversation.title)) continue;
      const archived = await asker.request.patch(`/api/conversations/${conversation.id}`, {
        headers: WRITE,
        data: { archived: true } satisfies ConversationChanges,
      });
      expect(archived.status()).toBe(200);
    }
  }
  if (admin) {
    const cleared = await admin.request.put('/api/admin/hourly-cost', {
      headers: WRITE,
      data: { euros: null } satisfies HourlyCostUpdate,
    });
    expect(cleared.status()).toBe(200);
    const listed = await admin.request.get('/api/admin/skills');
    expect(listed.status()).toBe(200);
    for (const skill of ((await listed.json()) as SkillList).skills) {
      if (skill.name !== SKILL) continue;
      const reset = await admin.request.put(`/api/admin/skills/${skill.id}/time-saved`, {
        headers: WRITE,
        data: { minutesSaved: null } satisfies SkillTimeSaved,
      });
      expect(reset.status()).toBe(200);
    }
  }
});

test('a person says, then changes, the time an answer saved them, on a telephone', async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await signIn(page, demo.lucas);
  left.asker = page;
  await page.getByLabel('Votre message').fill(ASKED);
  await page.getByRole('button', { name: 'Envoyer' }).click();
  await expect(page.getByText(ANSWERED)).toBeVisible({ timeout: 30_000 });

  const question = page.getByRole('group', { name: QUESTION });
  await expect(question).toBeVisible();
  const answer = (name: string) => question.getByRole('button', { name, exact: true });
  for (const name of ['Non', '~5 min', '~15 min', '~30 min', '1 h ou plus']) {
    await expect(answer(name)).toHaveAttribute('aria-pressed', 'false');
  }
  await answer('~15 min').click();
  await expect(answer('~15 min')).toHaveAttribute('aria-pressed', 'true');
  await expect(
    page.getByRole('status').filter({ hasText: 'votre réponse est notée' }),
  ).toBeVisible();

  // Kept by the API, then changed.
  await page.reload();
  await expect(answer('~15 min')).toHaveAttribute('aria-pressed', 'true');
  await answer('Non').click();
  await expect(answer('Non')).toHaveAttribute('aria-pressed', 'true');
  await page.reload();
  await expect(answer('Non')).toHaveAttribute('aria-pressed', 'true');
  await expect(answer('~15 min')).toHaveAttribute('aria-pressed', 'false');
  // Nothing wider than the screen.
  const width = await page.evaluate(() => document.documentElement.scrollWidth);
  expect(width).toBeLessThanOrEqual(390);
  await noError(page);
});

test('an administrator sets the time a skill saves and the hourly cost', async ({ page }) => {
  await openAdmin(page, 'Compétences');
  left.admin = page;
  // The row of the skill's name, its badges and its buttons; the form
  // opens beneath it, alone on the page.
  const header = page
    .locator('div')
    .filter({ has: page.getByRole('button', { name: SKILL, exact: true }) })
    .filter({ has: page.getByRole('button', { name: `Modifier le temps gagné par ${SKILL}` }) })
    .last();
  await expect(header.getByText('Temps gagné non saisi')).toBeVisible();
  await header.getByRole('button', { name: `Modifier le temps gagné par ${SKILL}` }).click();
  await page.getByLabel('Temps gagné par utilisation, en minutes').fill('20');
  await page.getByRole('button', { name: 'Enregistrer le temps gagné' }).click();
  await expect(header.getByText('Temps gagné : 20 min par utilisation')).toBeVisible();
  // The administration opens on its first tab again.
  await page.reload();
  await page.getByRole('tab', { name: 'Compétences' }).click();
  await expect(page.getByText('Temps gagné : 20 min par utilisation')).toBeVisible();

  await page.getByRole('tab', { name: 'Consommation' }).click();
  const form = page.getByRole('form', { name: 'Coût horaire moyen' });
  await form.getByLabel('Coût horaire moyen chargé (euros)').fill('45');
  await form.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(form.getByRole('button', { name: 'Enregistrer' })).toBeDisabled();
  await page.reload();
  await page.getByRole('tab', { name: 'Consommation' }).click();
  await expect(form.getByLabel('Coût horaire moyen chargé (euros)')).toHaveValue('45');
  await noError(page);
});

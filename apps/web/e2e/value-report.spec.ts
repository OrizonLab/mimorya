// The « Bilan » (ADR-246): the management opens it from the menu, asks the
// assistant a question and says it saved a quarter of an hour, then reads
// its request counted there, on a telephone: the four figures, the method a
// click away, the evolution and its table, the units (hers with the
// others, being under five people), the CSV file of the aggregates; and
// in « Mon compte », her own. Someone without the right sees no « Bilan »
// in the menu and is refused it, and reads their own in « Mon compte ».
// Whatever happens, the conversation is archived.
import { readFile } from 'node:fs/promises';
import type { Locator, Page } from '@playwright/test';
import type { ConversationChanges, ConversationList } from '../lib/api/contract';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
/** A question the server's model answers (`e2e_server/manual.rs`). */
const ASKED = 'Où est-ce que je choisis le niveau d’autonomie de l’assistant ?';
const ANSWERED =
  /onglet « Circuit de validation » : la carte « Niveau d’autonomie de l’assistant »/;
const FIGURES = [
  'Demandes traitées',
  'Heures gagnées (estimation)',
  'Coût de l’IA',
  'Coût de l’IA par heure gagnée',
];

/** The page whose conversation is archived after the test. */
const left: { asker?: Page } = {};

test.afterEach(async () => {
  const asker = left.asker;
  left.asker = undefined;
  if (!asker) return;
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
});

/** The four figures of the « Bilan » shown in `scope`. */
function keyFigures(scope: Page | Locator) {
  return scope.getByRole('region', { name: 'Chiffres clés' });
}

/** The requests handled, as the figure reads. */
async function handled(scope: Page | Locator): Promise<number> {
  const figure = keyFigures(scope)
    .getByRole('listitem')
    .filter({ hasText: 'Demandes traitées' })
    .locator('p')
    .nth(1);
  return Number((await figure.innerText()).replace(/\s/g, ''));
}

test('the management reads what the assistant brought, on a telephone', async ({ page }) => {
  await signIn(page, demo.claire);
  left.asker = page;
  const menu = page.getByRole('navigation', { name: 'Navigation principale' });
  await menu.getByRole('link', { name: 'Bilan' }).click();
  await page.waitForURL('**/value');
  await expect(page.getByRole('heading', { name: 'Bilan', level: 1 })).toBeVisible();
  const before = await handled(page);

  await page.goto('/chat');
  await page.getByLabel('Votre message').fill(ASKED);
  await page.getByRole('button', { name: 'Envoyer' }).click();
  await expect(page.getByText(ANSWERED)).toBeVisible({ timeout: 30_000 });
  const question = page.getByRole('group', {
    name: 'Cette réponse vous a-t-elle fait gagner du temps ?',
  });
  await question.getByRole('button', { name: '~15 min', exact: true }).click();
  await expect(question.getByRole('button', { name: '~15 min', exact: true })).toHaveAttribute(
    'aria-pressed',
    'true',
  );

  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/value');
  const figures = keyFigures(page);
  for (const label of FIGURES) {
    await expect(figures.getByText(label, { exact: true })).toBeVisible();
  }
  await expect.poll(() => handled(page)).toBe(before + 1);

  // The method, one click away.
  await page.getByText('Comment le temps gagné est-il estimé ?').click();
  await expect(page.getByText(/Les heures gagnées sont une estimation/)).toBeVisible();
  // The evolution as a chart, and the same figures in a table.
  const evolution = page.getByRole('region', { name: 'Évolution' });
  await expect(evolution.getByRole('img')).toBeVisible();
  await evolution.getByText('Voir le tableau de l’évolution').click();
  await expect(evolution.getByRole('columnheader', { name: 'Jour' })).toBeVisible();
  // Claire's unit, under five people, is told with the others.
  const units = page.getByRole('region', { name: 'Par unité' });
  await expect(units.getByRole('cell', { name: 'Autres', exact: true })).toBeVisible();
  await expect(units).not.toContainText('Direction');

  const downloading = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Télécharger en CSV' }).click();
  const download = await downloading;
  expect(download.suggestedFilename()).toMatch(
    /^bilan-\d{4}-\d{2}-\d{2}-au-\d{4}-\d{2}-\d{2}\.csv$/,
  );
  const text = await readFile(await download.path(), 'utf8');
  expect(text.startsWith('﻿"Rubrique";"Élément";"Mesure";"Valeur"\r\n')).toBe(true);
  expect(text).toContain('"Unité";"Autres";"Personnes actives";');

  // Another period: twelve months, told month by month.
  await page.getByRole('radio', { name: 'Douze derniers mois' }).check();
  await expect(evolution.getByRole('columnheader', { name: 'Mois du' })).toBeVisible();
  // Nothing wider than the screen.
  const width = await page.evaluate(() => document.documentElement.scrollWidth);
  expect(width).toBeLessThanOrEqual(390);
  await noError(page);

  // Her own, in « Mon compte ».
  await page.goto('/account');
  const own = page.getByRole('region', { name: 'Mon bilan' });
  await expect(
    own.getByText('Ce bilan n’est visible que par vous.', { exact: false }),
  ).toBeVisible();
  expect(await handled(own)).toBeGreaterThanOrEqual(1);
  await expect(own.getByRole('region', { name: 'Par unité' })).toHaveCount(0);
  await noError(page);
});

test('without the right, no « Bilan » but one’s own', async ({ page }) => {
  await signIn(page, demo.marc);
  const menu = page.getByRole('navigation', { name: 'Navigation principale' });
  await expect(menu.getByRole('link', { name: 'Historique' })).toBeVisible();
  await expect(menu.getByRole('link', { name: 'Bilan' })).toHaveCount(0);
  await page.goto('/value');
  await expect(
    page.getByText('Permission requise sur toute l’entreprise : value:read'),
  ).toBeVisible();

  await page.goto('/account');
  const own = page.getByRole('region', { name: 'Mon bilan' });
  await expect(keyFigures(own).getByText('Demandes traitées', { exact: true })).toBeVisible();
  await expect(own.getByRole('region', { name: 'Par unité' })).toHaveCount(0);
  await noError(page);
});

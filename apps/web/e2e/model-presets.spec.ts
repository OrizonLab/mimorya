// The model's level (ADR-230): the tab opens on its presets, the advanced
// settings folded. The demo company, on the platform's model, reads as
// « Personnalisé »; « Économique » taken with its own key, after a
// confirmation, writes its model and escalation, read back from the API.
// A setting changed in the advanced settings makes it « Personnalisé »
// again, and going back to a preset asks first: dismissed, nothing changes.
// Refused because an advanced setting changed meanwhile, the refusal is said
// though the form starts over on « Personnalisé ». On a phone, the choices
// fit the screen. Whatever happens, the company is back on the platform's
// model, without escalation, afterwards.
import type { Page } from '@playwright/test';
import type {
  LlmView,
  ModelEscalationUpdate,
  ModelEscalationView,
  ModelPresetsView,
} from '../lib/api/contract';
import { unfoldAdvanced } from './support/admin';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
const ESCALATION = '/api/admin/model-escalation';
const KEY = 'sk-ant-api03-cle-du-test-e2e-0123456789';

test.afterEach(async ({ page }) => {
  // 404: nothing to remove; 401: the test never signed in, so changed nothing.
  for (const path of [ESCALATION, '/api/admin/llm/verification', '/api/admin/llm']) {
    const reset = await page.request.delete(path, { headers: WRITE });
    expect([200, 401, 404]).toContain(reset.status());
  }
});

async function presets(page: Page): Promise<ModelPresetsView> {
  return (await (await page.request.get('/api/admin/llm/presets')).json()) as ModelPresetsView;
}

async function modelTab(page: Page) {
  await page.goto('/admin');
  await page.getByRole('tab', { name: 'Modèle d’IA' }).click();
  await expect(page.getByText('Chargement…')).toHaveCount(0);
}

/** Writes an escalation no preset sets: to `model`, with this monthly budget. */
async function customEscalation(page: Page, model: string, monthlyBudgetMicros: number) {
  const changed = await page.request.put(ESCALATION, {
    headers: WRITE,
    data: {
      model,
      afterFailure: true,
      router: false,
      advisor: false,
      routes: { conversation: 'main', mission: 'main', scheduledTask: 'main', hook: 'main' },
      monthlyBudgetMicros,
      maxPerRun: 3,
    } satisfies ModelEscalationUpdate,
  });
  expect(changed.status()).toBe(200);
}

function level(page: Page) {
  return page.getByRole('radiogroup', { name: 'Niveau du modèle d’IA' });
}

test('a preset is taken, read back, and left for custom settings with a confirmation', async ({
  page,
}) => {
  await signIn(page, demo.paul);
  await modelTab(page);
  const choices = level(page);
  await expect(choices.getByRole('radio')).toHaveCount(4);
  // The platform's scripted model is no preset: custom, its settings folded.
  const custom = choices.getByRole('radio', { name: /Personnalisé/ });
  await expect(custom).toBeChecked();
  await expect(choices.getByText('Actuel')).toHaveCount(1);
  await expect(page.getByText('Modèle utilisé par vos conversations')).toBeHidden();

  // « Économique », with the company's own key: confirmed, it replaces.
  const economy = choices.getByRole('radio', { name: /Économique/ });
  await economy.press('Space');
  await expect(economy).toBeChecked();
  await expect(page.getByText(/demande votre propre clé d’Anthropic/)).toBeVisible();
  await page.getByLabel('Clé d’API d’Anthropic').fill(KEY);
  let asked = '';
  page.once('dialog', (dialog) => {
    asked = dialog.message();
    void dialog.accept();
  });
  await page.getByRole('button', { name: 'Appliquer « Économique »' }).click();
  await expect.poll(async () => (await presets(page)).current).toBe('economy');
  expect(asked).toMatch(/^Passer à « Économique » \? Vos réglages avancés/);
  const llm = (await (await page.request.get('/api/admin/llm')).json()) as LlmView;
  expect(llm.settings?.model).toBe('claude-haiku-5-5');
  const escalation = (await (await page.request.get(ESCALATION)).json()) as ModelEscalationView;
  expect(escalation.settings).toMatchObject({
    model: 'claude-sonnet-5-5',
    afterFailure: true,
    router: false,
    advisor: false,
    monthlyBudgetMicros: 20_000_000,
    maxPerRun: 3,
  });
  expect(await page.content()).not.toContain(KEY);
  await page.reload();
  await page.getByRole('tab', { name: 'Modèle d’IA' }).click();
  await expect(level(page).getByRole('radio', { name: /Économique/ })).toBeChecked();

  // An advanced setting changed: custom again.
  await customEscalation(page, 'claude-sonnet-5-5', 30_000_000);
  await page.reload();
  await page.getByRole('tab', { name: 'Modèle d’IA' }).click();
  await expect(level(page).getByRole('radio', { name: /Personnalisé/ })).toBeChecked();

  // Back to a preset: dismissed, nothing changes; confirmed, it applies.
  await level(page)
    .getByRole('radio', { name: /Équilibré/ })
    .check();
  const apply = page.getByRole('button', { name: 'Appliquer « Équilibré »' });
  page.once('dialog', (dialog) => void dialog.dismiss());
  await apply.click();
  await expect(apply).toBeEnabled();
  expect((await presets(page)).current).toBe('custom');
  page.once('dialog', (dialog) => void dialog.accept());
  await apply.click();
  await expect.poll(async () => (await presets(page)).current).toBe('balanced');

  // « Personnalisé » opens the advanced settings.
  await level(page)
    .getByRole('radio', { name: /Personnalisé/ })
    .check();
  await expect(page.getByText('Modèle utilisé par vos conversations')).toBeVisible();
  await noError(page);

  // « Économique » chosen from « Équilibré », which it replaces without a
  // question; meanwhile, an advanced setting changes: refused, the form
  // starts over on « Personnalisé », and says why.
  await level(page)
    .getByRole('radio', { name: /Économique/ })
    .check();
  await customEscalation(page, 'claude-opus-5-5', 40_000_000);
  await page.getByRole('button', { name: 'Appliquer « Économique »' }).click();
  await expect(
    page.getByText(
      'Ce préréglage remplacerait des réglages ou une clé enregistrés : confirmez-le pour l’appliquer.',
    ),
  ).toBeVisible();
  await expect(level(page).getByRole('radio', { name: /Personnalisé/ })).toBeChecked();
  expect((await presets(page)).current).toBe('custom');
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 375, height: 740 } });

  test('the levels fit the screen, the advanced settings unfolded', async ({ page }) => {
    await signIn(page, demo.paul);
    await modelTab(page);
    await expect(level(page).getByRole('radio')).toHaveCount(4);
    await unfoldAdvanced(page);
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(375);
    await noError(page);
  });
});

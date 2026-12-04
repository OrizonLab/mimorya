// The prices the operator gives for the models the platform does not price
// (ADR-243): the end-to-end server is started with two
// (`MIMORYA_MODEL_PRICES`, `playwright.config.ts`), shown in the
// consumption as the API answers them, the cache prices as they apply.
import type { UsageSummary } from '../lib/api/contract';
import { openAdmin } from './support/admin';
import { expect, noError, test } from './support/fixtures';

test('the consumption shows the prices the operator gave', async ({ page }) => {
  await openAdmin(page, 'Consommation');
  const usage = (await (await page.request.get('/api/admin/usage?days=30')).json()) as UsageSummary;
  expect(usage.operatorPrices.map((price) => price.model)).toEqual([
    'mistral-large-latest',
    'llama3.1:70b',
  ]);
  const prices = page.getByRole('list', { name: 'Tarifs donnés par l’exploitant' });
  await expect(prices.getByRole('listitem')).toHaveText([
    'mistral-large-latest : 2 $US par million de jetons en entrée, 6 $US en sortie ; cache lu 0,2 $US, écrit 2,5 $US',
    'llama3.1:70b : 0 $US par million de jetons en entrée, 0 $US en sortie ; cache lu 0 $US, écrit 0 $US',
  ]);
  await expect(page.getByText('l’exploitant de la plateforme donne ces prix')).toBeVisible();
  await noError(page);
});

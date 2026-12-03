// Lists showing only their most recent entries say so (ADR-238). What the
// demo company holds is too little to cut any of them, so each response is
// told it was, as the API says it: the conversations, a conversation's
// messages, the history, the memory and the validations then say that
// older ones are left out. Uncut, they say nothing of it.
import type { Page } from '@playwright/test';
import { demo, expect, noError, signIn, test } from './support/fixtures';

/** The responses of the API's `path`, changed by `change` as `page` reads them. */
async function told(page: Page, path: RegExp, change: Record<string, unknown>) {
  await page.route(
    (url) => path.test(url.pathname),
    async (route) => {
      const response = await route.fetch();
      const body = (await response.json()) as Record<string, unknown>;
      await route.fulfill({ response, json: { ...body, ...change } });
    },
  );
}

test('a list cut says that older entries are left out', async ({ page }) => {
  await told(page, /^\/api\/conversations$/, { cutAt: 100 });
  // Read at each request: changed below.
  const detail = { messagesLeftOut: 3 };
  await told(page, /^\/api\/conversations\/[^/]+$/, detail);
  await told(page, /^\/api\/runs$/, { cutAt: 50 });
  await told(page, /^\/api\/memory$/, { cutAt: 200 });
  await told(page, /^\/api\/approvals$/, { cutAt: 100 });
  await signIn(page, demo.marc);

  const note = (text: string | RegExp) => page.getByRole('note').filter({ hasText: text });
  await expect(
    note('Seules les 100 conversations modifiées le plus récemment sont listées.'),
  ).toBeVisible();
  await page.locator('a[href^="/chat/"]').first().click();
  await page.waitForURL('**/chat/*');
  await expect(
    note(
      /^Les 3 premiers messages de cette conversation ne sont pas affichés : seuls les \d+ derniers le sont\.$/,
    ),
  ).toBeVisible();
  detail.messagesLeftOut = 1;
  await page.reload();
  await expect(
    note(
      /^Le premier message de cette conversation n’est pas affiché : seuls les \d+ derniers le sont\.$/,
    ),
  ).toBeVisible();

  await page.goto('/history');
  // Its help says so too, folded: the note says it at once.
  await expect(note('Seules vos 50 demandes les plus récentes sont listées')).toBeVisible();
  await page.goto('/memory');
  await expect(
    note('Seuls les 200 éléments de mémoire modifiés le plus récemment sont affichés.'),
  ).toBeVisible();
  await page.goto('/approvals');
  await expect(note('Seules les 100 validations les plus récentes sont listées')).toBeVisible();
  await noError(page);
});

test('a list whole says nothing of what it leaves out', async ({ page }) => {
  await signIn(page, demo.marc);
  await expect(page.locator('a[href^="/chat/"]').first()).toBeVisible();
  await expect(page.getByRole('note').filter({ hasText: 'plus récemment' })).toHaveCount(0);
  for (const path of ['/history', '/memory', '/approvals']) {
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.getByText('Chargement…')).toHaveCount(0);
    await expect(page.getByRole('note').filter({ hasText: /plus récent/ })).toHaveCount(0);
  }
  await noError(page);
});

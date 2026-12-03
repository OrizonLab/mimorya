// A question on the platform itself (ADR-241): Lucas asks where the
// assistant's autonomy level is chosen; the assistant reads the section of
// the manual that says it and answers from it (`e2e_server/manual.rs`
// answers only if the section read says so), the page read cited under the
// answer. The tool itself is tested on the agent
// (`crates/agent/tests/manual_tool.rs`). The conversation is archived
// whatever happens.
import type { Page } from '@playwright/test';
import type { ConversationChanges, ConversationList } from '../lib/api/contract';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
/** The question and answer the server's model plays (`e2e_server/manual.rs`). */
const ASKED = 'Où est-ce que je choisis le niveau d’autonomie de l’assistant ?';
const ANSWERED =
  /onglet « Circuit de validation » : la carte « Niveau d’autonomie de l’assistant »/;

/** The page the test signed Lucas in, for its cleanup. */
const left: { page?: Page } = {};

test.afterEach(async () => {
  const page = left.page;
  left.page = undefined;
  if (!page) return;
  // The application deletes no conversation: the one the question titled is put away.
  const listed = await page.request.get('/api/conversations');
  expect(listed.status()).toBe(200);
  for (const conversation of ((await listed.json()) as ConversationList).conversations) {
    if (conversation.title.length < 20 || !ASKED.startsWith(conversation.title)) continue;
    const archived = await page.request.patch(`/api/conversations/${conversation.id}`, {
      headers: WRITE,
      data: { archived: true } satisfies ConversationChanges,
    });
    expect(archived.status()).toBe(200);
  }
});

test('the assistant answers a question on the platform from its manual', async ({ page }) => {
  await signIn(page, demo.lucas);
  left.page = page;
  await page.getByLabel('Votre message').fill(ASKED);
  await page.getByRole('button', { name: 'Envoyer' }).click();
  await expect(page.getByText(ANSWERED)).toBeVisible({ timeout: 30_000 });
  await page.getByText(/source\(s\) consultée\(s\)/).click();
  await expect(page.getByText('Manuel Circuit de validation', { exact: true })).toBeVisible();
  await noError(page);
});

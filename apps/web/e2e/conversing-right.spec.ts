// Without the right to converse (`agent:use`, ADR-229): an account made for
// the test, its base role taken away, reads on the welcome why it cannot
// write, and finds the composer disabled, a suggestion picked included.
// Whatever happens, the account is disabled then erased (`support/accounts.ts`).
import type { Page } from '@playwright/test';
import {
  activate,
  makeAccount,
  retire,
  revokeAssignments,
  type MadeAccounts,
} from './support/accounts';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const CHOSEN = 'phrase-de-passe-sans-assistant-e2e';
const REFUSED =
  'Vous n’avez pas le droit de converser avec l’assistant : demandez-le à votre administrateur.';

/** What the test made, for its cleanup. */
const made: MadeAccounts & { paul?: Page } = { roles: [] };

test.afterEach(async () => {
  const paul = made.paul;
  if (!paul) return;
  made.paul = undefined;
  await retire(paul, made);
});

test('without the right to converse, the composer is disabled and says why', async ({
  page,
  newContext,
}) => {
  await signIn(page, demo.paul);
  made.paul = page;
  const email = `sans.assistant.${Date.now()}@neo-maintenance.example`;
  const account = await makeAccount(page, made, { email, displayName: 'Hugo Marchand' });
  // The « Collaborateur » role every account receives, taken away.
  await revokeAssignments(page, account);

  const hugo = await (await newContext()).newPage();
  await activate(hugo, email, CHOSEN);
  await expect(hugo.getByText(REFUSED)).toBeVisible();
  const composer = hugo.getByLabel('Votre message');
  await expect(composer).toBeDisabled();
  // A suggestion (the demo company's) fills nothing that could be sent.
  await hugo.getByRole('button', { name: /^Quelles interventions sont encore en cours/ }).click();
  await expect(hugo.getByRole('button', { name: 'Envoyer' })).toBeDisabled();
  await noError(hugo);
});

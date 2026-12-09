// The groups of the identity provider in the « Utilisateurs » tab (ADR-258,
// ADR-259, ADR-260):
// - Paul, who grants roles on the whole company, sees a group the provider
//   sent and its member before any association: Lucas, whom Hugo, who
//   manages the accounts and does not grant roles, put there with his
//   token. Paul makes the group give a role: Lucas is said to be left out;
//   held by nobody, the role says a group gives it and cannot be deleted.
//   Paul's token then puts Léa there: she receives it, read again after
//   reloading, her habilitation naming the group and withdrawn only with
//   it. A group Paul is in is only read, its roles set by another
//   administrator. Paul withdraws the association: Léa's habilitation goes
//   with it. Hugo sees the SCIM tokens, not the groups.
// - A group's members, whole, say nothing of a cut; cut to the most recent,
//   as the API says it (ADR-238), they say so.
// Every group and token a test makes carries `MARK`, removed even when it
// fails, groups first (what they give keeps their role); the account a test
// makes keeps no role and is erased (`support/accounts.ts`). The rules
// themselves are tested on the API (`crates/api/tests/scim_group_*.rs`).
import type { Locator, Page } from '@playwright/test';
import type {
  BearerTokenCreated,
  Directory,
  NewBearerToken,
  ScimGroupMembers,
  ScimGroups,
  ScimTokens,
} from '../lib/api/contract';
import {
  activate,
  grantCompanyWide,
  makeAccount,
  makeRole,
  retire,
  type MadeAccounts,
} from './support/accounts';
import { openAdmin } from './support/admin';
import { expect, noError, test } from './support/fixtures';

const TAB = 'Utilisateurs';
const SECTION = 'Groupes du fournisseur d’identité';
const TOKENS = '/api/admin/scim/tokens';
const GROUPS = '/api/admin/scim/groups';
const SCIM = '/api/scim/v2';
const WRITE = { 'X-Mimorya-Request': '1' };
const MARK = '(bout en bout)';
const GROUP = `Référents ${MARK}`;
const DIRECTION = `Direction ${MARK}`;
const LEA = 'lea.fontaine@neo-maintenance.example';
const LUCAS = 'lucas.petit@neo-maintenance.example';
const PAUL = 'paul.renaud@neo-maintenance.example';
const CHOSEN = 'phrase-de-passe-groupes-e2e';
const GROUP_SCHEMA = 'urn:ietf:params:scim:schemas:core:2.0:Group';
const PATCH_SCHEMA = 'urn:ietf:params:scim:api:messages:2.0:PatchOp';

/** What the test made of accounts and roles, for its cleanup. */
const made: MadeAccounts & { paul?: Page } = { roles: [] };

/** A SCIM token named `name`, made as `page`'s account: its secret. */
async function makeToken(page: Page, name: string): Promise<string> {
  const created = await page.request.post(TOKENS, {
    headers: WRITE,
    data: { name } satisfies NewBearerToken,
  });
  expect(created.status()).toBe(201);
  return ((await created.json()) as BearerTokenCreated).secret;
}

/** A request of the identity provider, with the token `secret`. */
function asProvider(secret: string, body?: object) {
  return {
    headers: { Authorization: `Bearer ${secret}`, 'Content-Type': 'application/scim+json' },
    data: body,
  };
}

// What the tests made, removed even when they fail: the groups first, with
// a token of their own, then the tokens, then the account and its roles.
test.afterEach(async () => {
  const paul = made.paul;
  made.paul = undefined;
  if (!paul) return;
  try {
    const listed = await paul.request.get(GROUPS);
    expect(listed.status()).toBe(200);
    const ours = ((await listed.json()) as ScimGroups).groups.filter((g) => g.name.endsWith(MARK));
    if (ours.length > 0) {
      const cleanup = await makeToken(paul, `Nettoyage ${MARK}`);
      for (const group of ours) {
        const removed = await paul.request.delete(
          `${SCIM}/Groups/${group.id}`,
          asProvider(cleanup),
        );
        expect.soft(removed.status()).toBe(204);
      }
    }
    const tokens = await paul.request.get(TOKENS);
    expect(tokens.status()).toBe(200);
    for (const token of ((await tokens.json()) as ScimTokens).tokens) {
      if (!token.name.endsWith(MARK)) continue;
      const removed = await paul.request.delete(`${TOKENS}/${token.id}`, { headers: WRITE });
      expect.soft(removed.status()).toBe(200);
    }
  } finally {
    await retire(paul, made);
  }
});

/** Opens the tab afresh as `page`, its lists loaded. */
async function openTab(page: Page) {
  await page.goto('/admin');
  await page.getByRole('tab', { name: TAB }).click();
  await expect(page.getByText('Chargement…')).toHaveCount(0);
}

/** The card of the group named `name`. */
function groupCard(page: Page, name: string) {
  return page.getByRole('listitem').filter({ has: page.getByText(name, { exact: true }) });
}

/** Opens Léa's habilitations from the directory. */
async function manageLea(page: Page) {
  await page
    .getByRole('row')
    .filter({ hasText: LEA })
    .filter({ has: page.getByRole('button', { name: 'Gérer' }) })
    .getByRole('button', { name: 'Gérer' })
    .click();
}

/** The « Habilitations » section of the account panel opened. */
function habilitations(page: Page) {
  return page
    .locator('section')
    .filter({ has: page.getByRole('heading', { name: 'Habilitations', exact: true }) });
}

/** The row of the member at `email` among the members `card` shows. */
function memberRow(card: Locator, email: string) {
  return card.getByRole('row').filter({ has: card.page().getByText(email, { exact: true }) });
}

test('a group gives a role to the members a token could give it to', async ({
  page,
  newContext,
}) => {
  await openAdmin(page, TAB);
  made.paul = page;
  const stamp = Date.now();
  const accounts = await makeRole(page, made, {
    name: `Gestion des comptes ${stamp} (e2e)`,
    description: 'Rôle du test des groupes SCIM',
    permissions: ['user:read', 'user:manage'],
  });
  const roleName = `Lecture de l’annuaire ${stamp} (e2e)`;
  await makeRole(page, made, {
    name: roleName,
    description: 'Rôle donné par le groupe du test',
    permissions: ['user:read'],
  });
  const label = `${roleName} — toute l’entreprise`;
  const email = `comptes.groupes.${stamp}@neo-maintenance.example`;
  const hugoAccount = await makeAccount(page, made, { email, displayName: 'Hugo Perrin' });
  await grantCompanyWide(page, hugoAccount, accounts);
  const hugo = await (await newContext()).newPage();
  await activate(hugo, email, CHOSEN);

  // Hugo's token puts Lucas in the group, and Paul's puts Paul in another
  // group.
  const directory = (await (await page.request.get('/api/admin/users')).json()) as Directory;
  const idOf = (address: string) => directory.users.find((u) => u.email === address)?.id ?? '';
  const hugoToken = await makeToken(hugo, `Entra de Hugo ${MARK}`);
  const paulToken = await makeToken(page, `Entra ${MARK}`);
  const created = await page.request.post(
    `${SCIM}/Groups`,
    asProvider(hugoToken, {
      schemas: [GROUP_SCHEMA],
      displayName: GROUP,
      members: [{ value: idOf(LUCAS) }],
    }),
  );
  expect(created.status()).toBe(201);
  const groupId = ((await created.json()) as { id: string }).id;
  const direction = await page.request.post(
    `${SCIM}/Groups`,
    asProvider(paulToken, {
      schemas: [GROUP_SCHEMA],
      displayName: DIRECTION,
      members: [{ value: idOf(PAUL) }],
    }),
  );
  expect(direction.status()).toBe(201);

  // Before any association: the group, its member, nothing given.
  await openTab(page);
  await expect(page.getByRole('heading', { name: SECTION })).toBeVisible();
  const card = groupCard(page, GROUP);
  await expect(card.getByText('1 membre(s)')).toBeVisible();
  await expect(card.getByText('Ce groupe ne donne aucun rôle.')).toBeVisible();
  await card.getByRole('button', { name: 'Voir les membres' }).click();
  await expect(memberRow(card, LUCAS).getByText('Le groupe ne donne aucun rôle.')).toBeVisible();

  // Associated: Lucas, whom Hugo's token put there, is left out.
  const form = card.getByRole('form', { name: `Associer un rôle au groupe ${GROUP}` });
  await form.getByLabel('Rôle').selectOption({ label: roleName });
  await expect(form.getByLabel('Périmètre')).toHaveValue('tenant');
  await form.getByRole('button', { name: 'Associer le rôle' }).click();
  await expect(card.getByText('— reçu par 0 membre(s) sur 1')).toBeVisible();
  await expect(memberRow(card, LUCAS).getByText(`Ne reçoit pas : ${label}`)).toBeVisible();

  // Held by nobody, the role says a group gives it, and is not deleted.
  await page.getByRole('tab', { name: 'Rôles' }).click();
  await expect(page.getByText('Chargement…')).toHaveCount(0);
  const roleLine = page.getByText(roleName, { exact: true }).locator('..');
  await expect(roleLine.getByText('0 habilitation(s), donné par 1 groupe(s)')).toBeVisible();
  await expect(roleLine.getByRole('button', { name: `Supprimer ${roleName}` })).toBeDisabled();

  // Léa, whom Paul's token puts there, receives it; read again after
  // reloading.
  const added = await page.request.patch(
    `${SCIM}/Groups/${groupId}`,
    asProvider(paulToken, {
      schemas: [PATCH_SCHEMA],
      Operations: [{ op: 'add', path: 'members', value: [{ value: idOf(LEA) }] }],
    }),
  );
  expect(added.status()).toBe(200);
  await openTab(page);
  await expect(card.getByText('2 membre(s)')).toBeVisible();
  await expect(card.getByText(label)).toBeVisible();
  await expect(card.getByText('— reçu par 1 membre(s) sur 2')).toBeVisible();
  await card.getByRole('button', { name: 'Voir les membres' }).click();
  await expect(memberRow(card, LEA).getByText(label, { exact: true })).toBeVisible();
  await expect(memberRow(card, LUCAS).getByText(`Ne reçoit pas : ${label}`)).toBeVisible();
  await noError(page);

  // Léa's habilitation says the group gives it, and is not withdrawn alone.
  const habilitation = `${label} (groupe « ${GROUP} »)`;
  await manageLea(page);
  const held = habilitations(page)
    .getByRole('listitem')
    .filter({ hasText: '— se retire dans « Groupes du fournisseur d’identité »' });
  await expect(held).toContainText(habilitation);
  await expect(held.getByRole('button')).toHaveCount(0);

  // A group Paul is in is only read.
  const theirs = groupCard(page, DIRECTION);
  await expect(theirs.getByText('Vous en êtes membre')).toBeVisible();
  await expect(
    theirs.getByText('Vous êtes membre de ce groupe : un autre administrateur règle ses rôles.'),
  ).toBeVisible();
  await expect(theirs.getByRole('button', { name: 'Associer le rôle' })).toHaveCount(0);

  // Withdrawn after a confirmation: Léa no longer holds it.
  page.once('dialog', (dialog) => void dialog.accept());
  await card.getByRole('button', { name: `Retirer ${label} du groupe ${GROUP}` }).click();
  await expect(card.getByText('Ce groupe ne donne aucun rôle.')).toBeVisible();
  await openTab(page);
  await expect(card.getByText('Ce groupe ne donne aucun rôle.')).toBeVisible();
  await manageLea(page);
  const panel = habilitations(page);
  await expect(
    panel
      .getByRole('listitem')
      .filter({ hasText: /^Collaborateur/ })
      .first(),
  ).toBeVisible();
  await expect(panel.getByRole('listitem').filter({ hasText: habilitation })).toHaveCount(0);
  await noError(page);

  // Hugo, who does not grant roles, sees the tokens, not the groups.
  await openTab(hugo);
  await expect(hugo.getByRole('heading', { name: 'Provisionnement SCIM' })).toBeVisible();
  await expect(hugo.getByRole('heading', { name: SECTION })).toHaveCount(0);
  expect((await hugo.request.get(GROUPS)).status()).toBe(403);
  await noError(hugo);
});

test('a group cut to its most recent members says so', async ({ page }) => {
  await openAdmin(page, TAB);
  made.paul = page;
  const directory = (await (await page.request.get('/api/admin/users')).json()) as Directory;
  const lea = directory.users.find((u) => u.email === LEA)?.id ?? '';
  const token = await makeToken(page, `Entra ${MARK}`);
  const created = await page.request.post(
    `${SCIM}/Groups`,
    asProvider(token, {
      schemas: [GROUP_SCHEMA],
      displayName: GROUP,
      members: [{ value: lea }],
    }),
  );
  expect(created.status()).toBe(201);
  const groupId = ((await created.json()) as { id: string }).id;
  const cutNote = 'Seuls les 200 derniers membres ajoutés sont montrés.';

  // Whole: nothing said of a cut.
  await openTab(page);
  const card = groupCard(page, GROUP);
  await card.getByRole('button', { name: 'Voir les membres' }).click();
  await expect(memberRow(card, LEA)).toBeVisible();
  await expect(card.getByRole('note').filter({ hasText: 'derniers membres' })).toHaveCount(0);

  // Cut, as the API says it: the note says older members are left out.
  await page.route(
    (url) => url.pathname === `${GROUPS}/${groupId}/members`,
    async (route) => {
      const response = await route.fetch();
      const body = (await response.json()) as ScimGroupMembers;
      await route.fulfill({ response, json: { ...body, cutAt: 200 } satisfies ScimGroupMembers });
    },
  );
  await openTab(page);
  await card.getByRole('button', { name: 'Voir les membres' }).click();
  await expect(memberRow(card, LEA)).toBeVisible();
  await expect(card.getByRole('note').filter({ hasText: cutNote })).toBeVisible();
  await noError(page);
});

// The catalogue of connectors (ADR-248), from end to end:
// - the administration opens it from « Connecteurs », finds an application
//   by its name or its category, and reads how each is authorized;
// - the tests' application, served by the end-to-end API on 4115 and 4116
//   (`e2e_server`), is added in one click: the platform registers its own
//   client there, the connector is declared for each person, its card
//   lists it and the catalogue marks it added;
// - Marc then authorizes it for himself from « Mon compte ».
// - The risk its server declares of its tool is proposed when the
//   administrator tests it, taken in one click and saved (ADR-250).
// The connector added is deleted, even when the test fails.
import type { CatalogConnectorAddition, ConnectorCatalog } from '../lib/api/contract';
import { cardWith, deleteConnectorsNamed, openAdmin } from './support/admin';
import { demo, expect, noError, signIn, test } from './support/fixtures';
import { connectorNamed } from './support/oauth';

const APPLICATION = 'Classeur d’essai';
const KEY = 'classeur-essai';
const TOOL = 'mcp_classeur_search_procedures';

test.afterEach(async ({ page }) => {
  // 401 or 403: the test never signed in, or not as an administrator, so
  // added nothing; any other failure is said.
  await deleteConnectorsNamed(page, [APPLICATION], [401, 403]);
});

test('an application of the catalogue is added in one click', async ({ page, newContext }) => {
  await openAdmin(page, 'Connecteurs');
  await page.getByRole('button', { name: 'Ajouter une application' }).click();
  const catalog = page.getByRole('region', { name: 'Catalogue d’applications' });
  await expect(catalog.getByRole('listitem', { name: 'GitHub' })).toBeVisible();

  // Found by its name, or by its category.
  const search = catalog.getByLabel('Rechercher');
  await search.fill('notion');
  await expect(catalog.getByRole('listitem')).toHaveCount(1);
  await expect(catalog.getByRole('listitem', { name: 'Notion' })).toBeVisible();
  await search.fill('');
  await catalog.getByLabel('Catégorie').selectOption({ label: 'Paiement et finance' });
  await expect(catalog.getByRole('listitem', { name: 'GitHub' })).toHaveCount(0);
  await expect(
    catalog
      .getByRole('listitem', { name: 'Stripe' })
      .getByText('Un jeton à créer chez l’éditeur, qui sert à toute l’entreprise.'),
  ).toBeVisible();

  // The tests' application: nothing to type, each person links their own.
  await catalog.getByLabel('Catégorie').selectOption({ label: 'Fichiers' });
  const item = catalog.getByRole('listitem', { name: APPLICATION });
  await expect(
    item.getByText('Rien à saisir : chaque personne relie son propre compte.'),
  ).toBeVisible();
  await item.getByRole('button', { name: `Ajouter ${APPLICATION}` }).click();
  await expect(item.getByText(/^À savoir :/)).toBeVisible();
  await item.getByRole('button', { name: 'Confirmer l’ajout' }).click();
  await expect(
    item.getByText(
      `${APPLICATION} est ajoutée : chaque personne la relie à son compte depuis « Mon compte ».`,
    ),
  ).toBeVisible();
  await expect(item.getByText('Ajoutée', { exact: true })).toBeVisible();
  await expect(item.getByRole('button', { name: `Ajouter ${APPLICATION}` })).toHaveCount(0);

  // As the API recorded it: the server, the platform's own client, for
  // each person; marked added in the catalogue.
  const added = await connectorNamed(page, APPLICATION);
  expect(added?.mcp?.url).toBe('http://127.0.0.1:4116/mcp');
  expect(added?.mcp?.oauth?.registered).toBe(true);
  expect(added?.mcp?.oauth?.perPerson).toBe(true);
  const read = await page.request.get('/api/admin/connector-catalog');
  expect(read.status()).toBe(200);
  const catalogue = (await read.json()) as ConnectorCatalog;
  expect(catalogue.applications.find((a) => a.key === KEY)?.added).toBe(added?.id);
  await page.getByRole('button', { name: 'Fermer le catalogue' }).click();
  const card = cardWith(page, APPLICATION, 'Supprimer');
  await expect(card.getByText('Chaque personne l’autorise', { exact: true })).toBeVisible();
  await noError(page);

  // Marc authorizes it for himself, there and back with its server.
  const marc = await (await newContext()).newPage();
  await signIn(marc, demo.marc);
  await marc.goto('/account');
  const row = marc.getByRole('region', { name: APPLICATION });
  await row.getByRole('button', { name: 'Autoriser', exact: true }).click();
  await expect(
    marc.getByText(/^Serveur autorisé : l’assistant l’utilise désormais pour vous/),
  ).toBeVisible();
  await expect(row.getByText('Autorisé', { exact: true })).toBeVisible();
  await noError(marc);
});

test('the risk its server declares of a tool is proposed, then saved', async ({ page }) => {
  await openAdmin(page, 'Connecteurs');
  const added = await page.request.post('/api/admin/connector-catalog/additions', {
    headers: { 'X-Mimorya-Request': '1' },
    data: { key: KEY } satisfies CatalogConnectorAddition,
  });
  expect(added.status()).toBe(201);

  // Its test goes with the administrator's own authorization.
  await page.goto('/account');
  const row = page.getByRole('region', { name: APPLICATION });
  await row.getByRole('button', { name: 'Autoriser', exact: true }).click();
  await expect(row.getByText('Autorisé', { exact: true })).toBeVisible();
  await openAdmin(page, 'Connecteurs');
  const card = cardWith(page, APPLICATION, 'Supprimer');
  await card.getByRole('button', { name: 'Tester la connexion' }).click();

  // The server says its tool only reads: proposed, not in force yet.
  const risk = card.getByLabel(`Risque de ${TOOL}`);
  await expect(risk).toHaveValue('write');
  await expect(
    card.getByText('Proposé : « Lecture », le serveur déclare que cet outil ne fait que lire.'),
  ).toBeVisible();
  await expect(
    card.getByText(/proposé pour 1 outil\(s\), dont 1 moins strict\(s\)\. Il ne s’applique/),
  ).toBeVisible();
  await card.getByRole('button', { name: 'Reprendre les risques proposés' }).click();
  await expect(risk).toHaveValue('read');
  await expect(card.getByText(/^Proposé :/)).toHaveCount(0);
  await card.getByRole('button', { name: 'Enregistrer les règles des outils' }).click();
  await expect(card.getByRole('button', { name: 'Enregistrer les règles des outils' })).toHaveCount(
    0,
  );

  // As the API recorded it.
  const saved = await connectorNamed(page, APPLICATION);
  expect(saved?.toolPolicies[TOOL]?.risk).toBe('read');
  await noError(page);
});

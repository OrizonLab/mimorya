// The conversations' welcome suggests the company's skills from the
// catalogue (ADR-236): Paul adds « compte-rendu-reunion », and Marc's welcome
// suggests its request first, then the demo's first one, the memory's last;
// picked, it fills the message. Retired, the skill suggests nothing more,
// read again after a reload. Whatever happens, the skill is gone afterwards.
// A welcome the API fails to answer suggests the platform's requests alone,
// though a skill is active.
import type { Created, SkillList } from '../lib/api/contract';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const NAME = 'compte-rendu-reunion';
const SUGGESTION = 'Rédige le compte rendu de ma réunion à partir de ces notes : …';
const ANALYSIS = /^Analyse les comptes rendus des interventions/;
const SECOND = 'Quelles interventions sont encore en cours et pourquoi ?';
const MEMORY = 'Retiens que je préfère des synthèses courtes, sous forme de tableau.';
const WRITE = { 'X-Mimorya-Request': '1' };

test.afterEach(async ({ page }) => {
  const listed = await page.request.get('/api/admin/skills');
  // Paul never signed in on this page: nothing was added. Any other answer
  // fails the test, which could leave the skill active for the next files.
  if (listed.status() === 401) return;
  expect(listed.status()).toBe(200);
  const { skills } = (await listed.json()) as SkillList;
  for (const skill of skills.filter((s) => s.name === NAME)) {
    if (skill.status === 'active') {
      await page.request.delete(`/api/admin/skills/${skill.id}/activation`, { headers: WRITE });
    }
    const deleted = await page.request.delete(`/api/admin/skills/${skill.id}`, { headers: WRITE });
    expect(deleted.status()).toBe(200);
  }
});

test('the company’s skills from the catalogue are suggested first', async ({
  page,
  newContext,
}) => {
  await signIn(page, demo.paul);
  const added = await page.request.post('/api/admin/skill-catalog/additions', {
    headers: WRITE,
    data: { pack: 'tous-metiers', skill: NAME },
  });
  expect(added.status()).toBe(201);
  const { id } = (await added.json()) as Created;

  const marc = await (await newContext()).newPage();
  await signIn(marc, demo.marc);
  const suggestions = marc.getByRole('group', { name: 'Suggestions' }).getByRole('button');
  await expect(suggestions).toHaveText([SUGGESTION, ANALYSIS, MEMORY]);
  await suggestions.first().click();
  await expect(marc.getByLabel('Votre message')).toHaveValue(SUGGESTION);

  // Retired, the demo's own come back, read again after a reload.
  const retired = await page.request.delete(`/api/admin/skills/${id}/activation`, {
    headers: WRITE,
  });
  expect(retired.status()).toBe(200);
  await marc.reload();
  await expect(suggestions).toHaveText([ANALYSIS, SECOND, MEMORY]);
  await noError(marc);
});

test('a welcome the API fails to answer suggests the platform’s requests', async ({
  page,
  newContext,
}) => {
  // A skill active, so that only the failure can explain the platform's.
  await signIn(page, demo.paul);
  const added = await page.request.post('/api/admin/skill-catalog/additions', {
    headers: WRITE,
    data: { pack: 'tous-metiers', skill: NAME },
  });
  expect(added.status()).toBe(201);

  const marc = await (await newContext()).newPage();
  await marc.route('**/api/welcome', (route) =>
    route.fulfill({
      status: 503,
      json: { error: { code: 'unavailable', message: 'Service indisponible' } },
    }),
  );
  await signIn(marc, demo.marc);
  const suggestions = marc.getByRole('group', { name: 'Suggestions' }).getByRole('button');
  await expect(suggestions).toHaveText([ANALYSIS, SECOND, MEMORY]);
  await noError(marc);
});

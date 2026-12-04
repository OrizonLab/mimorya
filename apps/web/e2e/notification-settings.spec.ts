// The e-mails each person chooses to receive (ADR-094): Emma stops those
// telling of her missions' end from « Mon compte », read back once the
// page is reloaded, the others still received; the monthly report of the
// « Bilan » is not hers to ask for. Claire, who reads the company's
// « Bilan », asks for it (ADR-247), on a telephone. Whatever happens, both
// are left with what they had. Which notices follow the choice is tested on
// the API (`crates/api/tests/notification_settings.rs`,
// `crates/api/tests/value_report_mail.rs`).
import type { Page } from '@playwright/test';
import type { NotificationChoices, NotificationSettings } from '../lib/api/contract';
import { demo, expect, noError, signIn, test } from './support/fixtures';

const WRITE = { 'X-Mimorya-Request': '1' };
const ENDS = 'La fin de mes missions';
const APPROVALS = 'Les demandes qui attendent ma décision';
const OWN_RUNS = 'Mes tâches planifiées, missions et déclencheurs qui attendent ma validation';
const REPORT = 'Le rapport mensuel du bilan';
/** What everyone receives until they choose otherwise. */
const DEFAULT = {
  approvals: true,
  ownRuns: true,
  missionEnds: true,
  monthlyReport: false,
} satisfies NotificationSettings;

/** Who the test signed in, for its cleanup. */
const left: { emma?: Page; claire?: Page } = {};

test.afterEach(async () => {
  for (const page of [left.emma, left.claire]) {
    if (page) {
      const all = await page.request.put('/api/account/notifications', {
        headers: WRITE,
        data: DEFAULT,
      });
      expect(all.status()).toBe(200);
    }
  }
  left.emma = undefined;
  left.claire = undefined;
});

test('one chooses the e-mails one receives', async ({ page }) => {
  await signIn(page, demo.emma);
  left.emma = page;
  await page.goto('/account');
  const form = page.getByRole('form', { name: 'E-mails reçus' });
  for (const kind of [APPROVALS, OWN_RUNS, ENDS]) {
    await expect(form.getByRole('checkbox', { name: kind })).toBeChecked();
  }
  // Without the right to read the company's « Bilan ».
  await expect(form.getByRole('checkbox', { name: REPORT })).toHaveCount(0);
  await expect(form.getByRole('button', { name: 'Enregistrer' })).toBeDisabled();
  await form.getByRole('checkbox', { name: ENDS }).uncheck();
  const saved = page.waitForResponse(
    (response) =>
      response.url().endsWith('/api/account/notifications') &&
      response.request().method() === 'PUT',
  );
  await form.getByRole('button', { name: 'Enregistrer' }).click();
  expect((await saved).status()).toBe(200);
  await expect(form.getByRole('status')).toHaveText('Choix enregistré.');
  await expect(form.getByRole('button', { name: 'Enregistrer' })).toBeDisabled();

  // Read back from the API once the page is reloaded.
  await page.reload();
  await expect(form.getByRole('checkbox', { name: ENDS })).not.toBeChecked();
  await expect(form.getByRole('checkbox', { name: APPROVALS })).toBeChecked();
  await expect(form.getByRole('checkbox', { name: OWN_RUNS })).toBeChecked();
  const read = await page.request.get('/api/account/notifications');
  expect((await read.json()) as NotificationChoices).toEqual({
    approvals: true,
    ownRuns: true,
    missionEnds: false,
    monthlyReport: false,
    monthlyReportOffered: false,
  });
  await noError(page);
});

test('who reads the company’s « Bilan » asks for its monthly report, on a telephone', async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await signIn(page, demo.claire);
  left.claire = page;
  await page.goto('/account');
  const form = page.getByRole('form', { name: 'E-mails reçus' });
  const report = form.getByRole('checkbox', { name: REPORT });
  // Off unless asked for.
  await expect(report).not.toBeChecked();
  await expect(form.getByText('Aucun contenu de conversation.', { exact: false })).toBeVisible();
  await report.check();
  await form.getByRole('button', { name: 'Enregistrer' }).click();
  await expect(form.getByRole('status')).toHaveText('Choix enregistré.');

  await page.reload();
  await expect(form.getByRole('checkbox', { name: REPORT })).toBeChecked();
  await expect(form.getByRole('checkbox', { name: ENDS })).toBeChecked();
  const read = await page.request.get('/api/account/notifications');
  expect((await read.json()) as NotificationChoices).toEqual({
    ...DEFAULT,
    monthlyReport: true,
    monthlyReportOffered: true,
  });
  // Nothing wider than the telephone's screen.
  const width = await page.evaluate(() => document.documentElement.scrollWidth);
  expect(width).toBeLessThanOrEqual(390);
  await noError(page);
});

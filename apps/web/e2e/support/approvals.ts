import type { Page } from '@playwright/test';
import type { ApprovalList, ApprovalVerdict, ConversationDetail } from '../../lib/api/contract';
import { expect } from './fixtures';

/**
 * Refuses the validations the page's user may still decide: a run a test
 * left waiting (it failed before deciding) ends refused. Nothing to do when
 * the page signed nobody in.
 */
export async function refuseWaiting(page: Page) {
  await refuseWhere(page, () => true);
}

/**
 * Refuses the validations the runs of one conversation still wait for,
 * leaving those of the user's other conversations as they are: the run of
 * Marc's the server left interrupted waits for its own test.
 */
export async function refuseWaitingIn(page: Page, conversationId: string) {
  const detail = await page.request.get(`/api/conversations/${conversationId}`);
  if (detail.status() !== 200) return;
  const { runs } = (await detail.json()) as ConversationDetail;
  const own = new Set(runs.map((run) => run.id));
  await refuseWhere(page, (runId) => own.has(runId));
}

async function refuseWhere(page: Page, chosen: (runId: string) => boolean) {
  const approvals = await page.request.get('/api/approvals');
  if (approvals.status() !== 200) return;
  const { approvals: waiting } = (await approvals.json()) as ApprovalList;
  for (const approval of waiting.filter((a) => a.canDecide && chosen(a.runId))) {
    const refused = await page.request.post(`/api/approvals/${approval.id}/decision`, {
      headers: { 'X-Mimorya-Request': '1' },
      data: { approved: false } satisfies ApprovalVerdict,
    });
    expect(refused.status()).toBe(200);
  }
}

import type { Page } from '@playwright/test';
import { expect } from './fixtures';

/**
 * Opens a tab of « Automatisations » as a person does (ADR-229): the menu's
 * entry, then the tab, marked as the current page.
 */
export async function openAutomation(
  page: Page,
  tab: 'Missions' | 'Tâches planifiées' | 'Déclencheurs',
) {
  const menu = page.getByRole('navigation', { name: 'Navigation principale' });
  await menu.getByRole('link', { name: 'Automatisations' }).click();
  const tabs = page.getByRole('navigation', { name: 'Automatisations' });
  await tabs.getByRole('link', { name: tab, exact: true }).click();
  await expect(tabs.getByRole('link', { name: tab, exact: true })).toHaveAttribute(
    'aria-current',
    'page',
  );
}

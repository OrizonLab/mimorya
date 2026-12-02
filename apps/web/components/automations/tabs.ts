import type { Me } from '@/lib/api';

/** What decides who sees a tab, beyond their rights. */
export interface TabReader {
  me: Me;
  /** Whether they still own triggers, though they may lose the right to make them. */
  ownsTriggers: boolean;
}

/** A tab of « Automatisations » (ADR-229): its address, name and who sees it. */
export interface AutomationTab {
  href: string;
  label: string;
  visible: (reader: TabReader) => boolean;
}

export const AUTOMATION_TABS: AutomationTab[] = [
  {
    href: '/automations/missions',
    label: 'Missions',
    visible: ({ me }) => me.permissions.includes('mission:read'),
  },
  { href: '/automations/scheduled-tasks', label: 'Tâches planifiées', visible: () => true },
  {
    href: '/automations/triggers',
    label: 'Déclencheurs',
    // Who lost the right keeps the tab while they own some: to stop them.
    visible: ({ me, ownsTriggers }) => me.permissions.includes('hook:manage') || ownsTriggers,
  },
];

/** The tabs `reader` sees, in order. */
export function visibleAutomationTabs(reader: TabReader): AutomationTab[] {
  return AUTOMATION_TABS.filter((tab) => tab.visible(reader));
}

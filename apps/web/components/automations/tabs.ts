import type { Me } from '@/lib/api';

/** A tab of « Automatisations » (ADR-229): its address, name and who sees it. */
export interface AutomationTab {
  href: string;
  label: string;
  visible: (me: Me) => boolean;
}

export const AUTOMATION_TABS: AutomationTab[] = [
  {
    href: '/automations/missions',
    label: 'Missions',
    visible: (me) => me.permissions.includes('mission:read'),
  },
  { href: '/automations/scheduled-tasks', label: 'Tâches planifiées', visible: () => true },
  {
    href: '/automations/triggers',
    label: 'Déclencheurs',
    visible: (me) => me.permissions.includes('hook:manage'),
  },
];

/** The tabs `me` sees, in order. */
export function visibleAutomationTabs(me: Me): AutomationTab[] {
  return AUTOMATION_TABS.filter((tab) => tab.visible(me));
}

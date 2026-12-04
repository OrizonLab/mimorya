import {
  BookOpen,
  CheckCircle2,
  FileText,
  History,
  MessageSquare,
  Settings,
  TrendingUp,
  Workflow,
} from 'lucide-react';
import { visibleAdminSections } from '@/lib/admin-sections';
import type { Me } from '@/lib/api';

export interface NavItem {
  href: string;
  label: string;
  icon: typeof MessageSquare;
  visible?: (me: Me) => boolean;
}

/**
 * The menu (ADR-229): eight entries, the automations gathered under one,
 * what the assistant did under « Historique », what it brought the company
 * under « Bilan » for who holds `value:read` (ADR-246).
 */
export const NAV_ITEMS: NavItem[] = [
  { href: '/chat', label: 'Conversations', icon: MessageSquare },
  { href: '/approvals', label: 'Validations', icon: CheckCircle2 },
  { href: '/automations', label: 'Automatisations', icon: Workflow },
  { href: '/history', label: 'Historique', icon: History },
  { href: '/memory', label: 'Mémoire', icon: BookOpen },
  {
    href: '/documents',
    label: 'Documents',
    icon: FileText,
    visible: (me) => me.permissions.includes('document:read'),
  },
  {
    href: '/value',
    label: 'Bilan',
    icon: TrendingUp,
    visible: (me) => me.permissions.includes('value:read'),
  },
  {
    href: '/admin',
    label: 'Administration',
    icon: Settings,
    visible: (me) => visibleAdminSections(me.permissions).length > 0,
  },
];

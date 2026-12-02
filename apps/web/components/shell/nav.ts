import {
  BookOpen,
  CheckCircle2,
  FileText,
  History,
  MessageSquare,
  Settings,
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
 * The menu (ADR-229): seven entries, the automations gathered under one,
 * what the assistant did under « Historique ».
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
    href: '/admin',
    label: 'Administration',
    icon: Settings,
    visible: (me) => visibleAdminSections(me.permissions).length > 0,
  },
];

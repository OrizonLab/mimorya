'use client';

import { useEffect, useState, type ComponentType } from 'react';
import {
  AdvancedAlerts,
  ApprovalRoutingTab,
  AuditTab,
  AUTHORIZATION_RETURN,
  ConnectorsTab,
  IdentityProvidersTab,
  KnowledgeSharesTab,
  LlmTab,
  OrganizationTab,
  PoliciesTab,
  RegisterTab,
  RetentionTab,
  RolesTab,
  SkillsTab,
  TabBar,
  UsageTab,
  UsersTab,
} from '@/components/admin';
import { Button, EmptyState, ErrorNote, PageHeader } from '@/components/ui';
import {
  choosesAdminView,
  shownAdminSections,
  visibleAdminSections,
  type AdminSectionKey,
} from '@/lib/admin-sections';
import { api, useAction, type InterfaceSettings } from '@/lib/api';
import { useMe } from '@/lib/me-context';
import { useSyncedState } from '@/lib/use-synced-state';

const SECTION_VIEWS: Record<AdminSectionKey, ComponentType> = {
  org: OrganizationTab,
  users: UsersTab,
  roles: RolesTab,
  policies: PoliciesTab,
  approvalRouting: ApprovalRoutingTab,
  knowledgeShares: KnowledgeSharesTab,
  audit: AuditTab,
  usage: UsageTab,
  llm: LlmTab,
  identityProviders: IdentityProvidersTab,
  retention: RetentionTab,
  register: RegisterTab,
  connectors: ConnectorsTab,
  skills: SkillsTab,
};

export default function AdminPage() {
  const me = useMe();
  const visible = visibleAdminSections(me.permissions);
  // The simple view, unless the person chose the advanced one (ADR-231).
  // Taken again when the profile, read anew at each navigation, says otherwise.
  const [advanced, setAdvanced] = useSyncedState(me.advancedAdministration);
  const [active, setActive] = useState<AdminSectionKey | null>(null);
  // An advanced tab an alert led to, shown beside the simple ones.
  const [opened, setOpened] = useState<AdminSectionKey | null>(null);
  const action = useAction();
  const [focused, setFocused] = useState<AdminSectionKey | null>(null);
  useEffect(() => {
    if (focused === null) return;
    document.getElementById(`admin-tab-${focused}`)?.focus();
    setFocused(null);
  }, [focused]);
  // Back from an MCP server's authorization server (ADR-171): its tab says
  // how it went.
  useEffect(() => {
    if (new URLSearchParams(window.location.search).has(AUTHORIZATION_RETURN)) {
      setActive('connectors');
    }
  }, []);
  const sections = shownAdminSections(visible, me.permissions, advanced, opened);
  const hidden = visible.filter((s) => !sections.includes(s));
  const both = choosesAdminView(visible, me.permissions);
  const current = sections.find((s) => s.key === active) ?? sections[0];
  const View = current ? SECTION_VIEWS[current.key] : null;

  async function choose(next: boolean) {
    const saved = await action.run(() =>
      api.put('/account/interface', {
        advancedAdministration: next,
      } satisfies InterfaceSettings),
    );
    if (saved) {
      setAdvanced(next);
      setOpened(null);
    }
  }

  return (
    <div className="mx-auto w-full max-w-6xl px-4 py-8">
      <PageHeader
        title="Administration"
        description={
          advanced || !both
            ? 'Tous les réglages de votre entreprise que vos permissions vous ouvrent.'
            : 'L’essentiel pour régler votre entreprise : son organisation, ses comptes, son modèle d’IA, ses connecteurs, ses compétences et sa consommation.'
        }
        actions={
          both && (
            <Button
              variant="secondary"
              loading={action.pending}
              onClick={() => void choose(!advanced)}
            >
              {advanced ? 'Revenir à l’administration simple' : 'Afficher l’administration avancée'}
            </Button>
          )
        }
      />
      {action.error && <ErrorNote message={action.error} />}
      {hidden.length > 0 && (
        <AdvancedAlerts
          hidden={hidden}
          onOpen={(section) => {
            setOpened(section);
            setActive(section);
            // Its alert gone with the tab shown, the focus goes to the tab.
            setFocused(section);
          }}
        />
      )}
      <TabBar tabs={sections} active={current?.key} onSelect={setActive} />
      {View ? <View /> : <EmptyState title="Aucun écran d’administration accessible" />}
    </div>
  );
}

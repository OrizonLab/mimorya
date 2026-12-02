/**
 * Administration sections and the permissions that open each one, any of
 * them: the audit log's, to read it or to export it (ADR-182). The simple
 * view shows those a small company sets up first; the advanced view, every
 * one (ADR-231).
 */
export const ADMIN_SECTIONS = [
  { key: 'org', label: 'Organisation', permissions: ['org:read'], simple: true },
  { key: 'users', label: 'Utilisateurs', permissions: ['user:read'], simple: true },
  { key: 'roles', label: 'Rôles', permissions: ['role:manage'], simple: false },
  {
    key: 'policies',
    label: 'Politiques d’accès',
    permissions: ['policy:manage'],
    simple: false,
  },
  {
    key: 'approvalRouting',
    label: 'Circuit de validation',
    permissions: ['policy:manage'],
    simple: false,
  },
  {
    key: 'knowledgeShares',
    label: 'Partage de connaissances',
    permissions: ['policy:manage'],
    simple: false,
  },
  {
    key: 'audit',
    label: 'Journal d’audit',
    permissions: ['audit:read', 'audit:export'],
    simple: false,
  },
  { key: 'usage', label: 'Consommation', permissions: ['usage:read'], simple: true },
  { key: 'llm', label: 'Modèle d’IA', permissions: ['settings:manage'], simple: true },
  {
    key: 'identityProviders',
    label: 'Connexion',
    permissions: ['settings:manage'],
    simple: false,
  },
  {
    key: 'retention',
    label: 'Conservation des données',
    permissions: ['retention:manage'],
    simple: false,
  },
  {
    key: 'register',
    label: 'Registre des traitements',
    permissions: ['compliance:read'],
    simple: false,
  },
  { key: 'connectors', label: 'Connecteurs', permissions: ['connector:manage'], simple: true },
  { key: 'skills', label: 'Compétences', permissions: ['skill:manage'], simple: true },
] as const;

export type AdminSectionKey = (typeof ADMIN_SECTIONS)[number]['key'];
export type AdminSection = (typeof ADMIN_SECTIONS)[number];

/** Sections the user may open; the API enforces the same permissions. */
export function visibleAdminSections(permissions: readonly string[]) {
  return ADMIN_SECTIONS.filter((s) =>
    (s.permissions as readonly string[]).some((p) => permissions.includes(p)),
  );
}

/**
 * The sections shown: those of the simple view, unless the person chose
 * the advanced one or sees none of them (a data protection officer sees
 * theirs directly); `opened` beside them, when an alert led to it.
 */
export function shownAdminSections(
  visible: readonly AdminSection[],
  advanced: boolean,
  opened: AdminSectionKey | null,
): readonly AdminSection[] {
  const simple = visible.filter((s) => s.simple);
  if (advanced || simple.length === 0) return visible;
  return visible.filter((s) => s.simple || s.key === opened);
}

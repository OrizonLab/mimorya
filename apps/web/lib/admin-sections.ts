/**
 * Administration sections and the permissions that open each one, any of
 * them: the audit log's, to read it or to export it (ADR-182). The simple
 * view shows those a small company sets up first; the advanced view, every
 * one (ADR-231).
 */
export const ADMIN_SECTIONS = [
  { key: 'org', label: 'Organisation', permissions: ['org:read'], simple: true },
  { key: 'users', label: 'Utilisateurs', permissions: ['user:read'], simple: true },
  { key: 'llm', label: 'Modèle d’IA', permissions: ['settings:manage'], simple: true },
  { key: 'connectors', label: 'Connecteurs', permissions: ['connector:manage'], simple: true },
  { key: 'skills', label: 'Compétences', permissions: ['skill:manage'], simple: true },
  { key: 'usage', label: 'Consommation', permissions: ['usage:read'], simple: true },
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
 * What administers the simple view's tabs: the directory every collaborator
 * reads (`org:read`, `user:read`) does not, its management does.
 */
const SIMPLE_ADMINISTRATION: readonly string[] = [
  'org:manage',
  'user:manage',
  'user:erase',
  'settings:manage',
  'connector:manage',
  'skill:manage',
  'usage:read',
];

/**
 * Whether the person chooses between the two views: they administer
 * something of the simple view and see an advanced tab besides. A data
 * protection officer, who administers none of the simple view, sees every
 * tab of theirs directly.
 */
export function choosesAdminView(
  visible: readonly AdminSection[],
  permissions: readonly string[],
): boolean {
  return (
    permissions.some((p) => SIMPLE_ADMINISTRATION.includes(p)) && visible.some((s) => !s.simple)
  );
}

/**
 * The sections shown: those of the simple view, unless the person chose
 * the advanced one or has no choice to make; `opened` beside them, when an
 * alert led to it.
 */
export function shownAdminSections(
  visible: readonly AdminSection[],
  permissions: readonly string[],
  advanced: boolean,
  opened: AdminSectionKey | null,
): readonly AdminSection[] {
  if (advanced || !choosesAdminView(visible, permissions)) return visible;
  return visible.filter((s) => s.simple || s.key === opened);
}

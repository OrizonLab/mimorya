/** French labels of the statuses and levels shown in the interface. */
import type { ToneLabel } from '@/components/ui';
import type {
  AccountStatus,
  AgentProfile,
  CaseOutcomeView,
  DeliveryOutcome,
  DocumentKind,
  DocumentType,
  EvaluationStatus,
  MissionStatus,
  OccurrenceOutcome,
  OrgUnitType,
  ProposalStatus,
  RetentionUnitName,
  RouterRoute,
  RouterRoutes,
  Sensitivity,
  SkillStatus,
  SkillVersionStatus,
  ToolRisk,
  UsageKind,
  UsageRole,
} from '@/lib/api';

export const RISK_LABELS: Record<ToolRisk, ToneLabel> = {
  read: { label: 'Lecture', tone: 'neutral' },
  draft: { label: 'Brouillon', tone: 'accent' },
  write: { label: 'Modification', tone: 'warn' },
  external: { label: 'Impact externe', tone: 'danger' },
  irreversible: { label: 'Irréversible', tone: 'danger' },
};

export const RUN_STATUS: Record<string, ToneLabel> = {
  queued: { label: 'En file', tone: 'neutral' },
  running: { label: 'En cours', tone: 'accent' },
  awaiting_approval: { label: 'Validation requise', tone: 'warn' },
  completed: { label: 'Terminée', tone: 'ok' },
  failed: { label: 'Échec', tone: 'danger' },
  cancelled: { label: 'Annulée', tone: 'neutral' },
};

export const APPROVAL_STATUS: Record<string, ToneLabel> = {
  pending: { label: 'En attente', tone: 'warn' },
  approved: { label: 'Validée', tone: 'ok' },
  rejected: { label: 'Refusée', tone: 'danger' },
  expired: { label: 'Expirée', tone: 'neutral' },
  cancelled: { label: 'Annulée', tone: 'neutral' },
};

export const TOOL_STATUS: Record<string, ToneLabel> = {
  succeeded: { label: 'Réussi', tone: 'ok' },
  failed: { label: 'Échec', tone: 'danger' },
  denied: { label: 'Refusé', tone: 'danger' },
  awaiting_approval: { label: 'Validation demandée', tone: 'warn' },
  rejected: { label: 'Rejeté', tone: 'neutral' },
};

export const AUTONOMY_LABELS: Record<string, string> = {
  read_only: 'Lecture seule',
  propose: 'Proposition',
  execute_with_approval: 'Exécution après validation',
  autonomous_limited: 'Autonomie limitée',
};

/** The sensitivities, from the least to the most protected. */
export const SENSITIVITIES: Sensitivity[] = ['public', 'internal', 'confidential', 'restricted'];

export const CLEARANCE_LABELS: Record<Sensitivity, string> = {
  public: 'Public',
  internal: 'Interne',
  confidential: 'Confidentiel',
  restricted: 'Restreint',
};

export const ACCOUNT_STATUS: Record<AccountStatus, ToneLabel> = {
  active: { label: 'Actif', tone: 'ok' },
  invited: { label: 'Invité', tone: 'neutral' },
  disabled: { label: 'Désactivé', tone: 'danger' },
};

export const SKILL_STATUS: Record<SkillStatus, ToneLabel> = {
  draft: { label: 'Brouillon', tone: 'neutral' },
  active: { label: 'Active', tone: 'ok' },
  retired: { label: 'Retirée', tone: 'neutral' },
};

export const SKILL_VERSION_STATUS: Record<SkillVersionStatus, ToneLabel> = {
  draft: { label: 'Brouillon', tone: 'neutral' },
  candidate: { label: 'Proposée', tone: 'accent' },
  active: { label: 'Active', tone: 'ok' },
  rejected: { label: 'Rejetée', tone: 'warn' },
  retired: { label: 'Retirée', tone: 'neutral' },
};

/** Where a proposed allow policy stands (ADR-168). */
export const PROPOSAL_STATUS: Record<ProposalStatus, ToneLabel> = {
  pending: { label: 'En attente', tone: 'accent' },
  approved: { label: 'Approuvée', tone: 'ok' },
  rejected: { label: 'Refusée', tone: 'warn' },
  withdrawn: { label: 'Retirée', tone: 'neutral' },
  expired: { label: 'Expirée', tone: 'neutral' },
};

export const EVALUATION_STATUS: Record<EvaluationStatus, ToneLabel> = {
  queued: { label: 'En file', tone: 'neutral' },
  running: { label: 'En cours', tone: 'accent' },
  completed: { label: 'Terminée', tone: 'ok' },
  failed: { label: 'Échouée', tone: 'danger' },
};

export const CASE_OUTCOME: Record<CaseOutcomeView, ToneLabel> = {
  passed: { label: 'Réussi', tone: 'ok' },
  failed: { label: 'Manqué', tone: 'danger' },
  error: { label: 'En erreur', tone: 'warn' },
};

export const UNIT_TYPES: Record<OrgUnitType, string> = {
  company: 'Entreprise',
  site: 'Établissement',
  direction: 'Direction',
  department: 'Département',
  service: 'Service',
  team: 'Équipe',
};

/** Permission groups, by the resource before the colon (`planning:apply`). */
export const PERMISSION_GROUPS: Record<string, string> = {
  agent: 'Assistant',
  hook: 'Déclencheurs',
  org: 'Organisation',
  user: 'Comptes',
  role: 'Rôles',
  policy: 'Politiques d’accès',
  memory: 'Mémoire',
  document: 'Documents',
  mission: 'Missions',
  approval: 'Validations',
  skill: 'Compétences',
  connector: 'Connecteurs',
  audit: 'Audit',
  settings: 'Paramètres',
  usage: 'Consommation',
  retention: 'Conservation des données',
  compliance: 'Conformité',
  intervention: 'Interventions',
  planning: 'Planning',
};

/** Identity providers a company can declare (ADR-063). */
export const IDENTITY_PROVIDER_KINDS: Record<string, string> = {
  microsoft: 'Microsoft 365 (Entra ID)',
  google: 'Google Workspace',
  oidc: 'OpenID Connect (Okta, Keycloak…)',
  saml: 'SAML 2.0 (AD FS, Okta, Shibboleth…)',
};

/** Model providers a company can choose (ADR-024). */
export const LLM_PROVIDERS: Record<string, string> = {
  anthropic: 'Anthropic (Claude)',
  openai: 'OpenAI',
  openrouter: 'OpenRouter',
  gemini: 'Google Gemini',
  ollama: 'Ollama (serveur de l’exploitant)',
  openai_compatible: 'Compatible OpenAI (serveur de l’exploitant)',
};

/** Embedding providers a company may choose (ADR-074). */
export const EMBEDDING_PROVIDERS: Record<string, string> = {
  mistral: 'Mistral AI',
  openai: 'OpenAI',
  ollama: 'Ollama (serveur de l’exploitant)',
  openai_compatible: 'Compatible OpenAI (serveur de l’exploitant)',
};

/** What became of a scheduled task's last occurrence (ADR-080). */
export const OCCURRENCE_OUTCOME: Record<OccurrenceOutcome, ToneLabel> = {
  started: { label: 'Lancée', tone: 'ok' },
  still_running: { label: 'Précédente non terminée', tone: 'warn' },
  missed: { label: 'Non rattrapée', tone: 'neutral' },
  refused: { label: 'Refusée', tone: 'danger' },
  failed: { label: 'Échec', tone: 'danger' },
};

/** What became of an inbound hook's last delivery (ADR-109). */
export const DELIVERY_OUTCOME: Record<DeliveryOutcome, ToneLabel> = {
  started: { label: 'Lancé', tone: 'ok' },
  limited: { label: 'Limite horaire atteinte', tone: 'warn' },
  refused: { label: 'Refusé', tone: 'danger' },
  failed: { label: 'Échec', tone: 'danger' },
};

/** How a mission stands (ADR-089). */
export const MISSION_STATUS: Record<MissionStatus, ToneLabel> = {
  in_progress: { label: 'En cours', tone: 'accent' },
  awaiting_approval: { label: 'En attente de validation', tone: 'warn' },
  done: { label: 'Terminée', tone: 'ok' },
  failed: { label: 'Inachevée', tone: 'danger' },
  cancelled: { label: 'Arrêtée', tone: 'neutral' },
};

/** What a deposited document is (ADR-095). */
export const DOCUMENT_KINDS: Record<DocumentKind, string> = {
  pdf: 'PDF',
  docx: 'Word',
  markdown: 'Markdown',
  text: 'Texte',
};

/** A document's type, as a person sets it or the decision service
 * proposes it (ADR-213, D4). */
export const DOCUMENT_TYPES: Record<DocumentType, string> = {
  contract: 'Contrat',
  invoice: 'Facture',
  quote: 'Devis',
  procedure: 'Procédure',
  minutes: 'Compte rendu',
  report: 'Rapport',
  letter: 'Courrier',
  technical_sheet: 'Fiche technique',
  other: 'Autre',
};

/** Who works a run: the agent, or one of its sub-agents (ADR-098). */
export const AGENT_PROFILES: Record<AgentProfile, string> = {
  main: 'Assistant principal',
  research: 'Recherche',
  analysis: 'Analyse',
  planning: 'Planification',
  quality: 'Contrôle qualité',
};

/**
 * What a permission of a linked account lets the agent do, said to the
 * person who grants it: Microsoft 365's (ADR-120) and Google Workspace's,
 * named in full (ADR-124); another permission is shown by its name.
 */
export const ACCOUNT_PERMISSIONS: Record<string, string> = {
  'Mail.Read': 'lire vos e-mails',
  'Calendars.Read': 'lire votre agenda',
  'Mail.Send': 'envoyer des e-mails en votre nom',
  'Calendars.ReadWrite': 'écrire dans votre agenda',
  'https://www.googleapis.com/auth/gmail.readonly': 'lire vos e-mails',
  'https://www.googleapis.com/auth/calendar.readonly': 'lire votre agenda',
  'https://www.googleapis.com/auth/gmail.send': 'envoyer des e-mails en votre nom',
  'https://www.googleapis.com/auth/calendar.events': 'écrire dans votre agenda',
};

/**
 * Where a person links an account of each type (ADR-118, ADR-124): the
 * provider who asks their consent, and its product.
 */
export const ACCOUNT_PROVIDERS: Record<string, { provider: string; product: string }> = {
  microsoft365: { provider: 'Microsoft', product: 'Microsoft 365' },
  google_workspace: { provider: 'Google', product: 'Google Workspace' },
};

/** The services a conversation can be held in (ADR-127, ADR-128, ADR-135, ADR-140). */
export const GATEWAY_LABELS: Record<string, string> = {
  slack: 'Slack',
  telegram: 'Telegram',
  teams: 'Teams',
};

/** The name of the service `gateway`, as stored if it has no label. */
export function gatewayLabel(gateway: string): string {
  return GATEWAY_LABELS[gateway] ?? gateway;
}

/** The units of a retention duration (ADR-196): one, and more than one. */
export const RETENTION_UNITS: Record<RetentionUnitName, { one: string; many: string }> = {
  months: { one: 'mois', many: 'mois' },
  days: { one: 'jour', many: 'jours' },
};

/** The role of a model call in the consumption (ADR-207). */
export const USAGE_ROLE_LABELS: Record<UsageRole, string> = {
  main: 'Modèle principal',
  escalation: 'Escalade',
  classification: 'Classement',
  advisor: 'Conseiller',
  review: 'Contrôle des réponses',
  decision: 'Décision',
};

/** The model a run of a kind starts with, while the router is on (ADR-207). */
export const ROUTER_ROUTE_LABELS: Record<RouterRoute, string> = {
  main: 'Modèle principal',
  escalation: 'Modèle d’escalade',
  classification: 'Selon un classement de la demande',
};

/** The kinds of run the router's rules tell apart. */
export const RUN_KIND_LABELS: Record<keyof RouterRoutes, string> = {
  conversation: 'Conversations',
  mission: 'Missions',
  scheduledTask: 'Tâches planifiées',
  hook: 'Déclencheurs',
};

/** What a use that is not a model call was. */
export const USAGE_KIND_LABELS: Record<Exclude<UsageKind, 'llm'>, string> = {
  embedding: 'Recherche par le sens',
  tool: 'Outil',
};

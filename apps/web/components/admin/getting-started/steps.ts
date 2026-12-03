import type { AdminSectionKey } from '@/lib/admin-sections';
import type { GettingStartedStepView } from '@/lib/api';

/** What each step of the « Mise en route » asks, and the tab where it is taken (ADR-237). */
export const STEPS: Record<
  GettingStartedStepView,
  { title: string; text: string; section: AdminSectionKey }
> = {
  model: {
    title: 'Choisir le modèle d’IA',
    text: 'Sans modèle, l’assistant ne peut pas répondre à vos collaborateurs.',
    section: 'llm',
  },
  organization: {
    title: 'Décrire votre organisation',
    text: 'Ajoutez vos services ou vos équipes sous l’entreprise : les droits et les validations les suivent.',
    section: 'org',
  },
  accounts: {
    title: 'Inviter vos collaborateurs',
    text: 'Créez leurs comptes ou envoyez-leur une invitation par e-mail.',
    section: 'users',
  },
  secondAdministrator: {
    title: 'Nommer un second administrateur',
    text: 'Donnez le rôle « Administrateur technique » à une personne de confiance : seul un autre administrateur peut modifier votre compte ou débloquer votre second facteur.',
    section: 'users',
  },
  skills: {
    title: 'Ajouter une compétence',
    text: 'Le catalogue propose des méthodes prêtes à l’emploi pour votre métier.',
    section: 'skills',
  },
  connectors: {
    title: 'Brancher un outil',
    text: 'Un connecteur donne à l’assistant accès à vos outils : messagerie, agenda, logiciel métier.',
    section: 'connectors',
  },
};

/**
 * The permissions that take a step, held somewhere: the API says which
 * steps are the reader's; this only spares its request to whoever holds
 * none of them.
 */
export const STEP_PERMISSIONS: readonly string[] = [
  'settings:manage',
  'org:manage',
  'user:manage',
  'role:manage',
  'skill:manage',
  'connector:manage',
];

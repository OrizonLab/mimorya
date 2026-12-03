import Link from 'next/link';
import { ErrorNote } from '@/components/ui';
import { useCan, useMe } from '@/lib/me-context';
import { SuggestionButtons, WelcomeSuggestions } from './welcome-suggestions';

/**
 * The demo company's: they name its fictional interventions. As many as the
 * places the company's skills may take first (ADR-236).
 */
const DEMO_REQUESTS = [
  'Analyse les comptes rendus des interventions de cette semaine, identifie les interventions non terminées, prépare une synthèse et propose un planning de suivi pour mon équipe.',
  'Quelles interventions sont encore en cours et pourquoi ?',
];

/** Any other company's: none needs a connector, a document or data of its own (ADR-227). */
const REQUESTS = [
  'Aide-moi à rédiger un e-mail clair pour annoncer un changement d’organisation à mon équipe.',
  'Prépare l’ordre du jour d’une réunion d’une heure pour lancer un nouveau projet, avec les décisions à prendre.',
];

/** Last on every welcome: what no skill covers, the assistant's memory. */
const MEMORY = 'Retiens que je préfère des synthèses courtes, sous forme de tableau.';

/** Greeting and suggested requests shown before the first message. */
export function Welcome({ onPick }: { onPick: (text: string) => void }) {
  const me = useMe();
  const mayConverse = useCan('agent:use');
  // Who may set the model is led to it (ADR-237); the API decides.
  const setsModel = useCan('settings:manage');
  const requests = me.tenant.demo ? DEMO_REQUESTS : REQUESTS;
  return (
    <div className="py-8">
      <h1 className="text-2xl font-semibold tracking-tight">
        Bonjour {me.user.displayName.split(' ')[0]},
      </h1>
      <p className="mt-2 text-muted">
        Confiez-moi une analyse, une synthèse ou une tâche. J’agis avec vos droits et je vous
        demande votre accord avant toute action sensible.
      </p>
      {/* Not an error: a right the person does not hold, said plainly. */}
      {!mayConverse && (
        <p className="mt-4 rounded-lg bg-surface-2 px-3 py-2 text-sm text-muted">
          Vous n’avez pas le droit de converser avec l’assistant : demandez-le à votre
          administrateur.
        </p>
      )}
      {mayConverse && !me.assistant.available && (
        <div className="mt-4">
          <ErrorNote message="Aucun modèle d’IA n’est disponible pour votre entreprise : les conversations sont désactivées. Un administrateur le configure dans « Administration > Modèle d’IA »." />
          {setsModel && (
            <Link
              href="/admin?tab=llm"
              className="mt-2 inline-block text-sm font-medium text-accent underline"
            >
              Choisir le modèle d’IA
            </Link>
          )}
        </div>
      )}
      {/* The company's skills are read only for whoever may converse (ADR-236). */}
      {mayConverse ? (
        <WelcomeSuggestions requests={requests} last={MEMORY} onPick={onPick} />
      ) : (
        <SuggestionButtons suggestions={[...requests, MEMORY]} onPick={onPick} />
      )}
    </div>
  );
}

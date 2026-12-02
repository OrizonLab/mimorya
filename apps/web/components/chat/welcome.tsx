import { ErrorNote } from '@/components/ui';
import { useCan, useMe } from '@/lib/me-context';

/** The demo company's: they name its fictional interventions. */
const DEMO_SUGGESTIONS = [
  'Analyse les comptes rendus des interventions de cette semaine, identifie les interventions non terminées, prépare une synthèse et propose un planning de suivi pour mon équipe.',
  'Quelles interventions sont encore en cours et pourquoi ?',
  'Retiens que je préfère des synthèses courtes, sous forme de tableau.',
];

/** Any other company's: none needs a connector, a document or data of its own (ADR-227). */
const SUGGESTIONS = [
  'Aide-moi à rédiger un e-mail clair pour annoncer un changement d’organisation à mon équipe.',
  'Prépare l’ordre du jour d’une réunion d’une heure pour lancer un nouveau projet, avec les décisions à prendre.',
  'Retiens que je préfère des synthèses courtes, sous forme de tableau.',
];

/** Greeting and suggested requests shown before the first message. */
export function Welcome({ onPick }: { onPick: (text: string) => void }) {
  const me = useMe();
  const mayConverse = useCan('agent:use');
  const suggestions = me.tenant.demo ? DEMO_SUGGESTIONS : SUGGESTIONS;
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
        </div>
      )}
      <div className="mt-6 grid gap-2">
        {suggestions.map((s) => (
          <button
            key={s}
            type="button"
            onClick={() => onPick(s)}
            className="rounded-xl border border-line bg-surface px-4 py-3 text-left text-sm hover:border-accent"
          >
            {s}
          </button>
        ))}
      </div>
    </div>
  );
}

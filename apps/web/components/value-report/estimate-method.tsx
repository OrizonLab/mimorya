import type { ValueReport } from '@/lib/api';
import { formatNumber } from '@/lib/format';

/**
 * How the time saved is estimated (ADR-245, ADR-246), a click away from
 * the figures: the rule, then where this period's estimates come from. A
 * native disclosure, reached and opened with the keyboard.
 */
export function EstimateMethod({ report, own }: { report: ValueReport; own: boolean }) {
  const { current } = report;
  const without = current.answerable - current.estimatedByAnswer - current.estimatedBySkill;
  return (
    <details className="max-w-3xl text-sm">
      <summary className="w-fit cursor-pointer rounded text-accent hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
        Comment le temps gagné est-il estimé ?
      </summary>
      <div className="mt-2 flex flex-col gap-2 text-muted">
        <p>
          Les heures gagnées sont une estimation. Pour chaque demande terminée sans échec ni action
          refusée, on retient la réponse de la personne à « Cette réponse vous a-t-elle fait gagner
          du temps ? » ; sans réponse, le temps que l’administrateur a donné à la compétence
          utilisée ; sinon, rien. Une demande qui a échoué, qui a été arrêtée ou dont une action a
          été refusée ne compte aucun temps. Une mission ou une tâche planifiée compte comme ses
          demandes.
        </p>
        <p>
          Sur cette période, {formatNumber(current.answerable)} demandes pouvaient compter :{' '}
          {formatNumber(current.estimatedByAnswer)} d’après la réponse de la personne,{' '}
          {formatNumber(current.estimatedBySkill)} d’après le temps de leur compétence,{' '}
          {formatNumber(Math.max(without, 0))} sans estimation, comptées zéro.
        </p>
        <p>
          Le coût de l’IA est le montant que paie l’entreprise, en dollars : il n’est pas converti
          en euros. Sur sa propre clé, c’est une estimation à partir des prix publics des modèles,
          ou de ceux que donne l’exploitant, les modèles non tarifés comptant pour 0 ; sur le modèle
          de la plateforme, le montant refacturé par l’exploitant.
          {own
            ? ' Il compte ici les appels faits pour vos seules demandes.'
            : report.hourlyCostEuros === null
              ? ' Sans coût horaire moyen, saisi dans l’onglet « Consommation » de l’administration, le temps gagné reste en heures.'
              : ' La valeur en euros applique aux heures le coût horaire moyen chargé saisi dans l’onglet « Consommation » de l’administration.'}
        </p>
        <p>Rien n’est lu dans le contenu des conversations.</p>
      </div>
    </details>
  );
}

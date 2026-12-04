import { Cell, DataTable } from '@/components/ui';
import type { ValueUnit } from '@/lib/api';
import { formatHours, formatNumber } from '@/lib/format';

/** Who « Autres » gathers. */
export const OTHERS = 'Autres';

/**
 * The company's figures by unit (ADR-246), by name, « Autres » last: a
 * unit where fewer than `minPeople` people had a request handled over the period
 * is told there, with the people without a unit; « Autres » holds that many
 * people or none, unless it is the whole company. Two units of the same
 * name are told by their path. Listed, never ranked, and never by person.
 */
export function UnitTable({ units, minPeople }: { units: ValueUnit[]; minPeople: number }) {
  return (
    <section aria-labelledby="value-units" className="flex flex-col gap-2">
      <h2 id="value-units" className="font-medium">
        Par unité
      </h2>
      <p className="text-sm text-muted">
        Une unité où moins de {minPeople} personnes ont eu une demande traitée sur la période est
        comptée dans « {OTHERS} », avec les personnes sans unité. « {OTHERS} » réunit au moins{' '}
        {minPeople} personnes ou aucune : sinon, la plus petite unité y est ajoutée, et quand il
        n’en reste aucune, « {OTHERS} » est toute l’entreprise, comme les chiffres du haut. Deux
        unités de même nom sont désignées par leur place dans l’organigramme.
      </p>
      {units.length === 0 ? (
        <p className="text-sm">Aucune demande sur cette période.</p>
      ) : (
        <DataTable
          columns={[
            'Unité',
            'Personnes actives',
            'Demandes traitées',
            'Heures gagnées (estimation)',
          ]}
        >
          {units.map((unit) => (
            <tr key={unit.id ?? OTHERS}>
              <Cell>{unit.name ?? OTHERS}</Cell>
              <Cell>{formatNumber(unit.people)}</Cell>
              <Cell>{formatNumber(unit.requests)}</Cell>
              <Cell>{formatHours(unit.minutesSaved)}</Cell>
            </tr>
          ))}
        </DataTable>
      )}
    </section>
  );
}

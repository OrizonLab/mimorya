import { Cell, DataTable } from '@/components/ui';
import type { ValueSkill } from '@/lib/api';
import { formatHours, formatNumber } from '@/lib/format';

/**
 * The skills the requests used most, each request counted under the one
 * that gave it its time (ADR-245). In the company's « Bilan », only those
 * `minPeople` people or more had a request handled with over the period
 * (ADR-246), so that no line stands for one person; in one's own
 * (`minPeople` null), all.
 */
export function SkillTable({
  skills,
  minPeople,
}: {
  skills: ValueSkill[];
  minPeople: number | null;
}) {
  return (
    <section aria-labelledby="value-skills" className="flex flex-col gap-2">
      <h2 id="value-skills" className="font-medium">
        Compétences les plus utilisées
      </h2>
      {minPeople !== null && (
        <p className="text-sm text-muted">
          Une compétence que moins de {minPeople} personnes ont utilisée dans une demande traitée
          sur la période n’est pas listée ; ses demandes restent comptées dans les totaux.
        </p>
      )}
      {skills.length === 0 ? (
        <p className="text-sm">
          {minPeople === null
            ? 'Aucune compétence utilisée sur cette période.'
            : `Aucune compétence utilisée par ${minPeople} personnes au moins sur cette période.`}
        </p>
      ) : (
        <DataTable columns={['Compétence', 'Demandes traitées', 'Heures gagnées (estimation)']}>
          {skills.map((skill) => (
            <tr key={skill.name}>
              <Cell className="break-all">{skill.name}</Cell>
              <Cell>{formatNumber(skill.requests)}</Cell>
              <Cell>{formatHours(skill.minutesSaved)}</Cell>
            </tr>
          ))}
        </DataTable>
      )}
    </section>
  );
}

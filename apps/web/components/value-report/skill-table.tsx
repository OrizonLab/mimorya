import { Cell, DataTable } from '@/components/ui';
import type { ValueSkill } from '@/lib/api';
import { formatHours, formatNumber } from '@/lib/format';

/** The skills the requests used most, each request counted under the one
 * that gave it its time (ADR-245). */
export function SkillTable({ skills }: { skills: ValueSkill[] }) {
  return (
    <section aria-labelledby="value-skills" className="flex flex-col gap-2">
      <h2 id="value-skills" className="font-medium">
        Compétences les plus utilisées
      </h2>
      {skills.length === 0 ? (
        <p className="text-sm">Aucune compétence utilisée sur cette période.</p>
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

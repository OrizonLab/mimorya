'use client';

import { Plus } from 'lucide-react';
import { useState } from 'react';
import { Button, Card, EmptyState, Loaded } from '@/components/ui';
import { useApiData, type SkillCatalog, type SkillList } from '@/lib/api';
import { CatalogSection } from './catalog-section';
import { ProposalsWaiting } from './proposals-waiting';
import { SkillCard } from './skill-card';
import { SkillForm } from './skill-form';

/**
 * The company's skills: written here, made active, retired (ADR-052); the
 * agent's proposals read and decided here too (ADR-100, ADR-101).
 */
export function SkillsTab() {
  const state = useApiData<SkillList>('/admin/skills');
  const catalog = useApiData<SkillCatalog>('/admin/skill-catalog');
  // A skill added, retired or deleted changes what the catalogue says of it.
  const reload = () => {
    state.reload();
    catalog.reload();
  };
  const [creating, setCreating] = useState(false);
  const [open, setOpen] = useState<string | null>(null);
  return (
    <Loaded state={state}>
      {(data) => (
        <div className="flex flex-col gap-4">
          <ProposalsWaiting skills={data.skills} />
          {creating ? (
            <Card className="p-4">
              <p className="mb-3 font-medium">Nouvelle compétence</p>
              <SkillForm
                onDone={(changed) => {
                  setCreating(false);
                  if (changed) reload();
                }}
              />
            </Card>
          ) : (
            <div>
              <Button variant="secondary" onClick={() => setCreating(true)}>
                <Plus className="size-4" aria-hidden /> Nouvelle compétence
              </Button>
            </div>
          )}
          {data.skills.length === 0 ? (
            <EmptyState title="Aucune compétence">
              Ajoutez-en une du catalogue ci-dessous, ou écrivez la vôtre.
            </EmptyState>
          ) : (
            data.skills.map((skill) => (
              <SkillCard
                key={skill.id}
                skill={skill}
                open={open === skill.id}
                onOpen={(on) => setOpen(on ? skill.id : null)}
                onChanged={reload}
              />
            ))
          )}
          <CatalogSection state={catalog} onChanged={reload} />
          <p className="text-xs text-muted">
            Une compétence est une procédure que l’assistant charge avant une tâche qu’elle couvre.
            Elle n’atteint aucun échange tant qu’aucune de ses versions n’est active ; une version
            écrite ne change plus, et une version plus ancienne peut redevenir active. Une
            compétence ne peut ni étendre les droits de l’assistant ni lui éviter une validation.
            L’assistant peut aussi en proposer, une fois leur texte validé par la personne qu’il
            sert : une proposition attend ici d’être activée ou rejetée.
          </p>
        </div>
      )}
    </Loaded>
  );
}

'use client';

import { ChevronDown, ChevronRight, Clock, Pencil, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { Badge, Button, Card, ErrorNote, LabelBadge } from '@/components/ui';
import { api, useAction, type SkillView } from '@/lib/api';
import { formatMinutes } from '@/lib/format';
import { SKILL_STATUS } from '@/lib/labels';
import { DescriptionForm } from './description-form';
import { SkillVersions } from './skill-versions';
import { TimeSavedForm } from './time-saved-form';

/** One skill: its state, and its versions once opened. */
export function SkillCard({
  skill,
  open,
  onOpen,
  onChanged,
}: {
  skill: SkillView;
  open: boolean;
  onOpen: (open: boolean) => void;
  onChanged: () => void;
}) {
  // The form open under the skill, if any.
  const [editing, setEditing] = useState<'description' | 'time' | null>(null);
  const action = useAction();
  const active = skill.status === 'active';

  function done(changed: boolean) {
    setEditing(null);
    if (changed) onChanged();
  }

  async function retire() {
    if (!window.confirm(`Retirer « ${skill.name} » ? L’assistant ne la verra plus.`)) return;
    if (await action.run(() => api.delete(`/admin/skills/${skill.id}/activation`))) onChanged();
  }

  async function remove() {
    if (!window.confirm(`Supprimer « ${skill.name} » et toutes ses versions ?`)) return;
    if (await action.run(() => api.delete(`/admin/skills/${skill.id}`))) onChanged();
  }

  return (
    <Card className="p-4">
      <div className="flex flex-wrap items-center gap-2">
        <Button
          variant="ghost"
          className="px-1 py-0.5"
          aria-expanded={open}
          onClick={() => onOpen(!open)}
        >
          {open ? (
            <ChevronDown className="size-4" aria-hidden />
          ) : (
            <ChevronRight className="size-4" aria-hidden />
          )}
          <span className="font-mono text-sm">{skill.name}</span>
        </Button>
        <LabelBadge labels={SKILL_STATUS} value={skill.status} />
        {skill.activeVersion !== null && <Badge tone="ok">v{skill.activeVersion} active</Badge>}
        {skill.latestVersion !== null && skill.latestVersion !== skill.activeVersion && (
          <Badge>dernière : v{skill.latestVersion}</Badge>
        )}
        {skill.proposals > 0 && (
          <Badge tone="accent">
            {skill.proposals} proposition{skill.proposals > 1 ? 's' : ''} à relire
          </Badge>
        )}
        <Badge>
          {skill.minutesSaved !== null
            ? `Temps gagné : ${formatMinutes(skill.minutesSaved)} par utilisation`
            : 'Temps gagné non saisi'}
        </Badge>
        <span className="ml-auto flex gap-1">
          <Button variant="ghost" className="px-2 py-1" onClick={() => setEditing('time')}>
            <Clock className="size-3.5" aria-hidden />
            <span className="sr-only">Modifier le temps gagné par {skill.name}</span>
          </Button>
          <Button variant="ghost" className="px-2 py-1" onClick={() => setEditing('description')}>
            <Pencil className="size-3.5" aria-hidden />
            <span className="sr-only">Modifier la description de {skill.name}</span>
          </Button>
          {active ? (
            <Button variant="ghost" className="px-2 py-1" onClick={retire} loading={action.pending}>
              Retirer
            </Button>
          ) : (
            <Button variant="ghost" className="px-2 py-1" onClick={remove} loading={action.pending}>
              <Trash2 className="size-3.5" aria-hidden />
              <span className="sr-only">Supprimer {skill.name}</span>
            </Button>
          )}
        </span>
      </div>
      {editing === 'description' ? (
        <DescriptionForm skill={skill} onDone={done} />
      ) : (
        <p className="mt-1 text-sm text-muted">{skill.description}</p>
      )}
      {editing === 'time' && <TimeSavedForm skill={skill} onDone={done} />}
      {action.error && <ErrorNote message={action.error} />}
      {open && <SkillVersions skill={skill} onChanged={onChanged} />}
    </Card>
  );
}

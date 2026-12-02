'use client';

import { readerTimeZone, TaskCard, TaskForm, type TaskDraft } from '@/components/scheduled-tasks';
import { TabIntro } from '@/components/automations';
import { Card, EmptyState, Loaded } from '@/components/ui';
import { api, useApiData, type NewScheduledTask, type ScheduledTaskList } from '@/lib/api';
import { useCan } from '@/lib/me-context';

/** A new task: weekdays at 8:00, in the reader's time zone. */
function blank(): TaskDraft {
  return {
    title: '',
    instruction: '',
    weekdays: [1, 2, 3, 4, 5],
    time: '08:00',
    timeZone: readerTimeZone(),
  };
}

export default function ScheduledTasksPage() {
  const state = useApiData<ScheduledTaskList>('/scheduled-tasks');
  const mayUseAgent = useCan('agent:use');

  async function create(draft: TaskDraft) {
    await api.post('/scheduled-tasks', {
      title: draft.title,
      instruction: draft.instruction,
      weekdays: draft.weekdays,
      time: draft.time,
      timeZone: draft.timeZone,
    } satisfies NewScheduledTask);
    state.reload();
  }

  return (
    <>
      <TabIntro
        description="Faites traiter une demande par l’assistant les jours et à l’heure que vous choisissez, par exemple un point chaque lundi matin."
        help={
          <>
            <p>
              Chaque occurrence part dans une nouvelle conversation, avec vos droits au moment où
              elle part. Ce qui demande votre accord vous attend dans « Validations ».
            </p>
            <p>
              Une occurrence manquée pendant un arrêt du serveur part à son retour, si elle a moins
              d’une heure de retard.
            </p>
          </>
        }
      />
      <Loaded state={state}>
        {({ tasks, maxTasks }) => (
          <>
            <section aria-labelledby="new-task" className="mb-6">
              <Card className="flex flex-col gap-3 p-4">
                <h2 id="new-task" className="font-medium">
                  Nouvelle tâche
                </h2>
                {!mayUseAgent ? (
                  <p className="text-sm text-muted">
                    Vous n’avez pas le droit d’utiliser l’assistant : vous ne pouvez pas planifier
                    de tâche.
                  </p>
                ) : tasks.length >= maxTasks ? (
                  <p className="text-sm text-muted">
                    Vous avez {maxTasks} tâches planifiées, le maximum : supprimez-en une d’abord.
                  </p>
                ) : (
                  <TaskForm initial={blank()} submitLabel="Planifier" clearOnSave onSave={create} />
                )}
              </Card>
            </section>
            {tasks.length === 0 ? (
              <EmptyState title="Aucune tâche planifiée" />
            ) : (
              <div className="flex flex-col gap-3">
                {tasks.map((task) => (
                  <TaskCard key={task.id} task={task} onChanged={state.reload} />
                ))}
              </div>
            )}
          </>
        )}
      </Loaded>
    </>
  );
}

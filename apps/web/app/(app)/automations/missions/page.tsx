'use client';

import { TabIntro } from '@/components/automations';
import { MissionCard, MissionForm, underWay } from '@/components/missions';
import { Card, EmptyState, Loaded } from '@/components/ui';
import { useApiData, type MissionList } from '@/lib/api';
import { useCan } from '@/lib/me-context';
import { useRefreshWhile } from '@/lib/use-refresh-while';

/** How often the list is read again while a mission is under way. */
const REFRESH_MS = 10_000;

export default function MissionsPage() {
  const state = useApiData<MissionList>('/missions');
  const mayCreate = useCan('mission:create');
  const mayUseAgent = useCan('agent:use');
  const mayEntrust = mayCreate && mayUseAgent;
  const going = state.data?.missions.some(underWay) ?? false;
  // At its limit, the reader learns it before writing a mission (the API checks anyway).
  const full =
    state.data !== null && state.data.missions.filter(underWay).length >= state.data.maxUnderWay;
  const reload = state.reload;

  // Its stages go on in the background: the list follows them.
  useRefreshWhile(going && !state.loading, reload, REFRESH_MS);

  return (
    <>
      <TabIntro
        description="Confiez à l’assistant un travail trop long pour une seule réponse : il l’avance étape par étape, pendant que vous faites autre chose."
        help={
          <>
            <p>
              Chaque étape a un budget limité. À la fin de chacune, l’assistant écrit un point
              d’étape dont repart la suivante, et sa réponse finale est relue au regard de vos
              critères de réussite.
            </p>
            <p>
              Il agit avec vos droits au moment de chaque étape. Ce qui demande votre accord vous
              attend dans « Validations ».
            </p>
          </>
        }
      />
      <section aria-labelledby="new-mission" className="mb-6">
        <Card className="flex flex-col gap-3 p-4">
          <h2 id="new-mission" className="font-medium">
            Nouvelle mission
          </h2>
          {!mayEntrust ? (
            <p className="text-sm text-muted">
              Vous n’avez pas le droit de confier des missions à l’assistant.
            </p>
          ) : full ? (
            <p className="text-sm text-muted">
              Vous avez déjà {state.data?.maxUnderWay} missions en cours : attendez la fin de l’une
              d’elles, ou arrêtez-la.
            </p>
          ) : (
            <MissionForm onEntrusted={reload} />
          )}
        </Card>
      </section>
      <Loaded state={state}>
        {({ missions }) =>
          missions.length === 0 ? (
            <EmptyState title="Aucune mission" />
          ) : (
            <div className="flex flex-col gap-3">
              {missions.map((mission) => (
                <MissionCard key={mission.id} mission={mission} onChanged={reload} />
              ))}
            </div>
          )
        }
      </Loaded>
    </>
  );
}

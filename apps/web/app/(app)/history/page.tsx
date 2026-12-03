'use client';

import { RecentRuns } from '@/components/operations';
import { EmptyState, ListCut, Loaded, PageHeader } from '@/components/ui';
import { useApiData, type RunList } from '@/lib/api';

export default function HistoryPage() {
  const state = useApiData<RunList>('/runs');
  return (
    <div className="mx-auto w-full max-w-5xl px-4 py-8">
      <PageHeader
        title="Historique"
        description="Ce que l’assistant a fait pour vous, demande par demande : étapes, outils, validations et coût."
        help={
          <>
            <p>
              Chaque demande à l’assistant apparaît ici, qu’elle vienne d’une conversation, d’une
              automatisation ou d’une messagerie. Ouvrez-en une pour voir ses étapes, les outils
              qu’il a utilisés et ce que chacun a coûté.
            </p>
            <p>Seules vos 50 demandes les plus récentes sont listées.</p>
          </>
        }
      />
      <Loaded state={state}>
        {({ runs, cutAt }) =>
          runs.length === 0 ? (
            <EmptyState title="Rien pour le moment" />
          ) : (
            <div className="flex flex-col gap-2">
              <RecentRuns runs={runs} />
              {cutAt !== null && (
                <ListCut>
                  Seules vos {cutAt} demandes les plus récentes sont listées ; les plus anciennes ne
                  le sont pas.
                </ListCut>
              )}
            </div>
          )
        }
      </Loaded>
    </div>
  );
}

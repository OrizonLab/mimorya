'use client';

import Link from 'next/link';
import { AbsenceSection, ApprovalCard, ApprovalHistory } from '@/components/approvals';
import { EmptyState, ListCut, Loaded, PageHeader } from '@/components/ui';
import { useApiData, type ApprovalDelegations, type ApprovalList } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { useMe } from '@/lib/me-context';

export default function ApprovalsPage() {
  const state = useApiData<ApprovalList>('/approvals?status=all');
  const absence = useApiData<ApprovalDelegations>('/approval-delegation');
  const me = useMe().user.id;

  return (
    <div className="mx-auto w-full max-w-4xl px-4 py-8">
      <PageHeader
        title="Validations"
        description="Les actions que l’assistant veut faire et qui attendent votre accord : validez-les ou refusez-les."
        help={
          <>
            <p>
              Avant d’envoyer un e-mail, de modifier une donnée ou de faire quelque chose
              d’irréversible, l’assistant demande votre accord ici, avec le détail exact de
              l’action. Ce que vous validez part tel quel ; un refus l’arrête.
            </p>
            <p>
              Si vous êtes responsable d’une équipe, vous trouvez aussi ici les actions de ses
              membres qui vous sont confiées. Une demande sans réponse expire au bout de sept jours.
            </p>
          </>
        }
      />
      <Loaded state={absence}>
        {(data) => <AbsenceSection data={data} onChanged={absence.reload} />}
      </Loaded>
      <Loaded state={state}>
        {({ approvals, cutAt }) => {
          const pending = approvals.filter((a) => a.status === 'pending');
          const history = approvals.filter((a) => a.status !== 'pending');
          return (
            <>
              {pending.length === 0 && (
                <EmptyState title="Aucune action en attente de validation" />
              )}
              <div className="flex flex-col gap-3">
                {pending.map((a) => (
                  <div key={a.id}>
                    <ApprovalCard approval={a} onDecided={state.reload} />
                    <p className="mt-1 px-1 text-xs text-muted">
                      Demandée le {formatDate(a.createdAt)} · {a.reason}
                      {/* Past it, the request expires and the agent goes on without the action. */}
                      {a.expiresAt && <> · expire le {formatDate(a.expiresAt)}</>}
                      {/* The run is shown to whom the agent acts for only. */}
                      {a.requestedFor.id === me && (
                        <>
                          {' · '}
                          <Link className="underline" href={`/history/${a.runId}`}>
                            voir la demande
                          </Link>
                        </>
                      )}
                    </p>
                  </div>
                ))}
              </div>
              {history.length > 0 && <ApprovalHistory approvals={history} />}
              {cutAt !== null && (
                <ListCut>
                  Seules les {cutAt} validations les plus récentes sont listées, celles qui
                  attendent une décision d’abord ; les plus anciennes ne le sont pas.
                </ListCut>
              )}
            </>
          );
        }}
      </Loaded>
    </div>
  );
}

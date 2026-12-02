'use client';

import { DocumentLibrary, DocumentUpload } from '@/components/documents';
import { Loaded, PageHeader } from '@/components/ui';
import { useApiData, type DocumentList } from '@/lib/api';

export default function DocumentsPage() {
  const state = useApiData<DocumentList>('/documents');

  return (
    <div className="mx-auto w-full max-w-4xl px-4 py-8">
      <PageHeader
        title="Documents"
        description="Les procédures, notes et chartes que l’assistant lit pour vous répondre."
        help={
          <>
            <p>
              Déposez un PDF, un document Word ou un texte : l’assistant le découpe en passages, les
              retrouve quand une question s’y rapporte et cite ceux dont il se sert.
            </p>
            <p>
              Il ne lit que les documents que vous avez le droit de lire. Une nouvelle version
              remplace l’ancienne pour lui.
            </p>
          </>
        }
      />
      <Loaded state={state}>
        {({ documents, truncated, spaces, quota, maxFileBytes }) => (
          <>
            {spaces.length > 0 && (
              <DocumentUpload
                spaces={spaces}
                quota={quota}
                maxFileBytes={maxFileBytes}
                onDeposited={state.reload}
              />
            )}
            <DocumentLibrary
              documents={documents}
              truncated={truncated}
              maxFileBytes={maxFileBytes}
              onChanged={state.reload}
            />
          </>
        )}
      </Loaded>
    </div>
  );
}

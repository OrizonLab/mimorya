'use client';

import { useState } from 'react';
import {
  MEMORY_SPACES,
  MemoryProposals,
  MemorySpace,
  PersonalMemoryForm,
} from '@/components/memory';
import { ErrorNote, ListCut, Loaded, PageHeader } from '@/components/ui';
import {
  api,
  ApiError,
  useApiData,
  type ManualMemory,
  type MemoryList,
  type MemoryReview,
  type ReviewDecision,
} from '@/lib/api';

export default function MemoryPage() {
  const state = useApiData<MemoryList>('/memory');
  const [error, setError] = useState<string | null>(null);

  /** Runs a change, then reloads the list; returns whether it succeeded. */
  async function change(action: () => Promise<unknown>): Promise<boolean> {
    setError(null);
    try {
      await action();
      state.reload();
      return true;
    } catch (e) {
      setError(e instanceof ApiError ? e.message : 'Action impossible');
      return false;
    }
  }

  const review = (id: string, decision: ReviewDecision) =>
    void change(() => api.post(`/memory/${id}/review`, { decision } satisfies MemoryReview));
  const remove = (id: string) => void change(() => api.delete(`/memory/${id}`));
  const add = (title: string, content: string) =>
    change(() =>
      api.post('/memory', {
        space: 'personal',
        kind: 'preference',
        title,
        content,
      } satisfies ManualMemory),
    );

  return (
    <div className="mx-auto w-full max-w-4xl px-4 py-8">
      <PageHeader
        title="Mémoire"
        description="Ce que l’assistant retient pour vous aider : vous pouvez le lire, l’ajouter ou le supprimer."
        help={
          <>
            <p>
              L’assistant garde ce que vous lui demandez de retenir, et propose parfois une leçon
              tirée d’une demande, que vous acceptez ou non. Il retrouve ces éléments quand ils
              servent à une nouvelle demande.
            </p>
            <p>
              Votre mémoire personnelle n’est lue que pour vous. Celle de votre équipe et de
              l’entreprise est tenue par les personnes qui en ont le droit.
            </p>
          </>
        }
      />
      {error && (
        <div className="mb-4">
          <ErrorNote message={error} />
        </div>
      )}
      <Loaded state={state}>
        {({ items, cutAt }) => {
          const proposals = items.filter((m) => m.status === 'proposed');
          return (
            <>
              {proposals.length > 0 && <MemoryProposals items={proposals} onReview={review} />}
              {MEMORY_SPACES.map((space) => {
                const held = items.filter((m) => m.scope === space.scope && m.status === 'active');
                // Nothing writes the assistant's experience yet (issue #304): shown
                // only when it holds something, not as a space waiting to be filled.
                if (space.scope === 'experience' && held.length === 0) return null;
                return (
                  <MemorySpace key={space.scope} space={space} items={held} onDelete={remove}>
                    {space.scope === 'user' && <PersonalMemoryForm onAdd={add} />}
                  </MemorySpace>
                );
              })}
              {cutAt !== null && (
                <ListCut>
                  Seuls les {cutAt} éléments de mémoire modifiés le plus récemment sont affichés.
                  Les plus anciens ne le sont pas ici, mais l’assistant peut toujours s’en servir.
                </ListCut>
              )}
            </>
          );
        }}
      </Loaded>
    </div>
  );
}

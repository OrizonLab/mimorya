'use client';

import { useState } from 'react';
import { Loaded } from '@/components/ui';
import { useApiData, type LlmView } from '@/lib/api';
import { ConversationModel } from './conversation-model';
import { DecisionSection } from './decision-section';
import { EmbeddingSection } from './embedding-section';
import { EscalationSection } from './escalation-section';
import { EvaluationLimitSection } from './evaluation-limit-section';
import { AdvancedSettings } from './advanced-settings';
import { LessonSection } from './lesson-section';
import { MissionSection } from './mission-section';
import { ModelSupplySection } from './model-supply-section';
import { PresetSection } from './preset-section';
import { ReviewModel } from './review-model';

/** How the operator supplies the company's model (ADR-210), then its
 * level as a preset (ADR-230), and under « Réglages avancés » every model
 * it uses: for its conversations, the platform's or its own, and for
 * reviewing their answers, one apart if it chooses (ADR-108); for
 * searching its memory by meaning, its own if any (ADR-074); whether the
 * first rereads finished conversations for a lesson (ADR-076); how far a
 * mission may go (ADR-093); what the skill evaluations may cost over thirty
 * days (ADR-154); and the stronger model called when needed (ADR-207), and
 * the engine of its decisions (ADR-213). A preset applied, or the
 * conversations' model changed, reads them all again. */
export function LlmTab() {
  // Each section is read again after what may change it, never after its
  // own change, which it reads back itself (its focus kept, ADR-043).
  const [applied, setApplied] = useState(0);
  const [conversations, setConversations] = useState(0);
  const [escalation, setEscalation] = useState(0);
  const [opening, setOpening] = useState(0);
  const others = `${applied}-${conversations}`;
  return (
    <div className="flex flex-col gap-6">
      <ModelSupplySection key={`supply-${others}`} />
      <PresetSection
        key={`preset-${conversations}-${escalation}`}
        onApplied={() => setApplied((n) => n + 1)}
        onCustom={() => setOpening((n) => n + 1)}
      />
      <AdvancedSettings opening={opening}>
        <Models
          key={`models-${applied}`}
          onConversationsChanged={() => setConversations((n) => n + 1)}
        />
        <EscalationSection
          key={`escalation-${others}`}
          onSaved={() => setEscalation((n) => n + 1)}
        />
        <DecisionSection key={`decision-${others}`} />
        <EmbeddingSection />
        <LessonSection />
        <MissionSection />
        <EvaluationLimitSection />
      </AdvancedSettings>
    </div>
  );
}

/** The model of the conversations and the one reviewing their answers, read together. */
function Models({ onConversationsChanged }: { onConversationsChanged: () => void }) {
  const state = useApiData<LlmView>('/admin/llm');
  return (
    <Loaded state={state}>
      {(data) => (
        <div className="flex flex-col gap-6">
          <ConversationModel
            data={data}
            onChanged={() => {
              state.reload();
              onConversationsChanged();
            }}
          />
          <ReviewModel
            data={data}
            onChanged={() => {
              state.reload();
              onConversationsChanged();
            }}
          />
          {!data.secretsAvailable && (
            <p className="text-xs text-muted">
              Ce serveur ne conserve pas de clé (l’exploitant n’a pas configuré la clé maîtresse) :
              seuls les serveurs sans clé de la liste de l’exploitant peuvent être choisis.
            </p>
          )}
          <p className="text-xs text-muted">
            Les échanges de vos conversations sont envoyés au fournisseur choisi : vérifiez qu’il
            convient à vos données (région, conditions de traitement). Le test envoie une courte
            requête, comptée dans la consommation.
          </p>
        </div>
      )}
    </Loaded>
  );
}

'use client';

import { PageHeader } from '@/components/ui';
import { ValueReportScreen } from '@/components/value-report';

export default function ValuePage() {
  return (
    <div className="mx-auto w-full max-w-6xl px-4 py-8">
      <PageHeader
        title="Bilan"
        description="Ce que l’assistant apporte à l’entreprise : demandes traitées, temps gagné estimé et coût de l’IA, par unité."
        help={
          <>
            <p>
              Les chiffres viennent de ce que la plateforme enregistre à la fin de chaque demande et
              de l’avis que chacun donne sur le temps gagné ; rien n’est lu dans le contenu des
              conversations.
            </p>
            <p>
              Ils sont regroupés par unité de l’organigramme : une unité de moins de cinq personnes
              actives sur la période est comptée dans « Autres », qui en réunit cinq au moins, et
              une compétence que moins de cinq personnes ont utilisée dans une demande traitée n’est
              pas listée. Aucune ligne ne nomme une personne ; mais un jour de l’évolution, une
              petite entreprise ou la différence entre deux lectures peuvent ne refléter l’activité
              que de quelques personnes. Chacun voit son propre bilan dans « Mon compte ».
            </p>
            <p>
              Ce bilan porte sur l’activité des équipes : informez votre CSE avant de l’ouvrir à la
              direction.
            </p>
          </>
        }
      />
      <ValueReportScreen own={false} />
    </div>
  );
}

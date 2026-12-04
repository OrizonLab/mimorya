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
              actives sur la période est comptée dans « Autres », qui en réunit cinq au moins. Aucun
              chiffre ne porte sur une personne ; chacun voit le sien dans « Mon compte ».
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

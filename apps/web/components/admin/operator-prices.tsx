'use client';

import { Card } from '@/components/ui';
import type { OperatorModelPrice } from '@/lib/api';

const PER_MTOK = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 3 });

/** The prices the operator gave for the models the platform does not price
 * (ADR-243): what calls to them are counted at. */
export function OperatorPrices({ prices }: { prices: OperatorModelPrice[] }) {
  return (
    <Card className="p-4">
      <p className="text-xs text-muted">Tarifs donnés par l’exploitant</p>
      <ul aria-label="Tarifs donnés par l’exploitant" className="mt-2 flex flex-col gap-1 text-sm">
        {prices.map((price) => (
          <li key={price.model}>
            {price.model} : {PER_MTOK.format(price.inputPerMtok)} $US par million de jetons en
            entrée, {PER_MTOK.format(price.outputPerMtok)} $US en sortie ; cache lu{' '}
            {PER_MTOK.format(price.cacheReadPerMtok)} $US, écrit{' '}
            {PER_MTOK.format(price.cacheWritePerMtok)} $US
          </li>
        ))}
      </ul>
      <p className="mt-1 text-xs text-muted">
        La plateforme connaît les prix d’Anthropic et de Jev. Pour les autres modèles, l’exploitant
        de la plateforme donne ces prix : leurs appels y sont comptés.
      </p>
    </Card>
  );
}

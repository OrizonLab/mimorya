'use client';

import { Field, Select } from '@/components/ui';
import type { AssignmentScope, OrgUnitView } from '@/lib/api';
import { unitOptions } from '../organization/types';

/** Where a role applies, as the administration chooses it. */
export type ScopeChoice = 'tenant' | 'subtree' | 'unit' | 'self';

const SCOPES: Record<ScopeChoice, string> = {
  tenant: 'Toute l’entreprise',
  subtree: 'Une unité et ses sous-unités',
  unit: 'Une unité seule',
  self: 'Ses propres données',
};

/** The scope the API reads from a choice and, for a unit, the unit. */
export function scopeBody(choice: ScopeChoice, orgUnitId: string): AssignmentScope {
  if (choice === 'tenant' || choice === 'self') return { type: choice };
  return { type: 'org_unit', orgUnitId, includeDescendants: choice === 'subtree' };
}

/**
 * The fields that choose where a role applies, and on a unit which one:
 * shared by a grant to an account and a role given by a group (ADR-260).
 */
export function ScopeFields({
  scope,
  onScope,
  orgUnitId,
  onOrgUnit,
  units,
}: {
  scope: ScopeChoice;
  onScope: (scope: ScopeChoice) => void;
  orgUnitId: string;
  onOrgUnit: (orgUnitId: string) => void;
  units: OrgUnitView[];
}) {
  return (
    <>
      <Field label="Périmètre">
        <Select value={scope} onChange={(e) => onScope(e.target.value as ScopeChoice)}>
          {Object.entries(SCOPES).map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </Select>
      </Field>
      {(scope === 'subtree' || scope === 'unit') && (
        <Field label="Unité">
          <Select value={orgUnitId} onChange={(e) => onOrgUnit(e.target.value)}>
            {unitOptions(units).map((o) => (
              <option key={o.id} value={o.id}>
                {o.label}
              </option>
            ))}
          </Select>
        </Field>
      )}
    </>
  );
}

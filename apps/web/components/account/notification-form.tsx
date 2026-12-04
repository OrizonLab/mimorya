'use client';

import { useState, type FormEvent } from 'react';
import { Button, Card, Checkbox, ErrorNote, Loaded } from '@/components/ui';
import {
  api,
  useAction,
  useApiData,
  type NotificationChoices,
  type NotificationSettings,
} from '@/lib/api';
import { useSyncedState } from '@/lib/use-synced-state';

const NOTIFICATIONS = '/account/notifications';

/**
 * Each kind of e-mail one may choose to receive or not, with what it is;
 * the monthly report only to who may read the company's « Bilan »
 * (ADR-247).
 */
const KINDS: { key: keyof NotificationSettings; label: string; detail: string }[] = [
  {
    key: 'approvals',
    label: 'Les demandes qui attendent ma décision',
    detail:
      'Les validations qui m’attendent comme responsable, ou à la place d’un responsable absent, avec la relance la veille de leur échéance ; les compétences que l’assistant propose, si je les administre. Sans cet e-mail, elles vous attendent dans « Validations » ou dans l’onglet « Compétences » ; les validations expirent à leur échéance.',
  },
  {
    key: 'ownRuns',
    label: 'Mes tâches planifiées, missions et déclencheurs qui attendent ma validation',
    detail:
      'Leur demande reste en pause jusqu’à votre décision, que vous trouvez dans leur conversation.',
  },
  {
    key: 'missionEnds',
    label: 'La fin de mes missions',
    detail: 'Menées à bien ou arrêtées inachevées, sauf celles que vous arrêtez vous-même.',
  },
  {
    key: 'monthlyReport',
    label: 'Le rapport mensuel du bilan',
    detail:
      'Le premier jour ouvré du mois, les quatre chiffres du « Bilan » de l’entreprise pour le mois écoulé, comparés au mois d’avant, avec un lien vers l’écran. Aucun contenu de conversation. Envoyé seulement si vous le demandez.',
  },
];

/** The e-mails the signed-in person receives from the platform (ADR-094). */
export function NotificationForm() {
  const state = useApiData<NotificationChoices>(NOTIFICATIONS);
  return (
    <Loaded state={state}>
      {(data) => <NotificationChoiceForm data={data} onSaved={state.reload} />}
    </Loaded>
  );
}

function NotificationChoiceForm({
  data,
  onSaved,
}: {
  data: NotificationChoices;
  onSaved: () => void;
}) {
  // Started again from each reloaded choice (ADR-041).
  const [choice, setChoice] = useSyncedState(data);
  const [done, setDone] = useState(false);
  const action = useAction();
  const kinds = KINDS.filter(({ key }) => key !== 'monthlyReport' || data.monthlyReportOffered);
  const unchanged = kinds.every(({ key }) => choice[key] === data[key]);

  async function submit(event: FormEvent) {
    event.preventDefault();
    setDone(false);
    const body = {
      approvals: choice.approvals,
      ownRuns: choice.ownRuns,
      missionEnds: choice.missionEnds,
      monthlyReport: choice.monthlyReport,
    } satisfies NotificationSettings;
    if (await action.run(() => api.put(NOTIFICATIONS, body))) {
      setDone(true);
      onSaved();
    }
  }

  return (
    <Card className="max-w-2xl p-4">
      <form aria-label="E-mails reçus" onSubmit={submit} className="flex flex-col gap-3">
        <p className="font-medium">E-mails reçus</p>
        {kinds.map(({ key, label, detail }) => (
          <div key={key} className="flex flex-col gap-0.5">
            <label className="flex items-center gap-2 text-sm">
              <Checkbox
                checked={choice[key]}
                onChange={(e) => {
                  setDone(false);
                  setChoice({ ...choice, [key]: e.target.checked });
                }}
              />
              {label}
            </label>
            <p className="ml-6 text-xs text-muted">{detail}</p>
          </div>
        ))}
        <p className="text-xs text-muted">
          Les e-mails d’invitation, de réinitialisation du mot de passe et d’absence déclarée pour
          vous par un administrateur sont toujours envoyés.
        </p>
        {action.error && <ErrorNote message={action.error} />}
        {done && (
          <p role="status" className="text-sm text-ok">
            Choix enregistré.
          </p>
        )}
        <Button type="submit" className="w-fit" loading={action.pending} disabled={unchanged}>
          Enregistrer
        </Button>
      </form>
    </Card>
  );
}

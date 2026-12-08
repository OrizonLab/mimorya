import { Card } from '@/components/ui';
import type { ControllerContactView } from '@/lib/api';

/**
 * The company's contact details as controller (RGPD art. 30, 1, a), as the
 * platform's operator recorded them from its contract (ADR-244, ADR-255):
 * read only, the company asking its operator for any correction.
 */
export function ControllerContact({ contact }: { contact: ControllerContactView }) {
  return (
    <Card className="p-4">
      <section aria-labelledby="register-contact" className="flex flex-col gap-3">
        <h3 id="register-contact" className="font-medium">
          Coordonnées du responsable du traitement
        </h3>
        <dl className="grid gap-x-4 gap-y-2 text-sm md:grid-cols-[max-content_1fr]">
          <Detail term="Raison sociale" value={contact.legalName} />
          <Detail term="Adresse" value={contact.address} />
          <Detail term="Contact" value={contact.contact} />
          {contact.representative && (
            <Detail term="Représentant dans l’Union" value={contact.representative} />
          )}
          {contact.protectionOfficer && (
            <Detail term="Délégué à la protection des données" value={contact.protectionOfficer} />
          )}
        </dl>
        <p className="text-sm text-muted">
          Enregistrées par l’exploitant de la plateforme d’après votre contrat : signalez-lui toute
          correction.
        </p>
      </section>
    </Card>
  );
}

function Detail({ term, value }: { term: string; value: string }) {
  return (
    <>
      <dt className="text-xs font-medium text-muted md:text-sm">{term}</dt>
      <dd>{value}</dd>
    </>
  );
}

import type { ControllerContactView, ProcessingRegisterView, RegisterActivity } from '@/lib/api';
import { csvText } from '@/lib/csv';
import { PLATFORM_TIME_ZONE } from '@/lib/format';

/** The columns of the downloaded register, one row per recipient. */
const COLUMNS = [
  'Responsable du traitement',
  'Traitement',
  'Finalité',
  'Personnes concernées',
  'Catégories de données',
  'Données sensibles',
  'Destinataire',
  'Reçoit les données pour',
  'Localisation',
  'Choisi par',
  'Durées de conservation',
  'Remarques',
];

/** The parts of a day, as the platform counts days. */
const DAY = new Intl.DateTimeFormat('fr-FR', {
  timeZone: PLATFORM_TIME_ZONE,
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
});

/** `instant`'s day in Paris, as `YYYY-MM-DD`, whatever a locale's pattern. */
function parisDay(instant: Date): string {
  const parts = Object.fromEntries(
    DAY.formatToParts(instant).map((part) => [part.type, part.value]),
  );
  return `${parts.year}-${parts.month}-${parts.day}`;
}

/**
 * The register's activities as a CSV file a spreadsheet opens (ADR-218):
 * separated by semicolons, in UTF-8 with its byte order mark, one row per
 * recipient of each activity (one, its recipient left empty, for an
 * activity without any), each naming the controller, with its contact
 * details once its operator recorded them (ADR-255). A cell is quoted, and
 * one a spreadsheet would read as a formula (the company's name, should it
 * begin so) is kept as text: a defence in depth, the platform's own texts
 * never beginning so.
 */
export function registerCsv(register: ProcessingRegisterView): string {
  const controller = controllerCell(register.controller, register.contact);
  const rows = register.activities.flatMap((activity) =>
    activityRows(activity).map((row) => [controller, ...row]),
  );
  return csvText([COLUMNS, ...rows]);
}

/** The controller's cell: its name, then its contact details, a line each. */
function controllerCell(name: string, contact: ControllerContactView | null): string {
  if (!contact) {
    return name;
  }
  const lines = [
    name,
    `Raison sociale : ${contact.legalName}`,
    `Adresse : ${contact.address}`,
    `Contact : ${contact.contact}`,
  ];
  if (contact.representative) {
    lines.push(`Représentant dans l’Union : ${contact.representative}`);
  }
  if (contact.protectionOfficer) {
    lines.push(`Délégué à la protection des données : ${contact.protectionOfficer}`);
  }
  return lines.join('\n');
}

/** The file's name, dated the day the register was drawn, in Paris. */
export function registerFileName(register: ProcessingRegisterView): string {
  return `registre-des-traitements-${parisDay(new Date(register.drawnAt))}.csv`;
}

function activityRows(activity: RegisterActivity): string[][] {
  const head = [
    activity.name,
    activity.purpose,
    activity.subjects.join('\n'),
    activity.data.join('\n'),
    activity.sensitive ?? '',
  ];
  const tail = [activity.retention.join('\n'), activity.notes.join('\n')];
  if (activity.recipients.length === 0) {
    return [[...head, 'Aucun hors de la plateforme', '', '', '', ...tail]];
  }
  return activity.recipients.map((recipient) => [
    ...head,
    recipient.name,
    recipient.role,
    recipient.placeLabel,
    recipient.chosenByLabel,
    ...tail,
  ]);
}
